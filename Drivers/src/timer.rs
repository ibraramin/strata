//! Timer model (`docs/specs/MEMORY-MAP.md` §5).
//!
//! | Off | Name | Access | Behaviour |
//! |---|---|---|---|
//! | 0x00 | MTIME_LO | RO | tick counter low word |
//! | 0x04 | MTIME_HI | RO | tick counter high word |
//! | 0x08 | MTIMECMP_LO | RW | comparator low word |
//! | 0x0C | MTIMECMP_HI | RW | comparator high word (writing either half re-arms) |
//! | 0x10 | CTRL | RW | bit0 enable timer interrupt |
//!
//! **Time model.** One tick is `tick_instrs` retired CPU instructions (default
//! [`TICK_INSTRS_DEFAULT`]); the runner calls [`Timer::set_retired`] with the machine's
//! instruction count before every step. `MTIME = tick_offset + retired / tick_instrs`, where
//! `tick_offset` only grows when [`Timer::fast_forward_to_deadline`] skips idle time during a
//! `WFI`. The instruction base stays the true instruction count, so after a wake a tick still
//! costs `tick_instrs` instructions — no wall clock, no threads.
//!
//! **IRQ line 0** is level-asserted while `CTRL.enable = 1`, a comparator value has been written
//! (armed), and `MTIME >= MTIMECMP`. Writing either `MTIMECMP` half re-arms with the new value, so
//! a value above `MTIME` de-asserts the line (the level-model reading of "writing either half
//! clears the pending IRQ").
//!
//! **WFI hook.** When the CPU suspends in `WFI` with an armed, enabled timer whose deadline is in
//! the future, the runner calls [`Timer::fast_forward_to_deadline`] instead of declaring a
//! deadlock; it adds the skipped ticks to `tick_offset` so `MTIME` reaches `MTIMECMP` without
//! falsifying the retired-instruction count.

use core::any::Any;
use vcpu::Device;

/// Base address of the timer (`docs/specs/MEMORY-MAP.md` §5).
pub const TIMER_BASE: u32 = 0x0070_0000;
/// Size of the timer window.
pub const TIMER_SIZE: u32 = 0x1000;
/// Default tick size: 50,000 retired CPU instructions (`docs/specs/MEMORY-MAP.md` §5).
pub const TICK_INSTRS_DEFAULT: u64 = 50_000;

const MTIME_LO: u32 = 0x00;
const MTIME_HI: u32 = 0x04;
const MTIMECMP_LO: u32 = 0x08;
const MTIMECMP_HI: u32 = 0x0C;
const CTRL: u32 = 0x10;

/// The emulated timer / `MTIME` source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timer {
    base: u32,
    tick_instrs: u64,
    retired: u64,
    tick_offset: u64,
    mtimecmp: u64,
    control: bool,
    armed: bool,
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

impl Timer {
    /// Creates a timer at [`TIMER_BASE`] with the default tick size.
    pub fn new() -> Self {
        Self::at(TIMER_BASE, TICK_INSTRS_DEFAULT)
    }

    /// Creates a timer mapped at `base`, with `tick_instrs` retired instructions per tick.
    ///
    /// A `tick_instrs` of 0 is clamped to 1: a tick always consumes at least one instruction.
    pub fn at(base: u32, tick_instrs: u64) -> Self {
        Self {
            base,
            tick_instrs: tick_instrs.max(1),
            retired: 0,
            tick_offset: 0,
            mtimecmp: 0,
            control: false,
            armed: false,
        }
    }

    /// Mapped base address.
    pub fn base(&self) -> u32 {
        self.base
    }

    /// Retired instructions per tick.
    pub fn tick_instrs(&self) -> u64 {
        self.tick_instrs
    }

    /// Retired-instruction count the runner has reported.
    pub fn retired(&self) -> u64 {
        self.retired
    }

    /// Records the machine's retired-instruction count. Never moves backwards.
    pub fn set_retired(&mut self, retired: u64) {
        if retired > self.retired {
            self.retired = retired;
        }
    }

    /// Current tick counter (`tick_offset + retired / tick_instrs`).
    pub fn mtime(&self) -> u64 {
        self.tick_offset.saturating_add(self.retired / self.tick_instrs)
    }

    /// Current comparator value.
    pub fn mtimecmp(&self) -> u64 {
        self.mtimecmp
    }

    /// `true` once either `MTIMECMP` half has been written.
    pub fn armed(&self) -> bool {
        self.armed
    }

    /// `CTRL.enable` (bit 0).
    pub fn enabled(&self) -> bool {
        self.control
    }

    /// `true` while the timer is raising IRQ line 0.
    pub fn pending(&self) -> bool {
        self.control && self.armed && self.mtime() >= self.mtimecmp
    }

    /// `true` when this timer could ever assert IRQ line 0 (enabled and armed).
    pub fn can_assert(&self) -> bool {
        self.control && self.armed
    }

    /// Advances `MTIME` to `MTIMECMP` by adding the skipped ticks to `tick_offset`.
    ///
    /// The retired-instruction count is **not** modified: it is the machine's true fetch count, so
    /// ticks after a wake continue to cost `tick_instrs` instructions. Returns `true` when time
    /// moved; refuses when the timer cannot assert or the comparator is already reached.
    pub fn fast_forward_to_deadline(&mut self) -> bool {
        if !self.can_assert() {
            return false;
        }
        let now = self.mtime();
        if self.mtimecmp <= now {
            return false;
        }
        self.tick_offset = self.tick_offset.saturating_add(self.mtimecmp - now);
        true
    }

    fn offset(addr: u32) -> u32 {
        addr.wrapping_sub(TIMER_BASE)
    }

    fn read_register(&self, addr: u32) -> u32 {
        let mtime = self.mtime();
        match Self::offset(addr) {
            MTIME_LO => u32::try_from(mtime & 0xFFFF_FFFF).unwrap_or(0),
            MTIME_HI => u32::try_from(mtime >> 32).unwrap_or(0),
            MTIMECMP_LO => u32::try_from(self.mtimecmp & 0xFFFF_FFFF).unwrap_or(0),
            MTIMECMP_HI => u32::try_from(self.mtimecmp >> 32).unwrap_or(0),
            CTRL => u32::from(self.control),
            _ => 0,
        }
    }

    fn write_half(&mut self, high: bool, value: u32) {
        if high {
            self.mtimecmp = (self.mtimecmp & 0xFFFF_FFFF) | (u64::from(value) << 32);
        } else {
            self.mtimecmp = (self.mtimecmp & !0xFFFF_FFFF) | u64::from(value);
        }
        self.armed = true;
    }

    fn write_register(&mut self, addr: u32, value: u32) {
        match Self::offset(addr) {
            MTIMECMP_LO => self.write_half(false, value),
            MTIMECMP_HI => self.write_half(true, value),
            CTRL => self.control = value & 1 != 0,
            _ => {}
        }
    }

    fn current_half(&self, high: bool) -> u32 {
        let value = if high { self.mtimecmp >> 32 } else { self.mtimecmp };
        u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0)
    }

    /// Byte write into a comparator half (read-modify-write, then re-arm).
    fn write_half_byte(&mut self, high: bool, byte_index: u32, value: u8) {
        let shift = (byte_index & 3) * 8;
        let mask = !(0xFFu32 << shift);
        let word = self.current_half(high);
        let updated = (word & mask) | (u32::from(value) << shift);
        self.write_half(high, updated);
    }

    /// Halfword write into a comparator half (read-modify-write, then re-arm).
    fn write_half_short(&mut self, high: bool, offset_in_half: u32, value: u16) {
        let shift = (offset_in_half & 2) * 8;
        let mask = !(0xFFFFu32 << shift);
        let word = self.current_half(high);
        let updated = (word & mask) | (u32::from(value) << shift);
        self.write_half(high, updated);
    }
}

impl Device for Timer {
    fn read8(&mut self, addr: u32) -> u8 {
        let value = self.read_register(addr & !3);
        u8::try_from((value >> ((addr & 3) * 8)) & 0xFF).unwrap_or(0)
    }

    fn write8(&mut self, addr: u32, value: u8) {
        let offset = Self::offset(addr);
        match offset {
            0x08..=0x0B => self.write_half_byte(false, offset & 3, value),
            0x0C..=0x0F => self.write_half_byte(true, offset & 3, value),
            // Only a write whose first byte is CTRL[0] changes the enable bit.
            CTRL => self.control = value & 1 != 0,
            _ => {}
        }
    }

    fn read16(&mut self, addr: u32) -> u16 {
        let value = self.read_register(addr & !3);
        u16::try_from((value >> ((addr & 2) * 8)) & 0xFFFF).unwrap_or(0)
    }

    fn write16(&mut self, addr: u32, value: u16) {
        let offset = Self::offset(addr);
        match offset {
            0x08..=0x0B => self.write_half_short(false, offset & 2, value),
            0x0C..=0x0F => self.write_half_short(true, offset & 2, value),
            // Only the low half (address 0x10) carries CTRL bit 0.
            CTRL => self.control = value & 1 != 0,
            _ => {}
        }
    }

    fn read32(&mut self, addr: u32) -> u32 {
        self.read_register(addr & !3)
    }

    fn write32(&mut self, addr: u32, value: u32) {
        self.write_register(addr, value);
    }

    fn irq_level(&self) -> u32 {
        u32::from(self.pending())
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

    fn armed_timer() -> Timer {
        let mut timer = Timer::new();
        timer.write32(TIMER_BASE + CTRL, 1);
        timer.write32(TIMER_BASE + MTIMECMP_LO, 3);
        timer
    }

    #[test]
    fn mtime_is_derived_from_retired_instructions() {
        let mut timer = Timer::new();
        assert_eq!(timer.mtime(), 0);
        timer.set_retired(49_999);
        assert_eq!(timer.mtime(), 0);
        timer.set_retired(50_000);
        assert_eq!(timer.mtime(), 1);
        timer.set_retired(100_000);
        assert_eq!(timer.mtime(), 2);
    }

    #[test]
    fn retired_count_never_moves_backwards() {
        let mut timer = Timer::new();
        timer.set_retired(100);
        timer.set_retired(50);
        assert_eq!(timer.retired(), 100);
    }

    #[test]
    fn irq_is_level_asserted_at_the_deadline() {
        let mut timer = armed_timer();
        assert!(!timer.pending());
        timer.set_retired(149_999);
        assert_eq!(timer.mtime(), 2);
        assert!(!timer.pending());
        timer.set_retired(150_000);
        assert_eq!(timer.mtime(), 3);
        assert!(timer.pending());
        assert_eq!(timer.irq_level(), 1);
    }

    #[test]
    fn disabled_timer_never_asserts() {
        let mut timer = armed_timer();
        timer.write32(TIMER_BASE + CTRL, 0);
        timer.set_retired(10_000_000);
        assert!(timer.mtime() > timer.mtimecmp());
        assert!(!timer.pending());
        assert_eq!(timer.irq_level(), 0);
        assert!(!timer.can_assert());
    }

    #[test]
    fn writing_a_comparator_half_rearms_and_clears_the_line() {
        let mut timer = armed_timer();
        timer.set_retired(150_000);
        assert!(timer.pending());
        timer.write32(TIMER_BASE + MTIMECMP_LO, 100);
        assert_eq!(timer.mtimecmp(), 100);
        assert!(!timer.pending());
        assert!(timer.armed());
        timer.write32(TIMER_BASE + MTIMECMP_HI, 1);
        assert_eq!(timer.mtimecmp(), 0x0000_0001_0000_0064);
        assert!(!timer.pending());
    }

    #[test]
    fn comparator_halves_are_independent() {
        let mut timer = Timer::new();
        timer.write32(TIMER_BASE + MTIMECMP_LO, 7);
        timer.write32(TIMER_BASE + MTIMECMP_HI, 2);
        assert_eq!(timer.mtimecmp(), (2 << 32) | 7);
        assert_eq!(timer.read32(TIMER_BASE + MTIMECMP_LO), 7);
        assert_eq!(timer.read32(TIMER_BASE + MTIMECMP_HI), 2);
    }

    #[test]
    fn byte_writes_update_a_comparator_half() {
        let mut timer = Timer::new();
        timer.write8(TIMER_BASE + MTIMECMP_LO, 0x34);
        timer.write8(TIMER_BASE + MTIMECMP_LO + 3, 0x01);
        assert_eq!(timer.mtimecmp(), 0x0100_0034);
        assert!(timer.armed());
    }

    #[test]
    fn mtime_reads_split_into_two_words() {
        let mut timer = Timer::new();
        timer.set_retired(0x1_0000_0000 * 50_000);
        assert_eq!(timer.read32(TIMER_BASE + MTIME_LO), 0);
        assert_eq!(timer.read32(TIMER_BASE + MTIME_HI), 1);
    }

    #[test]
    fn fast_forward_reaches_the_deadline() {
        let mut timer = armed_timer();
        timer.write32(TIMER_BASE + MTIMECMP_LO, 10);
        timer.set_retired(10);
        assert!(timer.fast_forward_to_deadline());
        assert_eq!(timer.mtime(), 10);
        assert!(timer.pending());
        assert!(!timer.fast_forward_to_deadline());
    }

    #[test]
    fn fast_forward_keeps_the_instruction_time_base() {
        // Regression for the S2 R2 finding: the hook must not falsify `retired`, or MTIME
        // freezes for `mtimecmp * tick_instrs` instructions after every WFI wake.
        let mut timer = armed_timer();
        timer.write32(TIMER_BASE + MTIMECMP_LO, 3);
        assert!(timer.fast_forward_to_deadline());
        assert_eq!(timer.mtime(), 3);
        assert_eq!(timer.retired(), 0);
        timer.set_retired(50_000);
        assert_eq!(timer.mtime(), 4);
        timer.set_retired(100_000);
        assert_eq!(timer.mtime(), 5);
    }

    #[test]
    fn fast_forward_refuses_when_disabled_or_unarmed() {
        let mut timer = Timer::new();
        assert!(!timer.fast_forward_to_deadline());
        timer.write32(TIMER_BASE + CTRL, 1);
        assert!(!timer.fast_forward_to_deadline());
        timer.write32(TIMER_BASE + MTIMECMP_LO, 5);
        assert!(timer.fast_forward_to_deadline());
        assert_eq!(timer.mtime(), 5);
    }

    #[test]
    fn ctrl_only_keeps_bit_zero() {
        let mut timer = Timer::new();
        timer.write32(TIMER_BASE + CTRL, 0xFFFF_FFFE);
        assert!(!timer.enabled());
        timer.write32(TIMER_BASE + CTRL, 0xFFFF_FFFF);
        assert!(timer.enabled());
        assert_eq!(timer.read32(TIMER_BASE + CTRL), 1);
    }
}
