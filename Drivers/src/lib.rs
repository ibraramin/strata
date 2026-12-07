//! # vdev — deterministic device models for the vCPU bus
//!
//! S2 ships the two devices the toolchain needs:
//!
//! - [`uart::Uart`] — the console at `0x0070_1000` (`docs/specs/MEMORY-MAP.md` §6): `TX` appends
//!   to a transcript sink, `CTRL` starts at `0b11` (enabled, host echo on), writes while disabled
//!   are dropped.
//! - [`timer::Timer`] — the timer at `0x0070_0000` (§5): `MTIME` is the retired CPU instruction
//!   count divided by the runner's tick size, plus a tick offset granted only by the WFI
//!   fast-forward; `MTIMECMP` is split into two write halves,
//!   IRQ line 0 is level-asserted while `CTRL.enable = 1 && MTIME >= MTIMECMP`, and
//!   [`timer::Timer::fast_forward_to_deadline`] is the runner's WFI hook.
//!
//! Both crates are host-I/O-free (`no_std` + `alloc`, no `unsafe`): the runner feeds the timer's
//! retired-instruction count and drains the UART's transcript. Keyboard/disk models land in
//! S6b/S7a.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod timer;
pub mod uart;

pub use timer::{TIMER_BASE, TIMER_SIZE, Timer, TICK_INSTRS_DEFAULT};
pub use uart::{UART_BASE, UART_CTRL_RESET, UART_SIZE, Uart};
