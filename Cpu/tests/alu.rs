//! ISA §4 arithmetic/logic and upper-immediate conformance vectors.

mod common;

use common::*;

#[test]
fn add_adds_registers() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::ADD)]);
    m.set_gpr(1, 40);
    m.set_gpr(2, 2);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.gpr(3), 42);
    assert_eq!(m.pc(), 4);
}

#[test]
fn add_wraps_at_32_bits() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::ADD)]);
    m.set_gpr(1, u32::MAX);
    m.set_gpr(2, 1);
    m.step();
    assert_eq!(m.gpr(3), 0);
}

#[test]
fn sub_wraps_at_32_bits() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SUB)]);
    m.set_gpr(1, 0);
    m.set_gpr(2, 1);
    m.step();
    assert_eq!(m.gpr(3), u32::MAX);
}

#[test]
fn and_is_bitwise() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::AND)]);
    m.set_gpr(1, 0xF0F0_F0F0);
    m.set_gpr(2, 0x0FF0_0FF0);
    m.step();
    assert_eq!(m.gpr(3), 0x00F0_00F0);
}

#[test]
fn or_is_bitwise() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::OR)]);
    m.set_gpr(1, 0xF0F0_0000);
    m.set_gpr(2, 0x0000_0F0F);
    m.step();
    assert_eq!(m.gpr(3), 0xF0F0_0F0F);
}

#[test]
fn xor_is_bitwise() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::XOR)]);
    m.set_gpr(1, 0xFFFF_0000);
    m.set_gpr(2, 0x0F0F_0F0F);
    m.step();
    assert_eq!(m.gpr(3), 0xF0F0_0F0F);
}

#[test]
fn sll_masks_shift_amount() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SLL)]);
    m.set_gpr(1, 1);
    m.set_gpr(2, 33);
    m.step();
    assert_eq!(m.gpr(3), 2);
}

#[test]
fn srl_is_logical() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SRL)]);
    m.set_gpr(1, 0x8000_0000);
    m.set_gpr(2, 4);
    m.step();
    assert_eq!(m.gpr(3), 0x0800_0000);
}

#[test]
fn sra_is_arithmetic() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SRA)]);
    m.set_gpr(1, 0x8000_0000);
    m.set_gpr(2, 4);
    m.step();
    assert_eq!(m.gpr(3), 0xF800_0000);
}

#[test]
fn slt_compares_signed() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SLT)]);
    m.set_gpr(1, u32::MAX); // -1
    m.set_gpr(2, 0);
    m.step();
    assert_eq!(m.gpr(3), 1);
}

#[test]
fn slt_is_false_for_larger_signed() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SLT)]);
    m.set_gpr(1, 0x7FFF_FFFF);
    m.set_gpr(2, u32::MAX); // -1
    m.step();
    assert_eq!(m.gpr(3), 0);
}

#[test]
fn sltu_compares_unsigned() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SLTU)]);
    m.set_gpr(1, u32::MAX);
    m.set_gpr(2, 0);
    m.step();
    assert_eq!(m.gpr(3), 0);
}

#[test]
fn sltu_is_true_for_low_values() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::SLTU)]);
    m.set_gpr(1, 1);
    m.set_gpr(2, 0x8000_0000);
    m.step();
    assert_eq!(m.gpr(3), 1);
}

#[test]
fn mul_keeps_low_32_bits() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::MUL)]);
    m.set_gpr(1, u32::MAX);
    m.set_gpr(2, 2);
    m.step();
    assert_eq!(m.gpr(3), 0xFFFF_FFFE);
}

#[test]
fn div_truncates_toward_zero() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::DIV)]);
    m.set_gpr(1, (-7i32) as u32);
    m.set_gpr(2, 2);
    m.step();
    assert_eq!(m.gpr(3), (-3i32) as u32);
}

#[test]
fn div_by_zero_is_all_ones() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::DIV)]);
    m.set_gpr(1, 5);
    m.step();
    assert_eq!(m.gpr(3), u32::MAX);
}

#[test]
fn div_int_min_by_minus_one_is_int_min() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::DIV)]);
    m.set_gpr(1, 0x8000_0000);
    m.set_gpr(2, u32::MAX);
    m.step();
    assert_eq!(m.gpr(3), 0x8000_0000);
}

#[test]
fn divu_divides_unsigned() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::DIVU)]);
    m.set_gpr(1, 100);
    m.set_gpr(2, 7);
    m.step();
    assert_eq!(m.gpr(3), 14);
}

#[test]
fn divu_by_zero_is_all_ones() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::DIVU)]);
    m.set_gpr(1, 100);
    m.step();
    assert_eq!(m.gpr(3), u32::MAX);
}

#[test]
fn rem_sign_follows_dividend() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::REM)]);
    m.set_gpr(1, (-7i32) as u32);
    m.set_gpr(2, 2);
    m.step();
    assert_eq!(m.gpr(3), (-1i32) as u32);
}

#[test]
fn rem_by_zero_returns_dividend() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::REM)]);
    m.set_gpr(1, 5);
    m.step();
    assert_eq!(m.gpr(3), 5);
}

#[test]
fn rem_int_min_by_minus_one_is_zero() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::REM)]);
    m.set_gpr(1, 0x8000_0000);
    m.set_gpr(2, u32::MAX);
    m.step();
    assert_eq!(m.gpr(3), 0);
}

#[test]
fn remu_remainder() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::REMU)]);
    m.set_gpr(1, 100);
    m.set_gpr(2, 7);
    m.step();
    assert_eq!(m.gpr(3), 2);
}

#[test]
fn reserved_funct_is_illegal() {
    let word = r(op::ALU_R, 1, 2, 3, 15);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn reserved_opcode_is_illegal() {
    let word = 0x30 << 26;
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn addi_sign_extends_immediate() {
    let mut m = machine(&[i(op::ADDI, 3, 1, (-100i32) as u32)]);
    m.set_gpr(1, 10);
    m.step();
    assert_eq!(m.gpr(3), (-90i32) as u32);
}

#[test]
fn addi_wraps() {
    let mut m = machine(&[i(op::ADDI, 3, 1, 1)]);
    m.set_gpr(1, u32::MAX);
    m.step();
    assert_eq!(m.gpr(3), 0);
}

#[test]
fn andi_masks() {
    let mut m = machine(&[i(op::ANDI, 3, 1, 0x00FF)]);
    m.set_gpr(1, u32::MAX);
    m.step();
    assert_eq!(m.gpr(3), 0xFF);
}

#[test]
fn ori_sets_bits() {
    let mut m = machine(&[i(op::ORI, 3, 1, 0x0F00)]);
    m.set_gpr(1, 0x00F0);
    m.step();
    assert_eq!(m.gpr(3), 0x0FF0);
}

#[test]
fn xori_flips_bits() {
    let mut m = machine(&[i(op::XORI, 3, 1, 0x00FF)]);
    m.set_gpr(1, 0x1234);
    m.step();
    assert_eq!(m.gpr(3), 0x12CB);
}

#[test]
fn slti_compares_signed() {
    let mut m = machine(&[i(op::SLTI, 3, 1, 0)]);
    m.set_gpr(1, (-5i32) as u32);
    m.step();
    assert_eq!(m.gpr(3), 1);
}

#[test]
fn sltiu_compares_unsigned() {
    let mut m = machine(&[i(op::SLTIU, 3, 1, u32::MAX)]);
    m.set_gpr(1, 5);
    m.step();
    assert_eq!(m.gpr(3), 1);
}

#[test]
fn slli_shifts_left() {
    let mut m = machine(&[i(op::SLLI, 3, 1, 31)]);
    m.set_gpr(1, 1);
    m.step();
    assert_eq!(m.gpr(3), 0x8000_0000);
}

#[test]
fn srli_shifts_logical() {
    let mut m = machine(&[i(op::SRLI, 3, 1, 31)]);
    m.set_gpr(1, 0x8000_0000);
    m.step();
    assert_eq!(m.gpr(3), 1);
}

#[test]
fn srai_shifts_arithmetic() {
    let mut m = machine(&[i(op::SRAI, 3, 1, 4)]);
    m.set_gpr(1, 0x8000_0000);
    m.step();
    assert_eq!(m.gpr(3), 0xF800_0000);
}

#[test]
fn shift_immediate_reserved_bits_are_illegal() {
    // imm[15:5] must be zero for SLLI/SRLI/SRAI; bit 5 is set here.
    let word = i(op::SLLI, 3, 1, 0x20);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn lui_loads_upper_immediate() {
    let mut m = machine(&[u(op::LUI, 1, 0x12345)]);
    m.step();
    assert_eq!(m.gpr(1), 0x1234_5000);
}

#[test]
fn lui_accepts_max_immediate() {
    let mut m = machine(&[u(op::LUI, 1, 0xFFFFF)]);
    m.step();
    assert_eq!(m.gpr(1), 0xFFFF_F000);
}

#[test]
fn lui_reserved_bit_20_is_illegal() {
    let word = (op::LUI << 26) | (1 << 21) | (1 << 20);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn auipc_reserved_bit_20_is_illegal() {
    // ISA §3: bit 20 is reserved for *every* U-format instruction, not only LUI.
    let word = (op::AUIPC << 26) | (1 << 21) | (1 << 20);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn auipc_adds_the_instruction_address() {
    // Second word: pc = 4 at execution.
    let mut m = machine(&[i(op::ADDI, 1, 0, 1), u(op::AUIPC, 3, 1)]);
    m.step();
    m.step();
    assert_eq!(m.gpr(3), 0x1004);
}

#[test]
fn remu_by_zero_returns_dividend() {
    let mut m = machine(&[r(op::ALU_R, 3, 1, 2, fun::REMU)]);
    m.set_gpr(1, u32::MAX);
    m.step();
    assert_eq!(m.gpr(3), u32::MAX);
}
