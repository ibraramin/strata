//! Memory bus, device trait, RAM and the recording test device.
//!
//! The bus decodes the frozen address map (`docs/specs/MEMORY-MAP.md` §1): RAM occupies
//! `0x0000_0000`–`0x003F_FFFF`; every other region is a [`Device`] registered with
//! [`Bus::map`]. Any access that is not fully covered by RAM or one device fails with
//! [`BusError`], which the machine turns into the ISA access faults (causes 5/7) or the
//! instruction fetch fault (cause 1).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;
use core::fmt;

/// Size of the RAM region in the frozen memory map: 4 MiB (`0x0000_0000`–`0x003F_FFFF`).
pub const DEFAULT_RAM_SIZE: u32 = 0x0040_0000;

/// Error returned by [`Bus`] when an access cannot be completed.
///
/// The machine maps this to a load/store access fault (causes 5/7) or, for instruction fetch,
/// to the fetch fault (cause 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BusError;

/// A device mapped into the address space.
///
/// Every method receives the **absolute** bus address, so a device computes its register offset
/// as `addr - BASE` with its own base constant. The bus guarantees that the whole access lies
/// inside the device's mapped range before calling it.
pub trait Device {
    /// Reads one byte at `addr`.
    fn read8(&mut self, addr: u32) -> u8;

    /// Writes one byte `value` at `addr`.
    fn write8(&mut self, addr: u32, value: u8);

    /// Reads a little-endian halfword; defaults to two byte reads.
    fn read16(&mut self, addr: u32) -> u16 {
        u16::from(self.read8(addr)) | (u16::from(self.read8(addr.wrapping_add(1))) << 8)
    }

    /// Reads a little-endian word; defaults to two halfword reads.
    fn read32(&mut self, addr: u32) -> u32 {
        u32::from(self.read16(addr)) | (u32::from(self.read16(addr.wrapping_add(2))) << 16)
    }

    /// Writes a little-endian halfword; defaults to two byte writes.
    fn write16(&mut self, addr: u32, value: u16) {
        self.write8(addr, value as u8);
        self.write8(addr.wrapping_add(1), (value >> 8) as u8);
    }

    /// Writes a little-endian word; defaults to two halfword writes.
    fn write32(&mut self, addr: u32, value: u32) {
        self.write16(addr, value as u16);
        self.write16(addr.wrapping_add(2), (value >> 16) as u16);
    }

    /// Interrupt lines currently asserted by the device: bit *n* is line *n*.
    fn irq_level(&self) -> u32 {
        0
    }

    /// Deep-copies the device. Used by [`Bus`] snapshots so a cloned machine is independent.
    fn clone_device(&self) -> Box<dyn Device>;

    /// Returns `self` as [`Any`] for typed access through [`Bus::device_as`].
    fn as_any(&self) -> &dyn Any;

    /// Mutable form of [`Device::as_any`].
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Byte-addressed memory a device may read or write without owning it.
///
/// The frozen map places RAM at address 0, so addresses are absolute RAM addresses. Devices
/// that need RAM (for example `vgpu` SPRITE, S5) receive a `&mut dyn Memory` from the runner
/// after each CPU step; see `docs/sessions/S5-gpu-spark.md` task 2.
pub trait Memory {
    /// Total size of this memory in bytes.
    fn size(&self) -> u32;

    /// Returns `true` when `addr` is a valid address in this memory.
    fn contains(&self, addr: u32) -> bool {
        addr < self.size()
    }

    /// Reads one byte, or `None` when `addr` is out of range.
    fn read8(&self, addr: u32) -> Option<u8>;

    /// Reads a little-endian halfword, or `None` when any byte is out of range.
    fn read16(&self, addr: u32) -> Option<u16>;

    /// Reads a little-endian word, or `None` when any byte is out of range.
    fn read32(&self, addr: u32) -> Option<u32>;

    /// Writes one byte; returns `false` when `addr` is out of range.
    fn write8(&mut self, addr: u32, value: u8) -> bool;

    /// Writes a little-endian halfword; returns `false` when any byte is out of range.
    fn write16(&mut self, addr: u32, value: u16) -> bool;

    /// Writes a little-endian word; returns `false` when any byte is out of range.
    fn write32(&mut self, addr: u32, value: u32) -> bool;

    /// Copies `out.len()` bytes starting at `addr`; returns `false` on the first out-of-range byte.
    fn read_bytes(&self, addr: u32, out: &mut [u8]) -> bool {
        for (index, slot) in out.iter_mut().enumerate() {
            let Some(offset) = u32::try_from(index).ok() else {
                return false;
            };
            let Some(byte) = addr.checked_add(offset).and_then(|a| self.read8(a)) else {
                return false;
            };
            *slot = byte;
        }
        true
    }
}

/// Zeroed RAM at address 0 (the frozen `0x0000_0000`–`0x003F_FFFF` region).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ram {
    data: Vec<u8>,
}

impl Ram {
    /// Creates `size` zeroed bytes of RAM.
    pub fn new(size: u32) -> Self {
        Self {
            data: alloc::vec![0; size as usize],
        }
    }

    /// Size of this RAM in bytes.
    pub fn size(&self) -> u32 {
        self.data.len() as u32
    }

    /// Raw bytes, for inspection and framebuffer/golden tooling.
    pub fn bytes(&self) -> &[u8] {
        &self.data
    }

    /// Mutable raw bytes, for tooling and test setup.
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// Copies `bytes` to `addr`; returns `false` (and copies nothing) when the range does not fit.
    ///
    /// A plain byte-copy helper for tests and host tooling; the S2 image loader lives in `vrun`.
    pub fn load(&mut self, addr: u32, bytes: &[u8]) -> bool {
        let start = addr as usize;
        let Some(end) = start.checked_add(bytes.len()) else {
            return false;
        };
        let Some(slice) = self.data.get_mut(start..end) else {
            return false;
        };
        slice.copy_from_slice(bytes);
        true
    }
}

impl Memory for Ram {
    fn size(&self) -> u32 {
        self.data.len() as u32
    }

    fn read8(&self, addr: u32) -> Option<u8> {
        self.data.get(addr as usize).copied()
    }

    fn read16(&self, addr: u32) -> Option<u16> {
        let start = addr as usize;
        let end = start.checked_add(2)?;
        let bytes = self.data.get(start..end)?;
        Some(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn read32(&self, addr: u32) -> Option<u32> {
        let start = addr as usize;
        let end = start.checked_add(4)?;
        let bytes = self.data.get(start..end)?;
        Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn write8(&mut self, addr: u32, value: u8) -> bool {
        match self.data.get_mut(addr as usize) {
            Some(slot) => {
                *slot = value;
                true
            }
            None => false,
        }
    }

    fn write16(&mut self, addr: u32, value: u16) -> bool {
        let start = addr as usize;
        let Some(end) = start.checked_add(2) else {
            return false;
        };
        match self.data.get_mut(start..end) {
            Some(slice) => {
                slice.copy_from_slice(&value.to_le_bytes());
                true
            }
            None => false,
        }
    }

    fn write32(&mut self, addr: u32, value: u32) -> bool {
        let start = addr as usize;
        let Some(end) = start.checked_add(4) else {
            return false;
        };
        match self.data.get_mut(start..end) {
            Some(slice) => {
                slice.copy_from_slice(&value.to_le_bytes());
                true
            }
            None => false,
        }
    }
}

/// One recorded CPU write to a [`TestDevice`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteRecord {
    /// Absolute bus address that was written.
    pub addr: u32,
    /// Zero-extended value that was written (low `width` bytes are meaningful).
    pub value: u32,
    /// Width of the write in bytes: 1, 2 or 4.
    pub width: u8,
}

/// A recording device for tests and diagnostics.
///
/// It stores a byte window, records every write (address, width, value) and can assert any of
/// the 32 interrupt lines. It never raises an interrupt by itself and never faults.
#[derive(Clone, Debug)]
pub struct TestDevice {
    base: u32,
    data: Vec<u8>,
    writes: Vec<WriteRecord>,
    irq: u32,
}

impl TestDevice {
    /// Creates a zeroed device window of `len` bytes mapped at `base`.
    ///
    /// `base` must match the base passed to [`Bus::map`], otherwise the window offsets do not line
    /// up with the addresses the bus routes.
    pub fn new(base: u32, len: u32) -> Self {
        Self {
            base,
            data: alloc::vec![0; len as usize],
            writes: Vec::new(),
            irq: 0,
        }
    }

    /// Mapped base address passed to [`TestDevice::new`].
    pub fn base(&self) -> u32 {
        self.base
    }

    /// Window length in bytes.
    pub fn len(&self) -> u32 {
        self.data.len() as u32
    }

    /// Always `false`: the window length is fixed at construction.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// All writes recorded so far, in order.
    pub fn writes(&self) -> &[WriteRecord] {
        &self.writes
    }

    /// Removes and returns all recorded writes.
    pub fn take_writes(&mut self) -> Vec<WriteRecord> {
        core::mem::take(&mut self.writes)
    }

    /// Clears the recorded write list.
    pub fn clear_writes(&mut self) {
        self.writes.clear();
    }

    /// Current contents of the device window.
    pub fn read_window(&self) -> &[u8] {
        &self.data
    }

    /// Copies `bytes` into the window at `offset` without recording a write.
    pub fn write_window(&mut self, offset: u32, bytes: &[u8]) -> bool {
        let start = offset as usize;
        let Some(end) = start.checked_add(bytes.len()) else {
            return false;
        };
        let Some(slice) = self.data.get_mut(start..end) else {
            return false;
        };
        slice.copy_from_slice(bytes);
        true
    }

    /// Raises (`level = true`) or lowers (`level = false`) interrupt line `line` (0–31).
    pub fn set_irq(&mut self, line: u8, level: bool) {
        if line < 32 {
            let bit = 1u32 << line;
            if level {
                self.irq |= bit;
            } else {
                self.irq &= !bit;
            }
        }
    }

    /// Currently asserted interrupt lines.
    pub fn irq(&self) -> u32 {
        self.irq
    }

    fn offset(&self, addr: u32) -> Option<usize> {
        let offset = addr.wrapping_sub(self.base);
        if offset < self.len() {
            Some(offset as usize)
        } else {
            None
        }
    }
}

impl Device for TestDevice {
    fn read8(&mut self, addr: u32) -> u8 {
        match self.offset(addr) {
            Some(offset) => self.data[offset],
            None => 0,
        }
    }

    fn write8(&mut self, addr: u32, value: u8) {
        if let Some(offset) = self.offset(addr) {
            self.data[offset] = value;
            self.writes.push(WriteRecord {
                addr,
                value: u32::from(value),
                width: 1,
            });
        }
    }

    fn read16(&mut self, addr: u32) -> u16 {
        let low = u16::from(self.read8(addr));
        let high = u16::from(self.read8(addr.wrapping_add(1)));
        low | (high << 8)
    }

    fn read32(&mut self, addr: u32) -> u32 {
        let low = u32::from(self.read16(addr));
        let high = u32::from(self.read16(addr.wrapping_add(2)));
        low | (high << 16)
    }

    fn write16(&mut self, addr: u32, value: u16) {
        let Some(offset) = self.offset(addr) else {
            return;
        };
        let Some(end) = offset.checked_add(2) else {
            return;
        };
        if end > self.data.len() {
            return;
        }
        self.data[offset..end].copy_from_slice(&value.to_le_bytes());
        self.writes.push(WriteRecord {
            addr,
            value: u32::from(value),
            width: 2,
        });
    }

    fn write32(&mut self, addr: u32, value: u32) {
        let Some(offset) = self.offset(addr) else {
            return;
        };
        let Some(end) = offset.checked_add(4) else {
            return;
        };
        if end > self.data.len() {
            return;
        }
        self.data[offset..end].copy_from_slice(&value.to_le_bytes());
        self.writes.push(WriteRecord {
            addr,
            value,
            width: 4,
        });
    }

    fn irq_level(&self) -> u32 {
        self.irq
    }

    fn clone_device(&self) -> Box<dyn Device> {
        Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Failure reasons for [`Bus::map`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapError {
    /// The region length is zero.
    ZeroLength,
    /// `base + len` overflows the 32-bit address space.
    Overflow,
    /// The region overlaps RAM or an already mapped device.
    Overlap,
}

/// Which container owns an access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Ram,
    Region(usize),
}

/// One mapped device region.
struct Region {
    base: u32,
    len: u32,
    dev: Box<dyn Device>,
}

impl Clone for Region {
    fn clone(&self) -> Self {
        Self {
            base: self.base,
            len: self.len,
            dev: self.dev.clone_device(),
        }
    }
}

/// The machine bus: RAM at address 0 plus zero or more [`Device`] regions.
#[derive(Clone)]
pub struct Bus {
    ram: Ram,
    regions: Vec<Region>,
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Bus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bus")
            .field("ram_size", &self.ram.size())
            .field("regions", &self.regions())
            .finish()
    }
}

impl Bus {
    /// Creates a bus with [`DEFAULT_RAM_SIZE`] bytes of RAM and no devices.
    pub fn new() -> Self {
        Self::with_ram(DEFAULT_RAM_SIZE)
    }

    /// Creates a bus with `size` bytes of RAM at address 0 and no devices.
    pub fn with_ram(size: u32) -> Self {
        Self {
            ram: Ram::new(size),
            regions: Vec::new(),
        }
    }

    /// The RAM behind this bus.
    pub fn ram(&self) -> &Ram {
        &self.ram
    }

    /// Mutable access to RAM (tests, tooling and device memory injection).
    pub fn ram_mut(&mut self) -> &mut Ram {
        &mut self.ram
    }

    /// Size of the RAM region in bytes.
    pub fn ram_size(&self) -> u32 {
        self.ram.size()
    }

    /// Registers `dev` for the range `[base, base + len)`.
    ///
    /// Fails when the range is empty, overflows 32 bits, or overlaps RAM or another device.
    pub fn map(&mut self, base: u32, len: u32, dev: impl Device + 'static) -> Result<(), MapError> {
        if len == 0 {
            return Err(MapError::ZeroLength);
        }
        let Some(end) = base.checked_add(len) else {
            return Err(MapError::Overflow);
        };
        if base < self.ram.size() {
            return Err(MapError::Overlap);
        }
        for region in &self.regions {
            if base < region.base + region.len && region.base < end {
                return Err(MapError::Overlap);
            }
        }
        self.regions.push(Region {
            base,
            len,
            dev: Box::new(dev),
        });
        self.regions.sort_by_key(|region| region.base);
        Ok(())
    }

    /// Mapped ranges as `(base, len)`, sorted by base.
    pub fn regions(&self) -> Vec<(u32, u32)> {
        self.regions
            .iter()
            .map(|region| (region.base, region.len))
            .collect()
    }

    /// The device mapped exactly at `base`, if any.
    pub fn device(&self, base: u32) -> Option<&(dyn Device + '_)> {
        for region in &self.regions {
            if region.base == base {
                return Some(&*region.dev);
            }
        }
        None
    }

    /// Mutable form of [`Bus::device`].
    pub fn device_mut(&mut self, base: u32) -> Option<&mut (dyn Device + '_)> {
        for region in &mut self.regions {
            if region.base == base {
                return Some(&mut *region.dev);
            }
        }
        None
    }

    /// Typed access to the device mapped at `base`.
    pub fn device_as<T: Device + 'static>(&self, base: u32) -> Option<&T> {
        self.device(base)?.as_any().downcast_ref::<T>()
    }

    /// Mutable typed access to the device mapped at `base`.
    pub fn device_as_mut<T: Device + 'static>(&mut self, base: u32) -> Option<&mut T> {
        self.device_mut(base)?.as_any_mut().downcast_mut::<T>()
    }

    /// Splits the bus into RAM plus two device borrows, for devices that need both at once.
    ///
    /// `base_a` and `base_b` must name two distinct mapped regions; the devices are returned in
    /// the requested order regardless of address order. This is the runner hook anticipated by
    /// [`Memory`]: the S5 GPU reads sprite rows from RAM and writes pixels into the framebuffer
    /// device, so `vrun` needs RAM and both device regions alive for one `process_pending` call
    /// (`docs/specs/MEMORY-MAP.md` §3–4). It is an additive accessor: no bus behaviour changes.
    pub fn split_mut(
        &mut self,
        base_a: u32,
        base_b: u32,
    ) -> Option<(&mut Ram, &mut (dyn Device + '_), &mut (dyn Device + '_))> {
        let index_a = self.regions.iter().position(|region| region.base == base_a)?;
        let index_b = self.regions.iter().position(|region| region.base == base_b)?;
        if index_a == index_b {
            return None;
        }
        let (low_index, high_index) = if index_a < index_b {
            (index_a, index_b)
        } else {
            (index_b, index_a)
        };
        let (left, right) = self.regions.split_at_mut(high_index);
        let low = &mut *left[low_index].dev;
        let high = &mut *right[0].dev;
        Some(if index_a < index_b {
            (&mut self.ram, low, high)
        } else {
            (&mut self.ram, high, low)
        })
    }

    /// OR of every mapped device's asserted interrupt lines.
    pub fn irq_levels(&self) -> u32 {
        self.regions
            .iter()
            .fold(0, |levels, region| levels | region.dev.irq_level())
    }

    fn locate(&self, addr: u32, len: u32) -> Option<Target> {
        let end = addr.checked_add(len)?;
        if addr < self.ram.size() {
            return if end <= self.ram.size() {
                Some(Target::Ram)
            } else {
                None
            };
        }
        for (index, region) in self.regions.iter().enumerate() {
            if addr >= region.base && end <= region.base + region.len {
                return Some(Target::Region(index));
            }
        }
        None
    }

    /// Reads one byte from RAM or a device.
    pub fn read8(&mut self, addr: u32) -> Result<u8, BusError> {
        match self.locate(addr, 1) {
            Some(Target::Ram) => self.ram.read8(addr).ok_or(BusError),
            Some(Target::Region(index)) => Ok(self.regions[index].dev.read8(addr)),
            None => Err(BusError),
        }
    }

    /// Reads a little-endian halfword from RAM or a device.
    pub fn read16(&mut self, addr: u32) -> Result<u16, BusError> {
        match self.locate(addr, 2) {
            Some(Target::Ram) => self.ram.read16(addr).ok_or(BusError),
            Some(Target::Region(index)) => Ok(self.regions[index].dev.read16(addr)),
            None => Err(BusError),
        }
    }

    /// Reads a little-endian word from RAM or a device.
    pub fn read32(&mut self, addr: u32) -> Result<u32, BusError> {
        match self.locate(addr, 4) {
            Some(Target::Ram) => self.ram.read32(addr).ok_or(BusError),
            Some(Target::Region(index)) => Ok(self.regions[index].dev.read32(addr)),
            None => Err(BusError),
        }
    }

    /// Writes one byte to RAM or a device.
    pub fn write8(&mut self, addr: u32, value: u8) -> Result<(), BusError> {
        match self.locate(addr, 1) {
            Some(Target::Ram) => self.ram.write8(addr, value).then_some(()).ok_or(BusError),
            Some(Target::Region(index)) => {
                self.regions[index].dev.write8(addr, value);
                Ok(())
            }
            None => Err(BusError),
        }
    }

    /// Writes a little-endian halfword to RAM or a device.
    pub fn write16(&mut self, addr: u32, value: u16) -> Result<(), BusError> {
        match self.locate(addr, 2) {
            Some(Target::Ram) => self.ram.write16(addr, value).then_some(()).ok_or(BusError),
            Some(Target::Region(index)) => {
                self.regions[index].dev.write16(addr, value);
                Ok(())
            }
            None => Err(BusError),
        }
    }

    /// Writes a little-endian word to RAM or a device.
    pub fn write32(&mut self, addr: u32, value: u32) -> Result<(), BusError> {
        match self.locate(addr, 4) {
            Some(Target::Ram) => self.ram.write32(addr, value).then_some(()).ok_or(BusError),
            Some(Target::Region(index)) => {
                self.regions[index].dev.write32(addr, value);
                Ok(())
            }
            None => Err(BusError),
        }
    }

    /// Fetches one instruction word. Instructions execute only from RAM (ISA §5); the address
    /// must be 4-byte aligned.
    pub fn fetch32(&mut self, addr: u32) -> Result<u32, BusError> {
        if addr & 3 != 0 {
            return Err(BusError);
        }
        self.ram.read32(addr).ok_or(BusError)
    }
}
