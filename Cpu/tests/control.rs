//! ISA §4 control-transfer conformance vectors: JAL, JALR and branches.

mod common;

use common::*;

#[test]
fn jal_links_and_jumps() {
    let mut m = machine(&[j(op::JAL, 1, 0x10)]);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.gpr(1), 4);
    assert_eq!(m.pc(), 0x10);
}

#[test]
fn jal_with_rd_zero_does_not_write() {
    let mut m = machine(&[j(op::JAL, 0, 0x10)]);
    m.step();
    assert_eq!(m.gpr(0), 0);
    assert_eq!(m.pc(), 0x10);
}

#[test]
fn jal_misaligned_target_traps_before_writing_rd() {
    let mut m = machine(&[j(op::JAL, 1, 0x2)]);
    m.set_gpr(1, 0xAA);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, 0x2);
    assert_eq!(m.gpr(1), 0xAA);
    assert_eq!(m.pc(), HANDLER);
}

#[test]
fn jal_backward_offset() {
    // At pc = 4, a JAL with imm = -4 returns to 0.
    let mut m = machine(&[i(op::ADDI, 1, 0, 1), j(op::JAL, 0, (-4i32) as u32)]);
    m.step();
    m.step();
    assert_eq!(m.pc(), 0);
}

#[test]
fn jalr_jumps_to_base_plus_immediate() {
    let mut m = machine(&[i(op::JALR, 1, 2, 8)]);
    m.set_gpr(2, 0x100);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.gpr(1), 4);
    assert_eq!(m.pc(), 0x108);
}

#[test]
fn jalr_misaligned_target_traps_before_writing_rd() {
    let mut m = machine(&[i(op::JALR, 1, 2, 2)]);
    m.set_gpr(2, 0x100);
    m.set_gpr(1, 0x55);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, 0x102);
    assert_eq!(m.gpr(1), 0x55);
}

#[test]
fn jalr_reads_rs1_before_writing_rd() {
    let mut m = machine(&[i(op::JALR, 1, 1, 0)]);
    m.set_gpr(1, 0x200);
    m.step();
    assert_eq!(m.pc(), 0x200);
    assert_eq!(m.gpr(1), 4);
}

#[test]
fn jalr_handles_negative_immediate() {
    let mut m = machine(&[i(op::JALR, 1, 2, (-8i32) as u32)]);
    m.set_gpr(2, 0x200);
    m.step();
    assert_eq!(m.pc(), 0x1F8);
}

#[test]
fn beq_taken() {
    let mut m = machine(&[b(op::BEQ, 1, 2, 8)]);
    m.set_gpr(1, 7);
    m.set_gpr(2, 7);
    m.step();
    assert_eq!(m.pc(), 8);
}

#[test]
fn beq_not_taken() {
    let mut m = machine(&[b(op::BEQ, 1, 2, 8)]);
    m.set_gpr(1, 7);
    m.set_gpr(2, 9);
    m.step();
    assert_eq!(m.pc(), 4);
}

#[test]
fn bne_taken() {
    let mut m = machine(&[b(op::BNE, 1, 2, 8)]);
    m.set_gpr(1, 1);
    m.set_gpr(2, 2);
    m.step();
    assert_eq!(m.pc(), 8);
}

#[test]
fn blt_compares_signed_in_b_format_field_order() {
    // B format puts rs1 in bits [25:21] and rs2 in [20:16]; a shared R-format extractor would
    // read these backwards and miss this taken branch.
    let mut m = machine(&[b(op::BLT, 1, 2, 8)]);
    m.set_gpr(1, 5);
    m.set_gpr(2, 9);
    m.step();
    assert_eq!(m.pc(), 8);
}

#[test]
fn blt_taken_for_negative_signed() {
    let mut m = machine(&[b(op::BLT, 1, 2, 8)]);
    m.set_gpr(1, u32::MAX);
    m.set_gpr(2, 0);
    m.step();
    assert_eq!(m.pc(), 8);
}

#[test]
fn bge_not_taken_for_lower_signed() {
    let mut m = machine(&[b(op::BGE, 1, 2, 8)]);
    m.set_gpr(1, 5);
    m.set_gpr(2, 9);
    m.step();
    assert_eq!(m.pc(), 4);
}

#[test]
fn bge_taken_for_equal_values() {
    let mut m = machine(&[b(op::BGE, 1, 2, 8)]);
    m.set_gpr(1, 9);
    m.set_gpr(2, 9);
    m.step();
    assert_eq!(m.pc(), 8);
}

#[test]
fn bltu_is_unsigned() {
    let mut m = machine(&[b(op::BLTU, 1, 2, 8)]);
    m.set_gpr(1, 1);
    m.set_gpr(2, 0xFFFF_FFFF);
    m.step();
    assert_eq!(m.pc(), 8);
}

#[test]
fn bgeu_is_unsigned() {
    let mut m = machine(&[b(op::BGEU, 1, 2, 8)]);
    m.set_gpr(1, 0xFFFF_FFFF);
    m.set_gpr(2, 1);
    m.step();
    assert_eq!(m.pc(), 8);
}

#[test]
fn branch_backward_offset() {
    let mut m = machine(&[
        r(op::ALU_R, 3, 0, 0, fun::ADD),
        b(op::BEQ, 0, 0, (-4i32) as u32),
    ]);
    m.step();
    m.step();
    assert_eq!(m.pc(), 0);
}

#[test]
fn taken_branch_with_misaligned_target_traps() {
    let mut m = machine(&[b(op::BEQ, 1, 2, 2)]);
    m.set_gpr(1, 3);
    m.set_gpr(2, 3);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, 2);
    assert_eq!(m.pc(), HANDLER);
}

#[test]
fn untaken_branch_with_misaligned_offset_does_not_trap() {
    // Only a control transfer that is taken has a target to check (see Cpu/README.md).
    let mut m = machine(&[b(op::BEQ, 1, 2, 2)]);
    m.set_gpr(1, 3);
    m.set_gpr(2, 4);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.pc(), 4);
    assert_eq!(m.csr(csr::MCAUSE), Some(0));
}

#[test]
fn bne_not_taken() {
    let mut m = machine(&[b(op::BNE, 1, 2, 8)]);
    m.set_gpr(1, 5);
    m.set_gpr(2, 5);
    m.step();
    assert_eq!(m.pc(), 4);
}

#[test]
fn bltu_not_taken() {
    let mut m = machine(&[b(op::BLTU, 1, 2, 8)]);
    m.set_gpr(1, 9);
    m.set_gpr(2, 1);
    m.step();
    assert_eq!(m.pc(), 4);
}

#[test]
fn bgeu_not_taken() {
    let mut m = machine(&[b(op::BGEU, 1, 2, 8)]);
    m.set_gpr(1, 1);
    m.set_gpr(2, u32::MAX);
    m.step();
    assert_eq!(m.pc(), 4);
}
