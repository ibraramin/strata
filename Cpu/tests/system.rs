//! ISA §6–§8 conformance vectors: traps, CSRs, HALT, interrupts and WFI.

mod common;

use common::*;
use vcpu::{Memory, RunStop, TestDevice};

const DEV: u32 = 0x1000_0000;

#[test]
fn ecall_traps_with_cause_11() {
    let mut m = machine(&[ECALL]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 11, 0, 0);
    assert_eq!(m.pc(), HANDLER);
}

#[test]
fn ebreak_traps_with_cause_3() {
    let mut m = machine(&[EBREAK]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 3, 0, 0);
}

#[test]
fn system_instruction_with_nonzero_unused_fields_is_illegal() {
    let word = ECALL | (1 << 21);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn ebreak_without_handler_stops_the_machine() {
    let mut m = machine(&[EBREAK]);
    assert_eq!(m.step(), StepResult::UnhandledTrap);
    assert_eq!(
        m.state(),
        State::UnhandledTrap {
            cause: 3,
            mtval: 0,
            pc: 0
        }
    );
    assert_eq!(m.step(), StepResult::Stopped);
}

#[test]
fn trap_saves_mie_and_clears_it() {
    let mut m = machine(&[ECALL]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    m.step();
    assert_eq!(m.csr(csr::MSTATUS), Some(csr::MSTATUS_MPIE));
}

#[test]
fn mret_restores_mie_and_sets_mpie() {
    let mut m = machine(&[MRET]);
    assert!(m.set_csr(csr::MEPC, 0x40));
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE | csr::MSTATUS_MPIE));
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.pc(), 0x40);
    assert_eq!(
        m.csr(csr::MSTATUS),
        Some(csr::MSTATUS_MIE | csr::MSTATUS_MPIE)
    );
}

#[test]
fn mret_with_clear_mpie_leaves_mie_clear() {
    let mut m = machine(&[MRET]);
    assert!(m.set_csr(csr::MEPC, 0x40));
    m.step();
    assert_eq!(m.pc(), 0x40);
    assert_eq!(m.csr(csr::MSTATUS), Some(csr::MSTATUS_MPIE));
}

#[test]
fn misaligned_mepc_faults_at_fetch() {
    let mut m = machine(&[MRET]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MEPC, 0x42));
    m.step(); // MRET: pc = 0x42
    assert_eq!(m.pc(), 0x42);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 1, 0x42, 0x42);
}

#[test]
fn fetch_from_non_ram_faults() {
    let mut m = machine(&[]);
    arm_trap(&mut m);
    m.set_pc(0x8000_0000);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 1, 0x8000_0000, 0x8000_0000);
}

#[test]
fn trap_from_handler_records_handler_pc() {
    let mut bus = bus_with_words(&[ECALL]);
    bus.write32(HANDLER, 0x30 << 26).unwrap(); // reserved opcode
    let mut m = Machine::new(bus);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_eq!(m.pc(), HANDLER);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, HANDLER, 0x30 << 26);
    assert_eq!(m.pc(), HANDLER);
}

#[test]
fn csrrw_swaps_values() {
    let mut m = machine(&[i(op::CSRRW, 2, 1, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x1111));
    m.set_gpr(1, 0x2222);
    m.step();
    assert_eq!(m.gpr(2), 0x1111);
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x2222));
}

#[test]
fn csrrs_sets_bits() {
    let mut m = machine(&[i(op::CSRRS, 2, 1, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x10));
    m.set_gpr(1, 0x01);
    m.step();
    assert_eq!(m.gpr(2), 0x10);
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x11));
}

#[test]
fn csrrs_with_zero_register_does_not_write() {
    let mut m = machine(&[i(op::CSRRS, 2, 0, csr::MTVEC)]);
    assert!(m.set_csr(csr::MTVEC, 0x2000));
    m.step();
    assert_eq!(m.gpr(2), 0x2000);
    assert_eq!(m.csr(csr::MTVEC), Some(0x2000));
}

#[test]
fn csrrc_clears_bits() {
    let mut m = machine(&[i(op::CSRRC, 2, 1, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x13));
    m.set_gpr(1, 0x01);
    m.step();
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x12));
}

#[test]
fn csrrwi_writes_uimm4() {
    let mut m = machine(&[i(op::CSRRWI, 2, 3, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x99));
    m.step();
    assert_eq!(m.gpr(2), 0x99);
    assert_eq!(m.csr(csr::MSCRATCH), Some(3));
}

#[test]
fn csrrsi_skips_write_when_uimm_is_zero() {
    let mut m = machine(&[i(op::CSRRSI, 2, 0, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x99));
    m.step();
    assert_eq!(m.gpr(2), 0x99);
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x99));
}

#[test]
fn csrrci_clears_bits() {
    let mut m = machine(&[i(op::CSRRCI, 2, 1, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x13));
    m.step();
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x12));
}

#[test]
fn csrrc_with_zero_register_does_not_write() {
    // ISA §7: CSRRC with rs1 = r0 performs no write (including no side effects). For a
    // value-idempotent CSR the suppressed write is unobservable (`old & !0 == old`), so the
    // signal here is `rd = old`: a skip path that also skipped the rd read would fail.
    let mut m = machine(&[i(op::CSRRC, 2, 0, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x13));
    m.step();
    assert_eq!(m.gpr(2), 0x13);
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x13));
}

#[test]
fn csrrsi_sets_bits() {
    // The set path of CSRRSI (uimm4 != 0) had no vector before the S1 audit.
    let mut m = machine(&[i(op::CSRRSI, 2, 1, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x10));
    m.step();
    assert_eq!(m.gpr(2), 0x10);
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x11));
}

#[test]
fn csrrci_with_zero_uimm_does_not_write() {
    // ISA §7: CSRRCI with uimm4 = 0 performs no write. As with CSRRC/rs1 = r0, only `rd = old`
    // is observable; the skipped write leaves the value unchanged either way.
    let mut m = machine(&[i(op::CSRRCI, 2, 0, csr::MSCRATCH)]);
    assert!(m.set_csr(csr::MSCRATCH, 0x13));
    m.step();
    assert_eq!(m.gpr(2), 0x13);
    assert_eq!(m.csr(csr::MSCRATCH), Some(0x13));
}

#[test]
fn csr_reserved_immediate_bits_are_illegal() {
    let word = (op::CSRRW << 26) | (1 << 21) | (1 << 12) | csr::MSCRATCH;
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn unknown_csr_is_illegal() {
    let word = i(op::CSRRW, 1, 0, 0x123);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn mtvec_write_masks_low_bits() {
    let mut m = machine(&[i(op::CSRRW, 0, 1, csr::MTVEC)]);
    m.set_gpr(1, 0x1237);
    m.step();
    assert_eq!(m.csr(csr::MTVEC), Some(0x1234));
}

#[test]
fn mstatus_write_masks_unimplemented_bits() {
    let mut m = machine(&[i(op::CSRRW, 0, 1, csr::MSTATUS)]);
    m.set_gpr(1, u32::MAX);
    m.step();
    assert_eq!(
        m.csr(csr::MSTATUS),
        Some(csr::MSTATUS_MIE | csr::MSTATUS_MPIE)
    );
}

#[test]
fn mie_write_masks_to_three_lines() {
    let mut m = machine(&[i(op::CSRRW, 0, 1, csr::MIE)]);
    m.set_gpr(1, 0xFF);
    m.step();
    assert_eq!(m.csr(csr::MIE), Some(0x7));
}

#[test]
fn mtval_is_read_only() {
    let mut m = machine(&[i(op::CSRRW, 2, 1, csr::MTVAL)]);
    m.set_gpr(1, 0x1234);
    m.step();
    assert_eq!(m.gpr(2), 0);
    assert_eq!(m.csr(csr::MTVAL), Some(0));
}

#[test]
fn mip_is_read_only() {
    let mut m = machine(&[i(op::CSRRW, 2, 1, csr::MIP)]);
    m.set_gpr(1, 0x7);
    m.step();
    assert_eq!(m.gpr(2), 0);
    assert_eq!(m.csr(csr::MIP), Some(0));
}

#[test]
fn halt_uses_full_32_bit_a0_status() {
    let mut m = machine(&[HALT]);
    m.set_gpr(4, u32::MAX);
    assert_eq!(m.step(), StepResult::Halted);
    assert_eq!(m.state(), State::Halted { status: u32::MAX });
    assert_eq!(m.step(), StepResult::Stopped);
}

#[test]
fn halt_with_zero_status() {
    let mut m = machine(&[HALT]);
    assert_eq!(m.step(), StepResult::Halted);
    assert_eq!(m.state(), State::Halted { status: 0 });
}

#[test]
fn interrupt_is_taken_before_the_next_instruction() {
    let mut m = machine(&[0x0000_0000]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    assert!(m.set_csr(csr::MIE, 0x1));
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::Interrupt);
    assert_trap(&m, 0x8000_0000, 0, 0);
    assert_eq!(m.pc(), HANDLER);
    assert_eq!(m.instr_count(), 0);
    assert_eq!(m.csr(csr::MSTATUS), Some(csr::MSTATUS_MPIE));
}

#[test]
fn interrupt_is_not_taken_when_globally_disabled() {
    let mut m = machine(&[0x0000_0000]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MIE, 0x1));
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.pc(), 4);
    assert_eq!(m.csr(csr::MCAUSE), Some(0));
}

#[test]
fn interrupt_is_not_taken_when_source_disabled() {
    let mut m = machine(&[0x0000_0000]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    m.set_irq_line(1, true);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.pc(), 4);
}

#[test]
fn interrupt_priority_is_the_lowest_line() {
    let mut m = machine(&[0x0000_0000]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    assert!(m.set_csr(csr::MIE, 0x3));
    m.set_irq_line(1, true);
    m.set_irq_line(0, true);
    m.step();
    assert_trap(&m, 0x8000_0000, 0, 0);
}

#[test]
fn interrupt_resumes_after_mret() {
    let mut m = machine(&[0x0000_0000]);
    m.bus_mut().write32(HANDLER, MRET).unwrap();
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    assert!(m.set_csr(csr::MIE, 0x1));
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::Interrupt);
    assert_eq!(m.pc(), HANDLER);
    m.set_irq_line(0, false);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.pc(), 0);
    assert_eq!(
        m.csr(csr::MSTATUS),
        Some(csr::MSTATUS_MIE | csr::MSTATUS_MPIE)
    );
}

#[test]
fn wfi_without_wake_suspends() {
    let mut m = machine(&[WFI]);
    assert_eq!(m.step(), StepResult::Suspended);
    assert_eq!(m.state(), State::Suspended);
    assert_eq!(m.pc(), 0);
    let count = m.instr_count();
    assert_eq!(m.step(), StepResult::Suspended);
    assert_eq!(m.instr_count(), count);
    assert_eq!(m.pc(), 0);
}

#[test]
fn wfi_retires_when_wake_condition_already_holds() {
    let mut m = machine(&[WFI]);
    assert!(m.set_csr(csr::MIE, 0x1));
    m.set_irq_line(0, true);
    // mstatus.MIE = 0, so the WFI retires without taking an interrupt.
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.pc(), 4);
    assert_eq!(m.state(), State::Running);
}

#[test]
fn interrupt_preempts_wfi_before_it_executes() {
    // A pending enabled interrupt is taken between instructions, so the WFI never runs and
    // `mepc` is the WFI address itself (ISA §8).
    let mut m = machine(&[WFI]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    assert!(m.set_csr(csr::MIE, 0x1));
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::Interrupt);
    assert_trap(&m, 0x8000_0000, 0, 0);
    assert_eq!(m.pc(), HANDLER);
    assert_eq!(m.instr_count(), 0);
}

#[test]
fn wfi_wakes_when_line_arrives() {
    let mut m = machine(&[WFI]);
    assert!(m.set_csr(csr::MIE, 0x1));
    assert_eq!(m.step(), StepResult::Suspended);
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.pc(), 4);
    assert_eq!(m.state(), State::Running);
}

#[test]
fn wfi_wake_with_interrupt_enters_handler_after_wfi() {
    let mut m = machine(&[WFI]);
    arm_trap(&mut m);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    assert!(m.set_csr(csr::MIE, 0x1));
    assert_eq!(m.step(), StepResult::Suspended);
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::Interrupt);
    assert_trap(&m, 0x8000_0000, 4, 0);
    assert_eq!(m.pc(), HANDLER);
}

#[test]
fn wfi_ignores_lines_without_the_mie_bit() {
    let mut m = machine(&[WFI]);
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::Suspended);
    assert_eq!(m.state(), State::Suspended);
}

#[test]
fn wfi_deadlock_state_is_observable() {
    let mut m = machine(&[WFI]);
    m.step();
    assert_eq!(m.state(), State::Suspended);
    assert!(!m.wake_condition());
}

#[test]
fn device_irq_levels_appear_in_mip() {
    let mut bus = bus_with_words(&[]);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    let mut m = Machine::new(bus);
    m.bus_mut()
        .device_as_mut::<TestDevice>(DEV)
        .unwrap()
        .set_irq(1, true);
    assert_eq!(m.csr(csr::MIP), Some(0x2));
    assert!(!m.wake_condition());
}

#[test]
fn injected_irq_lines_appear_in_mip() {
    let mut m = machine(&[]);
    m.set_irq_line(1, true);
    assert_eq!(m.csr(csr::MIP), Some(2));
    m.set_irq_line(1, false);
    assert_eq!(m.csr(csr::MIP), Some(0));
}

#[test]
fn zero_register_writes_are_ignored() {
    let mut m = machine(&[i(op::ADDI, 0, 0, 5)]);
    m.step();
    assert_eq!(m.gpr(0), 0);
}

#[test]
fn reserved_registers_read_zero() {
    let mut m = machine(&[
        i(op::ADDI, 28, 0, 7),
        i(op::ADDI, 29, 0, 9),
        r(op::ALU_R, 3, 28, 29, fun::ADD),
    ]);
    m.step();
    m.step();
    assert_eq!(m.gpr(28), 0);
    assert_eq!(m.gpr(29), 0);
    m.step();
    assert_eq!(m.gpr(3), 0);
}

#[test]
fn instruction_count_tracks_fetches() {
    let mut m = machine(&[i(op::ADDI, 1, 0, 1), i(op::ADDI, 2, 0, 2), HALT]);
    assert_eq!(m.instr_count(), 0);
    m.step();
    m.step();
    assert_eq!(m.instr_count(), 2);
    m.step();
    assert_eq!(m.instr_count(), 3);
    assert!(m.state().is_halted());
}

#[test]
fn cloned_machine_is_independent() {
    let mut m = machine(&[i(op::ADDI, 1, 0, 1), i(op::ADDI, 1, 1, 1)]);
    m.step();
    let mut clone = m.clone();
    m.step();
    clone.step();
    assert_eq!(m.gpr(1), 2);
    assert_eq!(clone.gpr(1), 2);
    m.bus_mut().write32(0x800, 0xDEAD_BEEF).unwrap();
    assert_eq!(m.bus().ram().read32(0x800), Some(0xDEAD_BEEF));
    assert_eq!(clone.bus().ram().read32(0x800), Some(0));
}

#[test]
fn run_until_stops_on_budget() {
    let mut m = machine(&[]);
    let report = m.run_until(|_| false, 10);
    assert_eq!(report.stop, RunStop::MaxInstrs);
    assert_eq!(report.executed, 10);
    assert_eq!(m.instr_count(), 10);
}

#[test]
fn run_until_stops_on_condition() {
    let mut m = machine(&[
        i(op::ADDI, 1, 0, 1),
        i(op::ADDI, 2, 0, 2),
        i(op::ADDI, 3, 0, 3),
    ]);
    let report = m.run_until(|m| m.gpr(2) == 2, 10);
    assert_eq!(report.stop, RunStop::ConditionMet);
    assert_eq!(report.executed, 2);
    assert_eq!(m.pc(), 8);
}

#[test]
fn run_until_reports_halt_status() {
    let mut m = machine(&[HALT]);
    m.set_gpr(4, 5);
    let report = m.run_until(|_| false, 10);
    assert_eq!(report.stop, RunStop::Halted { status: 5 });
    assert_eq!(report.executed, 1);
}

#[test]
fn run_until_reports_suspension() {
    let mut m = machine(&[WFI]);
    let report = m.run_until(|_| false, 10);
    assert_eq!(report.stop, RunStop::Suspended);
    assert_eq!(report.executed, 1);
}

#[test]
fn run_until_reports_unhandled_trap() {
    let mut m = machine(&[EBREAK]);
    let report = m.run_until(|_| false, 10);
    assert_eq!(
        report.stop,
        RunStop::UnhandledTrap {
            cause: 3,
            mtval: 0,
            pc: 0
        }
    );
}

#[test]
fn run_until_is_bounded_when_fetch_faults_repeat() {
    // Guest-writable mtvec pointing at an aligned but unmapped address: every fetch faults and
    // re-vectors to the same address. The step budget must still terminate the run.
    let mut m = machine(&[]);
    let past_ram = RAM_SIZE; // first aligned address after the test RAM
    assert!(m.set_csr(csr::MTVEC, past_ram));
    m.set_pc(past_ram);
    let report = m.run_until(|_| false, 10);
    assert_eq!(report.stop, RunStop::MaxInstrs);
    assert_eq!(report.executed, 0);
    assert_eq!(m.csr(csr::MCAUSE), Some(csr::CAUSE_FETCH_FAULT));
    assert_eq!(m.csr(csr::MEPC), Some(past_ram));
    assert_eq!(m.instr_count(), 0);
}

#[test]
fn wake_condition_reports_pending_enabled_interrupt() {
    let mut m = machine(&[]);
    assert!(!m.wake_condition());
    assert!(m.set_csr(csr::MIE, 0x1));
    m.set_irq_line(0, true);
    // Independent of mstatus.MIE (ISA §8): the global enable is still 0 here.
    assert!(m.wake_condition());
    assert_eq!(m.csr(csr::MSTATUS), Some(0));
}

#[test]
fn instruction_count_includes_trapping_instructions() {
    let mut m = machine(&[0x30 << 26]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_eq!(m.instr_count(), 1);
}

#[test]
fn interrupt_with_no_handler_stops_the_machine() {
    let mut m = machine(&[0x0000_0000]);
    assert!(m.set_csr(csr::MSTATUS, csr::MSTATUS_MIE));
    assert!(m.set_csr(csr::MIE, 0x1));
    m.set_irq_line(0, true);
    assert_eq!(m.step(), StepResult::UnhandledTrap);
    assert_eq!(
        m.state(),
        State::UnhandledTrap {
            cause: 0x8000_0000,
            mtval: 0,
            pc: 0
        }
    );
}

#[test]
fn mret_reserved_field_is_illegal() {
    let word = MRET | (1 << 16);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn ebreak_reserved_field_is_illegal() {
    let word = EBREAK | (1 << 21);
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}

#[test]
fn wfi_reserved_field_is_illegal() {
    let word = WFI | 1;
    let mut m = machine(&[word]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 2, 0, word);
}
