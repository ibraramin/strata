//! Shared encoders and helpers for the vCPU conformance suite.
//!
//! The test-only encoders mirror the frozen formats in `docs/specs/ISA.md` §3. They are not an
//! assembler: no syntax, no labels, no directives (that is S2's `vasm`).

#![allow(dead_code, unused_imports)]

pub use vcpu::csr;
pub use vcpu::{Bus, Machine, State, StepResult, TestDevice};

/// Opcode map (ISA §4).
pub mod op {
    pub const ALU_R: u32 = 0x00;
    pub const ADDI: u32 = 0x01;
    pub const ANDI: u32 = 0x02;
    pub const ORI: u32 = 0x03;
    pub const XORI: u32 = 0x04;
    pub const SLTI: u32 = 0x05;
    pub const SLTIU: u32 = 0x06;
    pub const SLLI: u32 = 0x07;
    pub const SRLI: u32 = 0x08;
    pub const SRAI: u32 = 0x09;
    pub const LUI: u32 = 0x0A;
    pub const AUIPC: u32 = 0x0B;
    pub const JAL: u32 = 0x0C;
    pub const JALR: u32 = 0x0D;
    pub const BEQ: u32 = 0x0E;
    pub const BNE: u32 = 0x0F;
    pub const BLT: u32 = 0x10;
    pub const BGE: u32 = 0x11;
    pub const BLTU: u32 = 0x12;
    pub const BGEU: u32 = 0x13;
    pub const LB: u32 = 0x14;
    pub const LH: u32 = 0x15;
    pub const LW: u32 = 0x16;
    pub const LBU: u32 = 0x17;
    pub const LHU: u32 = 0x18;
    pub const SB: u32 = 0x19;
    pub const SH: u32 = 0x1A;
    pub const SW: u32 = 0x1B;
    pub const ECALL: u32 = 0x1C;
    pub const MRET: u32 = 0x1D;
    pub const EBREAK: u32 = 0x1E;
    pub const WFI: u32 = 0x1F;
    pub const CSRRW: u32 = 0x20;
    pub const CSRRS: u32 = 0x21;
    pub const CSRRC: u32 = 0x22;
    pub const CSRRWI: u32 = 0x23;
    pub const CSRRSI: u32 = 0x24;
    pub const CSRRCI: u32 = 0x25;
    pub const HALT: u32 = 0x26;
}

/// `ALU_R` function codes (ISA §4, opcode 0x00).
pub mod fun {
    pub const ADD: u32 = 0;
    pub const SUB: u32 = 1;
    pub const AND: u32 = 2;
    pub const OR: u32 = 3;
    pub const XOR: u32 = 4;
    pub const SLL: u32 = 5;
    pub const SRL: u32 = 6;
    pub const SRA: u32 = 7;
    pub const SLT: u32 = 8;
    pub const SLTU: u32 = 9;
    pub const MUL: u32 = 10;
    pub const DIV: u32 = 11;
    pub const DIVU: u32 = 12;
    pub const REM: u32 = 13;
    pub const REMU: u32 = 14;
}

/// Trap handler address used by trap tests (inside the 16 KiB test RAM).
pub const HANDLER: u32 = 0x1000;
/// RAM size used by the suite: the whole 16 KiB is addressable and large enough for a handler.
pub const RAM_SIZE: u32 = 0x4000;

/// Complete instruction words (system instructions need exact words).
pub const ECALL: u32 = 0x7000_0000;
pub const MRET: u32 = 0x7400_0000;
pub const EBREAK: u32 = 0x7800_0000;
pub const WFI: u32 = 0x7C00_0000;
pub const HALT: u32 = 0x9800_0000;

/// R format: `op rd, rs1, rs2, funct`.
pub fn r(op: u32, rd: u32, rs1: u32, rs2: u32, funct: u32) -> u32 {
    (op << 26) | (rd << 21) | (rs1 << 16) | (rs2 << 11) | funct
}

/// I format: `op rd, rs1, imm16`.
pub fn i(op: u32, rd: u32, rs1: u32, imm: u32) -> u32 {
    (op << 26) | (rd << 21) | (rs1 << 16) | (imm & 0xFFFF)
}

/// U format: `op rd, imm20`.
pub fn u(op: u32, rd: u32, imm20: u32) -> u32 {
    (op << 26) | (rd << 21) | (imm20 & 0xFFFFF)
}

/// S format: `op rs2, rs1, imm16`.
pub fn s(op: u32, rs2: u32, rs1: u32, imm: u32) -> u32 {
    (op << 26) | (rs2 << 21) | (rs1 << 16) | (imm & 0xFFFF)
}

/// B format: `op rs1, rs2, imm16`.
pub fn b(op: u32, rs1: u32, rs2: u32, imm: u32) -> u32 {
    (op << 26) | (rs1 << 21) | (rs2 << 16) | (imm & 0xFFFF)
}

/// J format: `op rd, imm21`.
pub fn j(op: u32, rd: u32, imm21: u32) -> u32 {
    (op << 26) | (rd << 21) | (imm21 & 0x1F_FFFF)
}

/// A bus with `words` loaded at address 0.
pub fn bus_with_words(words: &[u32]) -> Bus {
    let mut bus = Bus::with_ram(RAM_SIZE);
    for (index, word) in words.iter().enumerate() {
        bus.write32(index as u32 * 4, *word)
            .expect("instruction word fits in test RAM");
    }
    bus
}

/// A machine whose RAM starts with `words`.
pub fn machine(words: &[u32]) -> Machine {
    Machine::new(bus_with_words(words))
}

/// Installs a trap handler at [`HANDLER`] so traps vector instead of stopping the machine.
pub fn arm_trap(machine: &mut Machine) {
    assert!(machine.set_csr(csr::MTVEC, HANDLER));
}

/// Asserts the architectural trap record.
pub fn assert_trap(machine: &Machine, cause: u32, mepc: u32, mtval: u32) {
    assert_eq!(machine.csr(csr::MCAUSE), Some(cause), "mcause");
    assert_eq!(machine.csr(csr::MEPC), Some(mepc), "mepc");
    assert_eq!(machine.csr(csr::MTVAL), Some(mtval), "mtval");
}
