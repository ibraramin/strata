//! Disk controller model (`docs/specs/MEMORY-MAP.md` §8).
//!
//! Register window at [`DISK_BASE`] (4 KiB), a PIO sector device backed by an in-memory image:
//!
//! | Off | Name | Access | Behaviour |
//! |---|---|---|---|
//! | 0x00 | LBA | RW | sector number for the next command |
//! | 0x04 | CMD | WO | 1 = read sector into DATA; 2 = write DATA into the sector |
//! | 0x08 | STATUS | RO | bit0 busy (always 0), bit1 error, bit2 ready (always 1) |
//! | 0x0C | SECTOR_COUNT | RO | total sectors |
//! | 0x100–0x2FF | DATA | RW | 512-byte transfer window |
//!
//! Commands complete synchronously (the device is not busy between accesses). An out-of-range
//! `LBA` sets the error bit and leaves the DATA window unchanged; a successful command clears it.
//! The device never raises an IRQ in v1. Bytes reach the image only through [`Disk::with_image`]
//! or a host-side load; the model is deterministic and host-I/O-free like the other devices.

use core::any::Any;
use vcpu::Device;

use alloc::vec::Vec;

/// Base address of the disk controller (`docs/specs/MEMORY-MAP.md` §8).
pub const DISK_BASE: u32 = 0x0070_3000;
/// Size of the disk window.
pub const DISK_SIZE: u32 = 0x1000;
/// Sector size of the disk image.
pub const DISK_SECTOR_SIZE: u32 = 512;
/// Byte offset of the DATA transfer window inside the controller window.
pub const DISK_DATA_OFFSET: u32 = 0x100;

const LBA: u32 = 0x00;
const CMD: u32 = 0x04;
const STATUS: u32 = 0x08;
const SECTOR_COUNT: u32 = 0x0C;
const DATA: u32 = 0x100;

const CMD_READ: u32 = 1;
const CMD_WRITE: u32 = 2;
const STATUS_ERROR: u32 = 0b10;
const STATUS_READY: u32 = 0b100;
const SECTOR: usize = DISK_SECTOR_SIZE as usize;

/// The emulated PIO disk: a sector image plus the 512-byte transfer window.
#[derive(Clone)]
pub struct Disk {
    base: u32,
    image: Vec<u8>,
    window: [u8; SECTOR],
    lba: u32,
    error: bool,
}

impl Default for Disk {
    fn default() -> Self {
        Self::new()
    }
}

impl Disk {
    /// Creates an empty disk at [`DISK_BASE`] (0 sectors).
    pub fn new() -> Self {
        Self::at(DISK_BASE)
    }

    /// Creates an empty disk mapped at `base`.
    pub fn at(base: u32) -> Self {
        Self {
            base,
            image: Vec::new(),
            window: [0; SECTOR],
            lba: 0,
            error: false,
        }
    }

    /// Creates a disk at `base` backed by `image`.
    ///
    /// The image is zero-padded up to a whole sector, so [`Disk::sector_count`] is
    /// `ceil(image.len() / 512)` (an empty image has 0 sectors). The host runner hands the bytes
    /// of `--disk FILE` here; the device itself never touches the filesystem.
    pub fn with_image(base: u32, image: &[u8]) -> Self {
        let mut sectors = image.to_vec();
        let remainder = sectors.len() % SECTOR;
        if remainder != 0 {
            sectors.resize(sectors.len() + (SECTOR - remainder), 0);
        }
        Self {
            base,
            image: sectors,
            window: [0; SECTOR],
            lba: 0,
            error: false,
        }
    }

    /// Creates a disk at [`DISK_BASE`] backed by `image`.
    pub fn from_image(image: &[u8]) -> Self {
        Self::with_image(DISK_BASE, image)
    }

    /// Mapped base address.
    pub fn base(&self) -> u32 {
        self.base
    }

    /// Total sectors in the image.
    pub fn sector_count(&self) -> u32 {
        u32::try_from(self.image.len() / SECTOR).unwrap_or(0)
    }

    /// Reads one sector directly from the image, for host-side tests and packers.
    pub fn sector(&self, lba: u32) -> Option<&[u8]> {
        let start = usize::try_from(lba).ok()?.checked_mul(SECTOR)?;
        self.image.get(start..start + SECTOR)
    }

    /// The current transfer window.
    pub fn window(&self) -> &[u8] {
        &self.window
    }

    /// `true` while the error bit is set (the last command failed).
    pub fn error(&self) -> bool {
        self.error
    }

    fn offset(&self, addr: u32) -> u32 {
        addr.wrapping_sub(self.base)
    }

    fn in_data_window(offset: u32) -> Option<usize> {
        offset
            .checked_sub(DATA)
            .and_then(|index| usize::try_from(index).ok())
            .filter(|index| *index < SECTOR)
    }

    fn command(&mut self, value: u32) {
        match value {
            CMD_READ => {
                let start = match usize::try_from(self.lba)
                    .ok()
                    .and_then(|lba| lba.checked_mul(SECTOR))
                {
                    Some(start) => start,
                    None => {
                        self.error = true;
                        return;
                    }
                };
                let Some(sector) = self.image.get(start..start + SECTOR) else {
                    self.error = true;
                    return;
                };
                self.window.copy_from_slice(sector);
                self.error = false;
            }
            CMD_WRITE => {
                let Some(start) = usize::try_from(self.lba)
                    .ok()
                    .and_then(|lba| lba.checked_mul(SECTOR))
                else {
                    self.error = true;
                    return;
                };
                let Some(target) = self.image.get_mut(start..start + SECTOR) else {
                    self.error = true;
                    return;
                };
                target.copy_from_slice(&self.window);
                self.error = false;
            }
            // Reserved command values: ignored (the error bit is unchanged).
            _ => {}
        }
    }

    fn read_register(&self, addr: u32) -> u32 {
        match self.offset(addr) & !3 {
            LBA => self.lba,
            STATUS => {
                let mut value = STATUS_READY;
                if self.error {
                    value |= STATUS_ERROR;
                }
                value
            }
            SECTOR_COUNT => self.sector_count(),
            _ => 0,
        }
    }

    fn write_register(&mut self, addr: u32, value: u32) {
        match self.offset(addr) & !3 {
            LBA => self.lba = value,
            CMD => self.command(value),
            _ => {}
        }
    }
}

impl core::fmt::Debug for Disk {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Disk")
            .field("sectors", &self.sector_count())
            .field("lba", &self.lba)
            .field("error", &self.error)
            .finish()
    }
}

impl Device for Disk {
    fn read8(&mut self, addr: u32) -> u8 {
        let offset = self.offset(addr);
        if let Some(index) = Self::in_data_window(offset) {
            return self.window[index];
        }
        let word = self.read_register(addr);
        ((word >> ((offset & 3) * 8)) & 0xFF) as u8
    }

    fn write8(&mut self, addr: u32, value: u8) {
        let offset = self.offset(addr);
        if let Some(index) = Self::in_data_window(offset) {
            self.window[index] = value;
            return;
        }
        let shift = (offset & 3) * 8;
        let old = self.read_register(addr);
        let merged = (old & !(0xFFu32 << shift)) | (u32::from(value) << shift);
        self.write_register(addr, merged);
    }

    fn read16(&mut self, addr: u32) -> u16 {
        let offset = self.offset(addr);
        if let Some(index) = Self::in_data_window(offset) {
            if let Some(bytes) = self.window.get(index..index + 2) {
                return u16::from_le_bytes([bytes[0], bytes[1]]);
            }
            return 0;
        }
        let word = self.read_register(addr);
        (word >> ((offset & 2) * 8)) as u16
    }

    fn write16(&mut self, addr: u32, value: u16) {
        let offset = self.offset(addr);
        if let Some(index) = Self::in_data_window(offset) {
            if let Some(bytes) = self.window.get_mut(index..index + 2) {
                bytes.copy_from_slice(&value.to_le_bytes());
            }
            return;
        }
        let shift = (offset & 2) * 8;
        let mask = 0xFFFFu32 << shift;
        let old = self.read_register(addr);
        let merged = (old & !mask) | ((u32::from(value) << shift) & mask);
        self.write_register(addr, merged);
    }

    fn read32(&mut self, addr: u32) -> u32 {
        let offset = self.offset(addr);
        if let Some(index) = Self::in_data_window(offset) {
            if let Some(bytes) = self.window.get(index..index + 4) {
                return u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            }
            return 0;
        }
        self.read_register(addr)
    }

    fn write32(&mut self, addr: u32, value: u32) {
        let offset = self.offset(addr);
        if let Some(index) = Self::in_data_window(offset) {
            if let Some(bytes) = self.window.get_mut(index..index + 4) {
                bytes.copy_from_slice(&value.to_le_bytes());
            }
            return;
        }
        self.write_register(addr, value);
    }

    fn clone_device(&self) -> alloc::boxed::Box<dyn Device> {
        alloc::boxed::Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three sectors: sector 0 counts bytes, sectors 1–2 carry a marker pattern.
    fn image() -> Vec<u8> {
        let mut bytes = Vec::new();
        for sector in 0..3u32 {
            for index in 0..SECTOR {
                bytes.push((sector as usize * 7 + index) as u8);
            }
        }
        bytes
    }

    fn disk() -> Disk {
        Disk::from_image(&image())
    }

    fn read_sector(disk: &mut Disk, lba: u32) {
        disk.write32(DISK_BASE + LBA, lba);
        disk.write32(DISK_BASE + CMD, CMD_READ);
    }

    #[test]
    fn reports_the_ready_bit_and_the_sector_count() {
        let mut disk = disk();
        assert_eq!(disk.sector_count(), 3);
        let status = disk.read32(DISK_BASE + STATUS);
        assert_eq!(status & STATUS_READY, STATUS_READY);
        assert_eq!(status & STATUS_ERROR, 0, "a fresh disk is error-free");
        assert_eq!(disk.read32(DISK_BASE + SECTOR_COUNT), 3);
        assert_eq!(disk.read32(DISK_BASE + LBA), 0);
    }

    impl Disk {
        fn image_copy(&self) -> Vec<u8> {
            self.image.clone()
        }
    }

    #[test]
    fn reads_a_sector_into_the_data_window() {
        let mut disk = disk();
        read_sector(&mut disk, 1);
        assert!(!disk.error());
        let expected = disk.sector(1).expect("sector 1 exists").to_vec();
        assert_eq!(disk.window(), expected.as_slice());
        // Word and byte access both see the same window bytes (little-endian).
        assert_eq!(
            disk.read32(DISK_BASE + DATA),
            u32::from_le_bytes([expected[0], expected[1], expected[2], expected[3]])
        );
        assert_eq!(disk.read8(DISK_BASE + DATA + 5), expected[5]);
        assert_eq!(
            disk.read16(DISK_BASE + DATA + 6),
            u16::from_le_bytes([expected[6], expected[7]])
        );
        assert_eq!(disk.read32(DISK_BASE + DATA + 508), {
            let b = &expected[508..512];
            u32::from_le_bytes([b[0], b[1], b[2], b[3]])
        });
    }

    #[test]
    fn an_out_of_range_lba_sets_error_and_leaves_the_window_unchanged() {
        let mut disk = disk();
        read_sector(&mut disk, 2);
        let before = disk.window().to_vec();
        read_sector(&mut disk, 3);
        assert!(disk.error());
        assert_eq!(
            disk.read32(DISK_BASE + STATUS) & STATUS_READY,
            STATUS_READY,
            "ready stays set on an error"
        );
        assert_eq!(disk.window(), before.as_slice(), "DATA is unchanged on error");
        // A successful command clears the error bit again.
        read_sector(&mut disk, 0);
        assert!(!disk.error());
    }

    #[test]
    fn writes_the_window_into_the_addressed_sector() {
        let mut disk = disk();
        read_sector(&mut disk, 1);
        disk.write32(DISK_BASE + DATA, 0xDEAD_BEEF);
        disk.write8(DISK_BASE + DATA + 4, 0x5A);
        disk.write32(DISK_BASE + LBA, 1);
        disk.write32(DISK_BASE + CMD, CMD_WRITE);
        assert!(!disk.error());
        let sector = disk.sector(1).expect("sector 1 exists");
        assert_eq!(
            u32::from_le_bytes([sector[0], sector[1], sector[2], sector[3]]),
            0xDEAD_BEEF
        );
        assert_eq!(sector[4], 0x5A);
        // Reading it back through the device sees the update.
        read_sector(&mut disk, 1);
        assert_eq!(disk.read32(DISK_BASE + DATA), 0xDEAD_BEEF);
    }

    #[test]
    fn an_out_of_range_write_sets_error_and_does_not_touch_the_image() {
        let mut disk = disk();
        let before = disk.image_copy();
        disk.write32(DISK_BASE + LBA, 9);
        disk.write32(DISK_BASE + CMD, CMD_WRITE);
        assert!(disk.error());
        assert_eq!(disk.image_copy(), before);
    }

    #[test]
    fn reserved_commands_are_ignored() {
        let mut disk = disk();
        read_sector(&mut disk, 1);
        let before = disk.window().to_vec();
        disk.write32(DISK_BASE + CMD, 0);
        disk.write32(DISK_BASE + CMD, 77);
        assert!(!disk.error());
        assert_eq!(disk.window(), before.as_slice());
    }

    #[test]
    fn the_data_window_write_does_not_wrap_past_its_end() {
        let mut disk = disk();
        read_sector(&mut disk, 0);
        let window = disk.window().to_vec();
        // A word at the last window byte would need bytes 512..515: it is dropped whole.
        disk.write32(DISK_BASE + DATA + 511, 0xAABB_CCDD);
        assert_eq!(disk.window()[511], window[511], "the last byte is untouched");
        assert_eq!(
            disk.read32(DISK_BASE + DATA + 511),
            0,
            "a partial word is not stored"
        );
    }

    #[test]
    fn an_empty_image_has_no_sectors_and_errors_on_any_read() {
        let mut disk = Disk::new();
        assert_eq!(disk.sector_count(), 0);
        read_sector(&mut disk, 0);
        assert!(disk.error());
        assert_eq!(disk.window(), [0u8; SECTOR].as_slice());
    }

    #[test]
    fn a_partial_image_is_zero_padded_to_whole_sectors() {
        let mut disk = Disk::from_image(&[1, 2, 3]);
        assert_eq!(disk.sector_count(), 1);
        read_sector(&mut disk, 0);
        assert_eq!(&disk.window()[0..3], &[1, 2, 3]);
        assert!(disk.window()[3..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn the_controller_raises_no_irq() {
        let mut disk = disk();
        read_sector(&mut disk, 1);
        assert_eq!(disk.irq_level(), 0);
    }

    #[test]
    fn clones_do_not_share_the_image() {
        let original = disk();
        let mut snapshot = original.clone_device();
        let clone = snapshot
            .as_any_mut()
            .downcast_mut::<Disk>()
            .expect("clone is a Disk");
        clone.write32(DISK_BASE + LBA, 1);
        clone.write32(DISK_BASE + CMD, CMD_WRITE);
        assert_ne!(
            original.sector(1).expect("sector 1 exists"),
            clone.sector(1).expect("sector 1 exists")
        );
    }

    #[test]
    fn a_custom_base_is_used_for_all_registers() {
        let custom_base: u32 = 0x0070_4000;
        let mut disk = Disk::with_image(custom_base, &image());
        assert_eq!(disk.base(), custom_base);

        // Drive LBA/CMD/DATA via the custom base (32-bit accesses only).
        disk.write32(custom_base + LBA, 1);
        disk.write32(custom_base + CMD, CMD_READ);
        assert!(!disk.error());
        let expected = disk.sector(1).expect("sector 1 exists").to_vec();
        assert_eq!(disk.window(), expected.as_slice());
        assert_eq!(
            disk.read32(custom_base + DATA),
            u32::from_le_bytes([expected[0], expected[1], expected[2], expected[3]])
        );
        assert_eq!(disk.read32(custom_base + LBA), 1);
        assert_eq!(disk.read32(custom_base + SECTOR_COUNT), 3);

        disk.write32(custom_base + DATA, 0xDEAD_BEEF);
        disk.write32(custom_base + CMD, CMD_WRITE);
        assert!(!disk.error());
        let sector1 = disk.sector(1).expect("sector 1 exists");
        assert_eq!(
            u32::from_le_bytes([sector1[0], sector1[1], sector1[2], sector1[3]]),
            0xDEAD_BEEF
        );
        disk.write32(custom_base + CMD, CMD_READ);
        let window_after = disk.window().to_vec();

        // The same offsets at DISK_BASE do not alias the custom-base device:
        // reads there see none of the state set via custom_base ...
        assert_eq!(disk.read32(DISK_BASE + LBA), 0);
        assert_eq!(disk.read32(DISK_BASE + SECTOR_COUNT), 0);
        assert_eq!(disk.read32(DISK_BASE + DATA), 0);
        // ... and writes there change nothing set via custom_base.
        disk.write32(DISK_BASE + LBA, 2);
        disk.write32(DISK_BASE + CMD, CMD_READ);
        assert_eq!(
            disk.read32(custom_base + LBA),
            1,
            "a write via DISK_BASE must not change the LBA set via custom_base"
        );
        assert_eq!(disk.window(), window_after.as_slice());
        assert!(!disk.error());
        let sector1 = disk.sector(1).expect("sector 1 exists");
        assert_eq!(
            u32::from_le_bytes([sector1[0], sector1[1], sector1[2], sector1[3]]),
            0xDEAD_BEEF
        );
    }

    #[test]
    fn write8_and_write16_at_a_custom_base_hit_only_the_custom_registers() {
        let custom_base: u32 = 0x0070_4000;
        let mut disk = Disk::with_image(custom_base, &image());

        // write8 to the LBA low byte merges into the custom-base register word ...
        disk.write8(custom_base + LBA, 2);
        assert_eq!(disk.read32(custom_base + LBA), 2);
        // ... without aliasing the same offset at DISK_BASE.
        assert_eq!(disk.read32(DISK_BASE + LBA), 0);
        // write16 to the LBA high half-word merges with the low half preserved.
        disk.write16(custom_base + LBA + 2, 3);
        assert_eq!(disk.read32(custom_base + LBA), 2 | (3 << 16));
        assert_eq!(disk.read32(DISK_BASE + LBA), 0);
        // STATUS is read-only: byte/half-word writes there via the custom base are
        // ignored (write_register's default arm), leaving ready set and no error.
        disk.write8(custom_base + STATUS, 0xFF);
        disk.write16(custom_base + STATUS, 0xFFFF);
        assert_eq!(disk.read32(custom_base + STATUS) & STATUS_READY, STATUS_READY);
        assert!(!disk.error());

        // Drive a read entirely with sub-word register writes at the custom base:
        // LBA=1 via write16 (clearing the high half-word set above first),
        // CMD=CMD_READ via write8.
        disk.write16(custom_base + LBA + 2, 0);
        disk.write16(custom_base + LBA, 1);
        disk.write8(custom_base + CMD, CMD_READ as u8);
        assert!(!disk.error());
        let expected = disk.sector(1).expect("sector 1 exists").to_vec();
        assert_eq!(disk.window(), expected.as_slice());

        // Sub-word DATA writes at the custom base, then write the sector back out
        // with CMD_WRITE via write8 at the custom base.
        disk.write8(custom_base + DATA + 4, 0x5A);
        disk.write16(custom_base + DATA + 6, 0x1234);
        disk.write8(custom_base + CMD, CMD_WRITE as u8);
        assert!(!disk.error());
        let sector1 = disk.sector(1).expect("sector 1 exists");
        assert_eq!(sector1[4], 0x5A);
        assert_eq!(u16::from_le_bytes([sector1[6], sector1[7]]), 0x1234);
        // The DISK_BASE alias still sees none of this state.
        assert_eq!(disk.read32(DISK_BASE + LBA), 0);
    }
}
