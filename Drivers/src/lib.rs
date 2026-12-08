//! # vdev — deterministic device models for the vCPU bus
//!
//! The crate ships the devices the toolchain needs:
//!
//! - [`uart::Uart`] — the console at `0x0070_1000` (`docs/specs/MEMORY-MAP.md` §6): `TX` appends
//!   to a transcript sink, `CTRL` starts at `0b11` (enabled, host echo on), writes while disabled
//!   are dropped.
//! - [`timer::Timer`] — the timer at `0x0070_0000` (§5): `MTIME` is the retired CPU instruction
//!   count divided by the runner's tick size, plus a tick offset granted only by the WFI
//!   fast-forward; `MTIMECMP` is split into two write halves,
//!   IRQ line 0 is level-asserted while `CTRL.enable = 1 && MTIME >= MTIMECMP`, and
//!   [`timer::Timer::fast_forward_to_deadline`] is the runner's WFI hook.
//! - [`keyboard::Keyboard`] — the keyboard at `0x0070_2000` (§7): a 256-byte queue, DATA pops,
//!   IRQ line 1 is asserted while a byte is pending and cleared by IRQ_ACK or an empty read.
//! - [`disk::Disk`] — the PIO disk at `0x0070_3000` (§8): LBA/CMD/STATUS/SECTOR_COUNT plus the
//!   512-byte DATA window; commands complete synchronously, an out-of-range LBA sets the error
//!   bit and leaves the window unchanged, and the device raises no IRQ in v1.
//!
//! The crate is host-I/O-free (`no_std` + `alloc`, no `unsafe`): the runner feeds the timer's
//! retired-instruction count, drains the UART's transcript, preloads the keyboard queue from
//! `--keys`, and hands the disk the bytes of `--disk FILE`.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod disk;
pub mod keyboard;
pub mod timer;
pub mod uart;

pub use disk::{DISK_BASE, DISK_DATA_OFFSET, DISK_SECTOR_SIZE, DISK_SIZE, Disk};
pub use keyboard::{KEYBOARD_BASE, KEYBOARD_CAPACITY, KEYBOARD_SIZE, Keyboard};
pub use timer::{TIMER_BASE, TIMER_SIZE, Timer, TICK_INSTRS_DEFAULT};
pub use uart::{UART_BASE, UART_CTRL_RESET, UART_SIZE, Uart};
