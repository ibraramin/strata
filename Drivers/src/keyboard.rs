//! Keyboard model (`docs/specs/MEMORY-MAP.md` §7).
//!
//! Register window at [`KEYBOARD_BASE`] (4 KiB):
//!
//! | Off | Name | Access | Behaviour |
//! |---|---|---|---|
//! | 0x00 | STATUS | RO | bit0 data available |
//! | 0x04 | DATA | RO | pop next byte (0…255); 0 when empty, and an empty read also clears the IRQ |
//! | 0x08 | IRQ_ACK | WO | write 1 clears the pending IRQ |
//! | 0x0C | COUNT | RO | queued bytes |
//!
//! IRQ line 1 is asserted when the queue becomes non-empty (a host keypress or a scripted
//! preload). The kernel's IRQ handler acknowledges (writes IRQ_ACK) and wakes its `read_key`
//! waiters; the syscall then pops one DATA byte per call, checking COUNT first so an empty read
//! never clears the line by accident. Capacity is 256 bytes; overflow drops the newest byte. The
//! device is deterministic: bytes only arrive from [`Keyboard::push`] or [`Keyboard::with_keys`],
//! never from a host terminal.

use alloc::collections::VecDeque;
use core::any::Any;
use vcpu::Device;

/// Base address of the keyboard (`docs/specs/MEMORY-MAP.md` §7).
pub const KEYBOARD_BASE: u32 = 0x0070_2000;
/// Size of the keyboard window.
pub const KEYBOARD_SIZE: u32 = 0x1000;
/// Queue capacity in bytes (`docs/specs/MEMORY-MAP.md` §7).
pub const KEYBOARD_CAPACITY: usize = 256;

const STATUS: u32 = 0x00;
const DATA: u32 = 0x04;
const IRQ_ACK: u32 = 0x08;
const COUNT: u32 = 0x0C;

/// The emulated keyboard queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keyboard {
    base: u32,
    queue: VecDeque<u8>,
    pending: bool,
}

impl Default for Keyboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Keyboard {
    /// Creates an empty keyboard at [`KEYBOARD_BASE`].
    pub fn new() -> Self {
        Self::at(KEYBOARD_BASE)
    }

    /// Creates an empty keyboard mapped at `base`.
    pub fn at(base: u32) -> Self {
        Self {
            base,
            queue: VecDeque::new(),
            pending: false,
        }
    }

    /// Creates a keyboard at `base` pre-filled with `keys` (the runner's `--keys` preload).
    ///
    /// Bytes beyond [`KEYBOARD_CAPACITY`] are dropped, matching the overflow rule.
    pub fn with_keys(base: u32, keys: &[u8]) -> Self {
        let mut keyboard = Self::at(base);
        for &byte in keys {
            keyboard.push(byte);
        }
        keyboard
    }

    /// Mapped base address.
    pub fn base(&self) -> u32 {
        self.base
    }

    /// Number of queued bytes.
    pub fn count(&self) -> u32 {
        u32::try_from(self.queue.len()).unwrap_or(u32::MAX)
    }

    /// `true` while the IRQ line is asserted.
    pub fn pending(&self) -> bool {
        self.pending
    }

    /// Enqueues one byte; drops it when the queue is full (newest-dropped overflow rule).
    pub fn push(&mut self, byte: u8) {
        if self.queue.len() >= KEYBOARD_CAPACITY {
            return;
        }
        if self.queue.is_empty() {
            self.pending = true;
        }
        self.queue.push_back(byte);
    }

    /// Removes and returns the next byte, or `None` when the queue is empty.
    pub fn pop(&mut self) -> Option<u8> {
        self.queue.pop_front()
    }

    fn offset(addr: u32) -> u32 {
        addr.wrapping_sub(KEYBOARD_BASE)
    }

    fn read_register(&self, addr: u32) -> u32 {
        match Self::offset(addr) & !3 {
            STATUS => u32::from(!self.queue.is_empty()),
            DATA => 0,
            COUNT => self.count(),
            _ => 0,
        }
    }

    fn pop_register(&mut self) -> u32 {
        match self.queue.pop_front() {
            Some(byte) => u32::from(byte),
            None => {
                // MEMORY-MAP §7: an empty DATA read also clears the pending IRQ.
                self.pending = false;
                0
            }
        }
    }

    fn write_register(&mut self, addr: u32, value: u32) {
        if Self::offset(addr) & !3 == IRQ_ACK && value & 1 != 0 {
            self.pending = false;
        }
    }
}

impl Device for Keyboard {
    fn read8(&mut self, addr: u32) -> u8 {
        match Self::offset(addr) & !3 {
            DATA => u8::try_from(self.pop_register()).unwrap_or(0),
            _ => {
                let value = self.read_register(addr);
                u8::try_from((value >> ((addr & 3) * 8)) & 0xFF).unwrap_or(0)
            }
        }
    }

    fn write8(&mut self, addr: u32, value: u8) {
        self.write_register(addr, u32::from(value));
    }

    fn read16(&mut self, addr: u32) -> u16 {
        match Self::offset(addr) & !3 {
            DATA => u16::try_from(self.pop_register()).unwrap_or(0),
            _ => u16::try_from(self.read_register(addr) & 0xFFFF).unwrap_or(0),
        }
    }

    fn read32(&mut self, addr: u32) -> u32 {
        match Self::offset(addr) & !3 {
            DATA => self.pop_register(),
            _ => self.read_register(addr),
        }
    }

    fn write16(&mut self, addr: u32, value: u16) {
        self.write_register(addr, u32::from(value));
    }

    fn write32(&mut self, addr: u32, value: u32) {
        self.write_register(addr, value);
    }

    fn irq_level(&self) -> u32 {
        // Interrupt line 1 (ISA §7: bit *n* is line *n*).
        if self.pending { 1 << 1 } else { 0 }
    }

    fn clone_device(&self) -> alloc::boxed::Box<dyn Device> {
        alloc::boxed::Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status() -> u32 {
        KEYBOARD_BASE + STATUS
    }

    fn data() -> u32 {
        KEYBOARD_BASE + DATA
    }

    fn ack() -> u32 {
        KEYBOARD_BASE + IRQ_ACK
    }

    fn count() -> u32 {
        KEYBOARD_BASE + COUNT
    }

    #[test]
    fn empty_keyboard_reads_zero_and_asserts_no_irq() {
        let mut keyboard = Keyboard::new();
        assert_eq!(keyboard.irq_level(), 0);
        assert_eq!(keyboard.read32(status()), 0);
        assert_eq!(keyboard.read32(data()), 0);
        assert_eq!(keyboard.read32(count()), 0);
        assert!(!keyboard.pending());
    }

    #[test]
    fn pressing_a_key_asserts_line_one_and_data_pops_in_order() {
        let mut keyboard = Keyboard::new();
        keyboard.push(b'h');
        keyboard.push(b'i');
        assert_eq!(keyboard.irq_level(), 1 << 1);
        assert_eq!(keyboard.read32(status()), 1);
        assert_eq!(keyboard.read32(count()), 2);
        assert_eq!(keyboard.read32(data()), u32::from(b'h'));
        assert_eq!(keyboard.read32(data()), u32::from(b'i'));
        // Reading the queue empty clears the pending line only per the ack rule below.
        assert_eq!(keyboard.read32(count()), 0);
    }

    #[test]
    fn empty_data_read_clears_the_pending_irq() {
        let mut keyboard = Keyboard::new();
        keyboard.push(b'x');
        assert!(keyboard.pending());
        assert_eq!(keyboard.read32(data()), u32::from(b'x'));
        assert!(keyboard.pending(), "a non-empty pop keeps the line until acked");
        assert_eq!(keyboard.read32(data()), 0);
        assert!(!keyboard.pending());
        assert_eq!(keyboard.irq_level(), 0);
    }

    #[test]
    fn irq_ack_clears_the_line_and_queue_survives() {
        let mut keyboard = Keyboard::new();
        keyboard.push(b'a');
        assert_eq!(keyboard.irq_level(), 1 << 1);
        keyboard.write32(ack(), 1);
        assert_eq!(keyboard.irq_level(), 0);
        assert_eq!(keyboard.read32(data()), u32::from(b'a'));
        // A second press while empty re-asserts.
        keyboard.push(b'b');
        assert_eq!(keyboard.irq_level(), 1 << 1);
    }

    #[test]
    fn zero_ack_write_does_not_clear_the_line() {
        let mut keyboard = Keyboard::new();
        keyboard.push(b'a');
        keyboard.write32(ack(), 0);
        assert!(keyboard.pending());
    }

    #[test]
    fn overflow_drops_the_newest_byte() {
        let mut keyboard = Keyboard::new();
        for index in 0..KEYBOARD_CAPACITY {
            keyboard.push(u8::try_from(index & 0xFF).unwrap_or(0));
        }
        keyboard.push(0xEE);
        assert_eq!(keyboard.count(), 256);
        assert_eq!(keyboard.pop(), Some(0));
    }

    #[test]
    fn preload_fills_the_queue_and_asserts_the_line() {
        let mut keyboard = Keyboard::with_keys(KEYBOARD_BASE, b"help\n");
        assert_eq!(keyboard.count(), 5);
        assert!(keyboard.pending());
        assert_eq!(keyboard.read32(data()), u32::from(b'h'));
    }

    #[test]
    fn eight_bit_and_halfword_access_match_the_register_window() {
        let mut keyboard = Keyboard::new();
        keyboard.push(b'Z');
        assert_eq!(keyboard.read8(status()), 1);
        assert_eq!(keyboard.read16(count()), 1);
        assert_eq!(keyboard.read8(data()), b'Z');
        assert_eq!(keyboard.read8(data()), 0);
    }

    #[test]
    fn pushes_on_a_non_empty_queue_do_not_reassert_after_ack() {
        let mut keyboard = Keyboard::new();
        keyboard.push(b'a');
        keyboard.push(b'b');
        keyboard.write32(ack(), 1);
        keyboard.push(b'c');
        assert!(!keyboard.pending(), "the queue was not empty on the push");
        assert_eq!(keyboard.count(), 3);
    }

    #[test]
    fn clone_is_independent() {
        let mut original = Keyboard::new();
        original.push(b'q');
        let mut copy = original.clone();
        copy.pop();
        assert_eq!(original.count(), 1);
        assert_eq!(copy.count(), 0);
    }
}
