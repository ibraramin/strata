//! Control and status registers (ISA §7) and trap cause codes (ISA §6).
//!
//! The CSR file itself is crate-private; [`crate::Machine::csr`] and
//! [`crate::Machine::set_csr`] expose the architectural view. `mip` is not stored: it is
//! derived from the interrupt lines that devices and the runner assert.

/// `mstatus` — machine status (`RW`; only `MIE`/`MPIE` implemented).
pub const MSTATUS: u32 = 0x300;
/// `mie` — machine interrupt enable (`RW`; bits 0–2).
pub const MIE: u32 = 0x304;
/// `mtvec` — trap handler address (`RW`; low 2 bits masked to 0).
pub const MTVEC: u32 = 0x305;
/// `mscratch` — scratch register for trap entry (`RW`).
pub const MSCRATCH: u32 = 0x340;
/// `mepc` — trap program counter (`RW`).
pub const MEPC: u32 = 0x341;
/// `mcause` — trap cause (`RW`).
pub const MCAUSE: u32 = 0x342;
/// `mtval` — trap value (`RO`).
pub const MTVAL: u32 = 0x343;
/// `mip` — pending interrupt bits (`RO`; derived from asserted IRQ lines).
pub const MIP: u32 = 0x344;

/// `mstatus` bit 3: machine interrupt enable.
pub const MSTATUS_MIE: u32 = 1 << 3;
/// `mstatus` bit 7: previous machine interrupt enable.
pub const MSTATUS_MPIE: u32 = 1 << 7;
/// Bits implemented in `mie` and `mip`: line 0 timer, line 1 keyboard, line 2 GPU.
pub const IRQ_MASK: u32 = 0x7;
/// High bit of `mcause` for interrupts (`0x8000_0000 | code`).
pub const MCAUSE_INTERRUPT: u32 = 0x8000_0000;

/// Trap cause: instruction fetch fault.
pub const CAUSE_FETCH_FAULT: u32 = 1;
/// Trap cause: illegal instruction.
pub const CAUSE_ILLEGAL_INSTRUCTION: u32 = 2;
/// Trap cause: breakpoint (`EBREAK`).
pub const CAUSE_BREAKPOINT: u32 = 3;
/// Trap cause: load address misaligned.
pub const CAUSE_LOAD_MISALIGNED: u32 = 4;
/// Trap cause: load access fault.
pub const CAUSE_LOAD_FAULT: u32 = 5;
/// Trap cause: store address misaligned.
pub const CAUSE_STORE_MISALIGNED: u32 = 6;
/// Trap cause: store access fault.
pub const CAUSE_STORE_FAULT: u32 = 7;
/// Trap cause: environment call from M-mode (`ECALL`).
pub const CAUSE_ECALL: u32 = 11;

/// The writable architectural CSR state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CsrFile {
    pub(crate) mstatus: u32,
    pub(crate) mie: u32,
    pub(crate) mtvec: u32,
    pub(crate) mscratch: u32,
    pub(crate) mepc: u32,
    pub(crate) mcause: u32,
    pub(crate) mtval: u32,
}
