//! ISA §5 conformance vectors: loads, stores, alignment faults and access faults.

mod common;

use common::*;
use vcpu::Memory;

const DEV: u32 = 0x1000_0000;

#[test]
fn lb_sign_extends_byte() {
    let mut bus = bus_with_words(&[i(op::LB, 1, 0, 0x100)]);
    bus.write8(0x100, 0x80).unwrap();
    let mut m = Machine::new(bus);
    assert_eq!(m.step(), StepResult::Executed);
    assert_eq!(m.gpr(1), 0xFFFF_FF80);
}

#[test]
fn lbu_zero_extends_byte() {
    let mut bus = bus_with_words(&[i(op::LBU, 1, 0, 0x100)]);
    bus.write8(0x100, 0x80).unwrap();
    let mut m = Machine::new(bus);
    m.step();
    assert_eq!(m.gpr(1), 0x80);
}

#[test]
fn lh_sign_extends_halfword() {
    let mut bus = bus_with_words(&[i(op::LH, 1, 0, 0x200)]);
    bus.write16(0x200, 0x8000).unwrap();
    let mut m = Machine::new(bus);
    m.step();
    assert_eq!(m.gpr(1), 0xFFFF_8000);
}

#[test]
fn lhu_zero_extends_halfword() {
    let mut bus = bus_with_words(&[i(op::LHU, 1, 0, 0x200)]);
    bus.write16(0x200, 0x8000).unwrap();
    let mut m = Machine::new(bus);
    m.step();
    assert_eq!(m.gpr(1), 0x0000_8000);
}

#[test]
fn lw_loads_word() {
    let mut bus = bus_with_words(&[i(op::LW, 1, 0, 0x300)]);
    bus.write32(0x300, 0x1234_5678).unwrap();
    let mut m = Machine::new(bus);
    m.step();
    assert_eq!(m.gpr(1), 0x1234_5678);
}

#[test]
fn sb_writes_low_byte_only() {
    let mut bus = bus_with_words(&[s(op::SB, 1, 0, 0x10)]);
    bus.write32(0x10, 0xFFFF_FFFF).unwrap();
    let mut m = Machine::new(bus);
    m.set_gpr(1, 0x1234_5678);
    m.step();
    assert_eq!(m.bus().ram().bytes()[0x10], 0x78);
    assert_eq!(m.bus().ram().bytes()[0x11], 0xFF);
}

#[test]
fn sh_writes_low_halfword_only() {
    let bus = bus_with_words(&[s(op::SH, 1, 0, 0x20)]);
    let mut m = Machine::new(bus);
    m.set_gpr(1, 0x1234_5678);
    m.step();
    assert_eq!(m.bus().ram().read16(0x20), Some(0x5678));
}

#[test]
fn sw_writes_word() {
    let bus = bus_with_words(&[s(op::SW, 1, 0, 0x30)]);
    let mut m = Machine::new(bus);
    m.set_gpr(1, 0x1234_5678);
    m.step();
    assert_eq!(m.bus().ram().read32(0x30), Some(0x1234_5678));
}

#[test]
fn lw_misaligned_traps_without_writing_rd() {
    let mut m = machine(&[i(op::LW, 1, 0, 0x101)]);
    m.set_gpr(1, 0xAA);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 4, 0, 0x101);
    assert_eq!(m.gpr(1), 0xAA);
}

#[test]
fn lh_misaligned_traps() {
    let mut m = machine(&[i(op::LH, 1, 0, 0x201)]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 4, 0, 0x201);
}

#[test]
fn sw_misaligned_traps() {
    let mut m = machine(&[s(op::SW, 1, 0, 0x102)]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 6, 0, 0x102);
}

#[test]
fn sh_misaligned_traps() {
    let mut m = machine(&[s(op::SH, 1, 0, 0x103)]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 6, 0, 0x103);
}

#[test]
fn load_from_unmapped_address_faults() {
    let mut m = machine(&[i(op::LB, 1, 2, 0)]);
    m.set_gpr(2, 0x8000_0000);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 5, 0, 0x8000_0000);
}

#[test]
fn store_to_unmapped_address_faults() {
    let mut m = machine(&[s(op::SW, 1, 2, 0)]);
    m.set_gpr(2, 0x2000_0000);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 7, 0, 0x2000_0000);
}

#[test]
fn load_just_past_ram_end_faults() {
    // RAM is 0x4000 bytes: 0x4000 is aligned but unmapped (the framebuffer region in the full map).
    let mut m = machine(&[i(op::LW, 1, 2, 0)]);
    m.set_gpr(2, 0x4000);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 5, 0, 0x4000);
}

#[test]
fn store_then_load_round_trips() {
    let mut m = machine(&[s(op::SW, 1, 0, 0x40), i(op::LW, 3, 0, 0x40)]);
    m.set_gpr(1, 0xDEAD_BEEF);
    m.step();
    m.step();
    assert_eq!(m.gpr(3), 0xDEAD_BEEF);
}

#[test]
fn negative_offset_addresses_below_base() {
    let mut m = machine(&[
        s(op::SB, 1, 2, (-4i32) as u32),
        i(op::LB, 3, 2, (-4i32) as u32),
    ]);
    m.set_gpr(2, 0x200);
    m.set_gpr(1, 0x80);
    m.step();
    m.step();
    assert_eq!(m.gpr(3), 0xFFFF_FF80);
}

#[test]
fn mapped_device_serves_loads() {
    let mut bus = bus_with_words(&[i(op::LW, 1, 2, 4)]);
    let mut dev = TestDevice::new(DEV, 0x100);
    assert!(dev.write_window(4, &0x1234_5678u32.to_le_bytes()));
    bus.map(DEV, 0x100, dev).unwrap();
    let mut m = Machine::new(bus);
    m.set_gpr(2, DEV);
    m.step();
    assert_eq!(m.gpr(1), 0x1234_5678);
}

#[test]
fn mapped_device_records_stores() {
    let mut bus = bus_with_words(&[s(op::SW, 1, 2, 4)]);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    let mut m = Machine::new(bus);
    m.set_gpr(2, DEV);
    m.set_gpr(1, 0xCAFE_F00D);
    m.step();
    let writes = m.bus().device_as::<TestDevice>(DEV).unwrap().writes();
    assert_eq!(writes.len(), 1);
    assert_eq!(
        writes[0],
        vcpu::WriteRecord {
            addr: DEV + 4,
            value: 0xCAFE_F00D,
            width: 4
        }
    );
}

#[test]
fn device_reads_are_zero_filled_when_window_is_empty() {
    let mut bus = bus_with_words(&[i(op::LW, 1, 2, 0)]);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    let mut m = Machine::new(bus);
    m.set_gpr(2, DEV);
    m.step();
    assert_eq!(m.gpr(1), 0);
    assert_eq!(m.csr(csr::MCAUSE), Some(0));
}

#[test]
fn lhu_misaligned_traps() {
    let mut m = machine(&[i(op::LHU, 1, 0, 0x201)]);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 4, 0, 0x201);
}

#[test]
fn sb_to_unmapped_address_faults() {
    let mut m = machine(&[s(op::SB, 1, 2, 0)]);
    m.set_gpr(2, 0x2000_0000);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 7, 0, 0x2000_0000);
}

#[test]
fn sh_to_unmapped_address_faults() {
    let mut m = machine(&[s(op::SH, 1, 2, 0)]);
    m.set_gpr(2, 0x2000_0000);
    arm_trap(&mut m);
    assert_eq!(m.step(), StepResult::Trapped);
    assert_trap(&m, 7, 0, 0x2000_0000);
}
