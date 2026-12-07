//! UART console model (`docs/specs/MEMORY-MAP.md` §6).
//!
//! Register window at [`UART_BASE`] (4 KiB):
//!
//! | Off | Name | Access | Behaviour |
//! |---|---|---|---|
//! | 0x00 | TX | WO | write byte → transcript |
//! | 0x04 | STATUS | RO | bit0 tx_ready (always 1), bit1 rx_ready (always 0) |
//! | 0x08 | CTRL | RW | bit0 enable, bit1 host echo; reset `0b11` |
//! | 0x0C | RX | RO | reserved, reads 0 |
//!
//! Writes while `CTRL.enable = 0` are dropped. The host echo bit is stored but v1 has no
//! interactive input (RX is reserved; input comes from the keyboard model in S6b). Wide writes
//! (`SH`/`SW`) transmit **one** byte — the low byte — matching byte-wide hardware latches.

use alloc::vec::Vec;
use core::any::Any;
use vcpu::Device;

/// Base address of the UART console (`docs/specs/MEMORY-MAP.md` §6).
pub const UART_BASE: u32 = 0x0070_1000;
/// Size of the UART window.
pub const UART_SIZE: u32 = 0x1000;
/// Reset value of `CTRL`: enabled, host echo on (`docs/specs/MEMORY-MAP.md` §2).
pub const UART_CTRL_RESET: u8 = 0b11;

const TX: u32 = 0x00;
const STATUS: u32 = 0x04;
const CTRL: u32 = 0x08;
const RX: u32 = 0x0C;

/// The emulated serial console.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uart {
    base: u32,
    ctrl: u8,
    transcript: Vec<u8>,
}

impl Default for Uart {
    fn default() -> Self {
        Self::new()
    }
}

impl Uart {
    /// Creates a UART at [`UART_BASE`] with `CTRL = 0b11`.
    pub fn new() -> Self {
        Self::at(UART_BASE)
    }

    /// Creates a UART mapped at `base` with `CTRL = 0b11`.
    pub fn at(base: u32) -> Self {
        Self {
            base,
            ctrl: UART_CTRL_RESET,
            transcript: Vec::new(),
        }
    }

    /// Mapped base address.
    pub fn base(&self) -> u32 {
        self.base
    }

    /// Current `CTRL` value.
    pub fn ctrl(&self) -> u8 {
        self.ctrl
    }

    /// `true` when `CTRL.enable` (bit 0) is set.
    pub fn enabled(&self) -> bool {
        self.ctrl & 1 != 0
    }

    /// `true` when `CTRL.echo` (bit 1) is set.
    pub fn echo(&self) -> bool {
        self.ctrl & 2 != 0
    }

    /// Every byte transmitted so far.
    pub fn transcript(&self) -> &[u8] {
        &self.transcript
    }

    /// Removes and returns every byte transmitted so far.
    pub fn take_transcript(&mut self) -> Vec<u8> {
        core::mem::take(&mut self.transcript)
    }

    fn offset(addr: u32) -> u32 {
        addr.wrapping_sub(UART_BASE)
    }

    fn transmit(&mut self, byte: u8) {
        if self.enabled() {
            self.transcript.push(byte);
        }
    }

    fn write_register(&mut self, addr: u32, value: u32) {
        match Self::offset(addr) {
            TX => self.transmit(u8::try_from(value & 0xFF).unwrap_or(0)),
            CTRL => self.ctrl = u8::try_from(value & 0b11).unwrap_or(0),
            _ => {}
        }
    }

    fn read_register(&self, addr: u32) -> u32 {
        match Self::offset(addr) {
            STATUS => 0b01,
            CTRL => u32::from(self.ctrl),
            RX => 0,
            _ => 0,
        }
    }
}

impl Device for Uart {
    fn read8(&mut self, addr: u32) -> u8 {
        let value = self.read_register(addr & !3);
        u8::try_from((value >> ((addr & 3) * 8)) & 0xFF).unwrap_or(0)
    }

    fn write8(&mut self, addr: u32, value: u8) {
        self.write_register(addr, u32::from(value));
    }

    fn read16(&mut self, addr: u32) -> u16 {
        u16::try_from(self.read_register(addr & !3) & 0xFFFF).unwrap_or(0)
    }

    fn read32(&mut self, addr: u32) -> u32 {
        self.read_register(addr & !3)
    }

    fn write16(&mut self, addr: u32, value: u16) {
        self.write_register(addr, u32::from(value));
    }

    fn write32(&mut self, addr: u32, value: u32) {
        self.write_register(addr, value);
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

    #[test]
    fn ctrl_resets_to_enabled_and_echoing() {
        let uart = Uart::new();
        assert_eq!(uart.ctrl(), UART_CTRL_RESET);
        assert!(uart.enabled());
        assert!(uart.echo());
    }

    #[test]
    fn tx_appends_bytes_in_order() {
        let mut uart = Uart::new();
        uart.write8(UART_BASE + TX, b'h');
        uart.write8(UART_BASE + TX, b'i');
        assert_eq!(uart.transcript(), b"hi");
        assert_eq!(uart.take_transcript(), b"hi");
        assert!(uart.transcript().is_empty());
    }

    #[test]
    fn disabled_uart_drops_writes() {
        let mut uart = Uart::new();
        uart.write32(UART_BASE + CTRL, 0);
        uart.write8(UART_BASE + TX, b'x');
        assert!(uart.transcript().is_empty());
        uart.write32(UART_BASE + CTRL, 3);
        uart.write8(UART_BASE + TX, b'y');
        assert_eq!(uart.transcript(), b"y");
    }

    #[test]
    fn status_reports_tx_ready_and_rx_not_ready() {
        let mut uart = Uart::new();
        assert_eq!(uart.read8(UART_BASE + STATUS), 0b01);
        assert_eq!(uart.read32(UART_BASE + STATUS), 0b01);
        assert_eq!(uart.read8(UART_BASE + RX), 0);
    }

    #[test]
    fn wide_tx_write_transmits_one_byte() {
        let mut uart = Uart::new();
        uart.write32(UART_BASE + TX, 0x0000_0041);
        uart.write16(UART_BASE + TX, 0x0042);
        assert_eq!(uart.transcript(), b"AB");
    }

    #[test]
    fn ctrl_stores_only_two_bits() {
        let mut uart = Uart::new();
        uart.write8(UART_BASE + CTRL, 0xFF);
        assert_eq!(uart.ctrl(), 0b11);
        uart.write8(UART_BASE + CTRL, 0b10);
        assert!(!uart.enabled());
        assert!(uart.echo());
    }

    #[test]
    fn clone_is_independent() {
        let mut uart = Uart::new();
        uart.write8(UART_BASE + TX, b'a');
        let mut copy = uart.clone();
        copy.write8(UART_BASE + TX, b'b');
        assert_eq!(uart.transcript(), b"a");
        assert_eq!(copy.transcript(), b"ab");
    }
}
