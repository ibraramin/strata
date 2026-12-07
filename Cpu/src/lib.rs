//! # vcpu — the vCPU machine core
//!
//! A deterministic, host-I/O-free implementation of the frozen 32-bit RISC ISA in
//! `docs/specs/ISA.md` (v1): register file, decoder/executor, trap engine, interrupt sampling
//! and a memory bus with RAM plus arbitrary [`Device`]s.
//!
//! The crate performs no host I/O — no filesystem, environment, threads, clocks or randomness —
//! so it compiles unchanged to `wasm32-unknown-unknown`. All state changes happen in
//! [`Machine::step`], which makes instruction traces and golden tests reproducible.
//!
//! # Example
//!
//! ```
//! use vcpu::{Bus, Machine};
//!
//! // 4 KiB of zeroed RAM: every word decodes as `add r0, r0, r0`, so the budget stops the run.
//! let mut machine = Machine::new(Bus::with_ram(0x1000));
//! let report = machine.run_until(|m| m.state().is_halted(), 100);
//! assert_eq!(report.executed, 100);
//! assert_eq!(report.stop, vcpu::RunStop::MaxInstrs);
//! ```
//!
//! # Crate layout
//!
//! - [`bus`] — [`Bus`], [`Device`], [`Memory`], [`Ram`], [`TestDevice`].
//! - [`csr`] — CSR addresses, `mstatus` bits, interrupt mask and trap cause codes.
//! - [`Machine`] — registers, PC, decode/execute, traps, interrupts, `step`/`run_until`.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod bus;
pub mod csr;
mod machine;

pub use bus::{
    Bus, BusError, DEFAULT_RAM_SIZE, Device, MapError, Memory, Ram, TestDevice, WriteRecord,
};
pub use machine::{Machine, RunReport, RunStop, State, StepResult};
