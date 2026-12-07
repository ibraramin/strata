//! Disassembler round-trip property: every encoding the ISA defines re-assembles to itself.

mod common;

use common::{enc_b, enc_i, enc_j, enc_r, enc_s, enc_u, op};
use vasm::{assemble, disassemble_image, disassemble_word};

fn roundtrip(word: u32, what: &str) {
    let text = disassemble_word(word)
        .unwrap_or_else(|| panic!("disassembler rejected {what}: {word:#010x}"));
    let image = assemble(&text, 0).unwrap_or_else(|errors| {
        panic!("{what} -> `{text}` failed to assemble: {errors:?}")
    });
    assert_eq!(
        image.payload.len(),
        4,
        "{what} -> `{text}` produced {} bytes",
        image.payload.len()
    );
    let rebuilt = u32::from_le_bytes([
        image.payload[0],
        image.payload[1],
        image.payload[2],
        image.payload[3],
    ]);
    assert_eq!(rebuilt, word, "{what}: `{text}` -> {rebuilt:#010x} != {word:#010x}");
}

#[test]
fn every_valid_encoding_round_trips() {
    for funct in 0..=14 {
        roundtrip(enc_r(op::ALU_R, 4, 5, 6, funct), "ALU_R");
    }
    for opcode in [op::ADDI, op::ANDI, op::ORI, op::XORI, op::SLTI, op::SLTIU] {
        for immediate in [-32768i32, -1, 0, 1, 8191, 0x7FFF, 0xFFFF] {
            roundtrip(
                enc_i(opcode, 4, 5, (immediate as u32) & 0xFFFF),
                "immediate ALU",
            );
        }
    }
    for opcode in [op::SLLI, op::SRLI, op::SRAI] {
        for amount in 0..=31u32 {
            roundtrip(enc_i(opcode, 4, 5, amount), "shift immediate");
        }
    }
    for value in [0u32, 1, 0xF_FFFF, 0x8_0000] {
        roundtrip(enc_u(op::LUI, 4, value), "lui");
        roundtrip(enc_u(op::AUIPC, 4, value), "auipc");
    }
    for offset in [-1_048_576i32, -4, 0, 4, 1_048_572] {
        roundtrip(enc_j(op::JAL, 1, (offset as u32) & 0x1F_FFFF), "jal");
    }
    for immediate in [-32768i32, -1, 0, 1, 0x7FFF] {
        roundtrip(
            enc_i(op::JALR, 4, 5, (immediate as u32) & 0xFFFF),
            "jalr",
        );
    }
    for opcode in [
        op::BEQ, op::BNE, op::BLT, op::BGE, op::BLTU, op::BGEU,
    ] {
        for offset in [-32768i32, -4, 0, 4, 32764] {
            roundtrip(enc_b(opcode, 4, 5, (offset as u32) & 0xFFFF), "branch");
        }
    }
    for opcode in [op::LB, op::LH, op::LW, op::LBU, op::LHU] {
        for immediate in [-32768i32, -4, 0, 0x7FFF] {
            roundtrip(
                enc_i(opcode, 4, 5, (immediate as u32) & 0xFFFF),
                "load",
            );
        }
    }
    for opcode in [op::SB, op::SH, op::SW] {
        for immediate in [-32768i32, -4, 0, 0x7FFF] {
            roundtrip(
                enc_s(opcode, 4, 5, (immediate as u32) & 0xFFFF),
                "store",
            );
        }
    }
    for opcode in [op::ECALL, op::MRET, op::EBREAK, op::WFI] {
        roundtrip(opcode << 26, "system");
    }
    for csr in [0x300u32, 0x304, 0x305, 0x340, 0x341, 0x342, 0x343, 0x344, 0x7C0] {
        for opcode in [op::CSRRW, op::CSRRS, op::CSRRC] {
            roundtrip(enc_i(opcode, 4, 6, csr), "csr register");
        }
        for opcode in [op::CSRRWI, op::CSRRSI, op::CSRRCI] {
            for immediate in 0..=15u32 {
                roundtrip(enc_i(opcode, 4, immediate, csr), "csr immediate");
            }
        }
    }
    roundtrip(op::HALT << 26, "halt");
}

#[test]
fn a_whole_program_round_trips_through_disassembly_text() {
    let source = "\
_start:
    li   a0, 0x00701000
    li   t0, 'h'
    sb   t0, 0(a0)
    call emit
    beqz a0, done
    la   t1, message
    lw   t2, 4(t1)
    sw   t2, 8(t1)
    jal  ra, done
done:
    li   a0, 0
    halt
emit:
    lbu  t1, 0(a0)
    bnez t1, emit
    ret
message:
    .asciz \"hi\"
";
    let image = assemble(source, 0).expect("assembles");
    let lines = disassemble_image(&image);
    let text = lines
        .iter()
        .map(|line| line.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let rebuilt = assemble(&text, 0).expect("disassembly reassembles");
    assert_eq!(rebuilt.payload, image.payload);
}
