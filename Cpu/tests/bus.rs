//! Bus, RAM, device decode and snapshot-clone vectors (MEMORY-MAP §1).

use vcpu::{Bus, BusError, DEFAULT_RAM_SIZE, Device, MapError, Memory, Ram, TestDevice};

const DEV: u32 = 0x1000_0000;
const DEV2: u32 = 0x2000_0000;

#[test]
fn default_bus_has_four_mib_of_ram() {
    assert_eq!(DEFAULT_RAM_SIZE, 0x0040_0000);
    assert_eq!(Bus::new().ram_size(), DEFAULT_RAM_SIZE);
    assert_eq!(Bus::with_ram(0x4000).ram_size(), 0x4000);
}

#[test]
fn ram_read_write_round_trip() {
    let mut bus = Bus::with_ram(16);
    bus.write8(0, 0x11).unwrap();
    bus.write16(2, 0x2233).unwrap();
    bus.write32(4, 0x4455_6677).unwrap();
    bus.write32(8, 0x8899_AABB).unwrap();
    assert_eq!(bus.read8(0), Ok(0x11));
    assert_eq!(bus.read16(2), Ok(0x2233));
    assert_eq!(bus.read32(4), Ok(0x4455_6677));
    assert_eq!(bus.read32(8), Ok(0x8899_AABB));
}

#[test]
fn unmapped_and_crossing_accesses_error() {
    let mut bus = Bus::with_ram(16);
    assert_eq!(bus.read8(16), Err(BusError));
    assert_eq!(bus.read32(14), Err(BusError));
    assert_eq!(bus.write32(14, 1), Err(BusError));
    assert_eq!(bus.read32(0x8000_0000), Err(BusError));
}

#[test]
fn device_mapped_at_ram_end_is_adjacent_to_ram() {
    // MEMORY-MAP §1 depends on exactly this adjacency: VRAM starts at
    // DEFAULT_RAM_SIZE (0x0040_0000), where RAM ends. The map must accept a region based at
    // ram_size(), route it, and still fault on an access that would straddle the boundary.
    let mut bus = Bus::new();
    bus.map(
        DEFAULT_RAM_SIZE,
        0x1000,
        TestDevice::new(DEFAULT_RAM_SIZE, 0x1000),
    )
    .unwrap();

    // Last RAM word, first device word, and one past the device window. The marker is written
    // through the RAM handle, so reading it back via the bus proves the last word still routes to
    // RAM and was not shadowed by the device region (both containers would otherwise read 0).
    assert!(bus.ram_mut().write32(DEFAULT_RAM_SIZE - 4, 0xDEAD_BEEF));
    assert_eq!(bus.read32(DEFAULT_RAM_SIZE - 4), Ok(0xDEAD_BEEF));
    assert_eq!(bus.read32(DEFAULT_RAM_SIZE), Ok(0));
    assert_eq!(bus.write8(DEFAULT_RAM_SIZE, 0x5A), Ok(()));
    assert_eq!(bus.read8(DEFAULT_RAM_SIZE), Ok(0x5A));
    assert_eq!(bus.read8(DEFAULT_RAM_SIZE + 0x1000), Err(BusError));
    // An access starting in RAM and ending in the device is not split: access fault. (Only
    // discriminating because the assertions above already prove the region is routed.)
    assert_eq!(bus.read32(DEFAULT_RAM_SIZE - 2), Err(BusError));
}

#[test]
fn map_rejects_zero_length() {
    let mut bus = Bus::with_ram(16);
    assert_eq!(
        bus.map(DEV, 0, TestDevice::new(DEV, 0)),
        Err(MapError::ZeroLength)
    );
}

#[test]
fn map_rejects_overflow() {
    let mut bus = Bus::with_ram(16);
    let base = u32::MAX - 1;
    assert_eq!(
        bus.map(base, 2, TestDevice::new(base, 2)),
        Err(MapError::Overflow)
    );
}

#[test]
fn map_rejects_overlap_with_ram() {
    let mut bus = Bus::with_ram(16);
    assert_eq!(
        bus.map(0, 16, TestDevice::new(0, 16)),
        Err(MapError::Overlap)
    );
}

#[test]
fn map_rejects_overlapping_devices() {
    let mut bus = Bus::with_ram(16);
    bus.map(0x100, 0x100, TestDevice::new(0x100, 0x100))
        .unwrap();
    assert_eq!(
        bus.map(0x180, 0x100, TestDevice::new(0x180, 0x100)),
        Err(MapError::Overlap)
    );
}

#[test]
fn device_decode_routes_writes_and_reads() {
    let mut bus = Bus::with_ram(16);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    bus.write32(DEV + 4, 0xAABB_CCDD).unwrap();
    assert_eq!(bus.read32(DEV + 4), Ok(0xAABB_CCDD));
    assert_eq!(bus.read8(DEV), Ok(0));
    let writes = bus.device_as::<TestDevice>(DEV).unwrap().writes();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].addr, DEV + 4);
    assert_eq!(writes[0].value, 0xAABB_CCDD);
    assert_eq!(writes[0].width, 4);
}

#[test]
fn device_access_straddling_a_region_edge_errors() {
    let mut bus = Bus::with_ram(16);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    assert_eq!(bus.read32(DEV + 0xFE), Err(BusError));
    assert_eq!(bus.write32(DEV + 0xFE, 1), Err(BusError));
}

#[test]
fn fetch32_reads_ram_only() {
    let mut bus = Bus::with_ram(16);
    bus.write32(0, 0x1234_5678).unwrap();
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    assert_eq!(bus.fetch32(0), Ok(0x1234_5678));
    assert_eq!(bus.fetch32(DEV), Err(BusError));
    assert_eq!(bus.fetch32(2), Err(BusError));
}

#[test]
fn regions_are_listed_sorted_by_base() {
    let mut bus = Bus::with_ram(16);
    bus.map(DEV2, 0x100, TestDevice::new(DEV2, 0x100)).unwrap();
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    assert_eq!(bus.regions(), [(DEV, 0x100), (DEV2, 0x100)]);
}

#[test]
fn irq_levels_combine_mapped_devices() {
    let mut bus = Bus::with_ram(16);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    bus.map(DEV2, 0x100, TestDevice::new(DEV2, 0x100)).unwrap();
    assert_eq!(bus.irq_levels(), 0);
    bus.device_as_mut::<TestDevice>(DEV)
        .unwrap()
        .set_irq(0, true);
    bus.device_as_mut::<TestDevice>(DEV2)
        .unwrap()
        .set_irq(2, true);
    assert_eq!(bus.irq_levels(), 0b101);
}

#[test]
fn cloned_bus_deep_copies_devices_and_ram() {
    let mut bus = Bus::with_ram(16);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    bus.write32(0, 0x1111_1111).unwrap();
    let mut clone = bus.clone();
    clone.write32(DEV + 4, 0x2222_2222).unwrap();
    clone.write32(0, 0x3333_3333).unwrap();
    assert_eq!(bus.read32(DEV + 4), Ok(0));
    assert_eq!(bus.device_as::<TestDevice>(DEV).unwrap().writes().len(), 0);
    assert_eq!(clone.read32(DEV + 4), Ok(0x2222_2222));
    // RAM is copied too: the clone's write must not leak into the original.
    assert_eq!(bus.read32(0), Ok(0x1111_1111));
    assert_eq!(clone.read32(0), Ok(0x3333_3333));
}

#[test]
fn typed_device_access_requires_the_right_base() {
    let mut bus = Bus::with_ram(16);
    bus.map(DEV, 0x100, TestDevice::new(DEV, 0x100)).unwrap();
    assert!(bus.device_as::<TestDevice>(DEV).is_some());
    assert!(bus.device_as::<TestDevice>(DEV2).is_none());
    assert!(bus.device(DEV2).is_none());
}

#[test]
fn ram_memory_trait_reports_bounds() {
    let ram = Ram::new(8);
    assert_eq!(ram.size(), 8);
    assert!(ram.contains(7));
    assert!(!ram.contains(8));
    assert_eq!(ram.read8(8), None);
    assert_eq!(ram.read16(7), None);
    assert_eq!(ram.read32(6), None);
    let mut ram = ram;
    assert!(ram.write8(7, 1));
    assert!(!ram.write8(8, 1));
    assert!(!ram.write16(7, 1));
    assert!(!ram.write32(6, 1));
}

#[test]
fn ram_read_bytes_copies_a_range() {
    let mut ram = Ram::new(8);
    assert!(ram.write32(0, 0x0403_0201));
    let mut buffer = [0u8; 4];
    assert!(ram.read_bytes(0, &mut buffer));
    assert_eq!(buffer, [0x01, 0x02, 0x03, 0x04]);
    let mut overflow = [0u8; 5];
    assert!(!ram.read_bytes(6, &mut overflow));
}

#[test]
fn ram_load_copies_an_image_and_rejects_overflow() {
    let mut ram = Ram::new(8);
    assert!(ram.load(4, &[1, 2, 3]));
    assert_eq!(&ram.bytes()[4..7], [1, 2, 3]);
    assert!(!ram.load(6, &[1, 2, 3]));
    assert_eq!(ram.bytes().len(), 8);
}

#[test]
fn test_device_window_is_byte_addressable() {
    let mut dev = TestDevice::new(DEV, 0x10);
    dev.write8(DEV + 3, 0xAB);
    assert_eq!(dev.read8(DEV + 3), 0xAB);
    assert_eq!(dev.read8(DEV + 4), 0);
    assert_eq!(dev.read8(DEV - 1), 0);
    assert_eq!(dev.len(), 0x10);
    assert!(!dev.is_empty());
    assert_eq!(dev.base(), DEV);
}

#[test]
fn test_device_irq_lines_are_settable() {
    let mut dev = TestDevice::new(DEV, 0x10);
    dev.set_irq(0, true);
    dev.set_irq(1, true);
    assert_eq!(dev.irq(), 0b11);
    dev.set_irq(0, false);
    assert_eq!(dev.irq(), 0b10);
    assert_eq!(dev.irq_level(), 0b10);
    dev.set_irq(40, true); // out-of-range lines are ignored
    assert_eq!(dev.irq(), 0b10);
}

#[test]
fn device_default_halfword_and_word_reads_compose_from_bytes() {
    // Exercise the trait's provided read16/read32 defaults through a device that only stores bytes.
    let mut dev = TestDevice::new(DEV, 0x10);
    dev.write_window(0, &[0x78, 0x56, 0x34, 0x12]);
    assert_eq!(dev.read16(DEV), 0x5678);
    assert_eq!(dev.read32(DEV), 0x1234_5678);
    assert_eq!(dev.read8(DEV), 0x78);
    Device::write8(&mut dev, DEV + 1, 0xFF);
    assert_eq!(dev.read8(DEV + 1), 0xFF);
}

#[test]
fn split_mut_hands_out_ram_and_two_devices_in_requested_order() {
    // S5's GPU runs with RAM (sprite source), the framebuffer device (draw target) and its own
    // register device borrowed at once. The order is the caller's, not the address order.
    let mut bus = Bus::new();
    let fb = DEFAULT_RAM_SIZE;
    let gpu = 0x0060_0000;
    bus.map(fb, 0x1000, TestDevice::new(fb, 0x1000)).unwrap();
    bus.map(gpu, 0x5000, TestDevice::new(gpu, 0x5000)).unwrap();

    let (ram, first, second) = bus.split_mut(fb, gpu).expect("both regions are mapped");
    ram.write32(0, 0x1234_5678);
    assert_eq!(ram.read32(0), Some(0x1234_5678));
    first.write8(fb, 0xAA);
    second.write8(gpu, 0xBB);
    assert_eq!(first.read8(fb), 0xAA);
    assert_eq!(second.read8(gpu), 0xBB);
    assert_eq!(first.read8(gpu), 0, "the two borrows are distinct devices");
    assert_eq!(second.read8(fb), 0, "the two borrows are distinct devices");

    // Requested order is preserved when the second base is the lower address.
    let (_, first, second) = bus.split_mut(gpu, fb).expect("both regions are mapped");
    assert_eq!(first.read8(gpu), 0xBB, "the first borrow is the first requested");
    assert_eq!(second.read8(fb), 0xAA, "the second borrow is the second requested");

    assert!(bus.split_mut(fb, fb).is_none(), "one region is not two");
    assert!(bus.split_mut(fb, 0x7000_0000).is_none(), "unmapped base");
}
