//! Shared helpers for the vasm integration tests: independent encoders and assembler wrappers.

#![allow(dead_code)]

use vasm::{Image, assemble};

/// Opcode map (`docs/specs/ISA.md` §4), restated independently of the crate.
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

pub fn enc_r(opcode: u32, rd: u32, rs1: u32, rs2: u32, funct: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (rs1 << 16) | (rs2 << 11) | funct
}

pub fn enc_i(opcode: u32, rd: u32, rs1: u32, imm16: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (rs1 << 16) | (imm16 & 0xFFFF)
}

pub fn enc_u(opcode: u32, rd: u32, imm20: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (imm20 & 0xF_FFFF)
}

pub fn enc_s(opcode: u32, rs2: u32, rs1: u32, imm16: u32) -> u32 {
    (opcode << 26) | (rs2 << 21) | (rs1 << 16) | (imm16 & 0xFFFF)
}

pub fn enc_b(opcode: u32, rs1: u32, rs2: u32, imm16: u32) -> u32 {
    (opcode << 26) | (rs1 << 21) | (rs2 << 16) | (imm16 & 0xFFFF)
}

pub fn enc_j(opcode: u32, rd: u32, imm21: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (imm21 & 0x1F_FFFF)
}

/// Assembles `src` and returns the payload as instruction words.
pub fn assemble_words(src: &str, base: u32) -> Vec<u32> {
    let image = assemble(src, base).unwrap_or_else(|errors| {
        panic!(
            "assembly failed:\n{}",
            errors
                .iter()
                .map(|error| error.render())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    image
        .payload
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect()
}

pub fn assemble_image(src: &str, base: u32) -> Image {
    assemble(src, base).unwrap_or_else(|errors| {
        panic!(
            "assembly failed:\n{}",
            errors
                .iter()
                .map(|error| error.render())
                .collect::<Vec<_>>()
                .join("\n")
        )
    })
}

/// Number of instructions in `li`/`la`'s exact expansion.
pub fn li_words(rd: u32, value: u32) -> Vec<u32> {
    let high = (value >> 12) & 0xF_FFFF;
    let low = value & 0xFFF;
    let mut words = vec![enc_u(op::LUI, rd, high)];
    if low != 0 {
        words.push(enc_i(op::ORI, rd, rd, low));
    }
    words
}
