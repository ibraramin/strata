//! Reserved encodings must render as `.word`, never as an instruction.

use vasm::{Image, disassemble_image, disassemble_word};

#[test]
fn reserved_encodings_are_rejected_by_disassemble_word() {
    // ALU_R funct 15 (reserved).
    assert_eq!(
        disassemble_word((4 << 21) | (5 << 16) | (6 << 11) | 15),
        None
    );
    // SLLI with imm[15:5] != 0 (shift amount 32).
    assert_eq!(disassemble_word((0x07 << 26) | (4 << 21) | (5 << 16) | 32), None);
    // LUI and AUIPC with the reserved U-format bit 20 set.
    assert_eq!(disassemble_word((0x0A << 26) | (4 << 21) | (1 << 20)), None);
    assert_eq!(disassemble_word((0x0B << 26) | (4 << 21) | (1 << 20)), None);
    // System instructions with unused field bits set.
    assert_eq!(disassemble_word((0x1C << 26) | 1), None);
    assert_eq!(disassemble_word((0x1D << 26) | 1), None);
    assert_eq!(disassemble_word((0x1E << 26) | 1), None);
    assert_eq!(disassemble_word((0x1F << 26) | 1), None);
    // CSR instruction with imm[15:12] != 0.
    assert_eq!(
        disassemble_word((0x20 << 26) | (4 << 21) | (5 << 16) | 0x1000),
        None
    );
    // Reserved opcodes.
    assert_eq!(disassemble_word(0x27 << 26), None);
    assert_eq!(disassemble_word(0x3F << 26), None);
}

#[test]
fn disassembly_text_marks_reserved_words_and_trailing_bytes() {
    let reserved = 0x27u32 << 26;
    let mut payload = reserved.to_le_bytes().to_vec();
    payload.push(0xFF);
    let image = Image {
        entry: 0,
        load_addr: 0,
        stack_top: 0,
        payload,
    };
    let lines = disassemble_image(&image);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].text, format!(".word {reserved:#010x}"));
    assert!(!lines[0].is_byte);
    assert_eq!(lines[1].text, ".byte 0xff");
    assert!(lines[1].is_byte);
}
