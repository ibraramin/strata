//! The memory view handed to `vgpu::Gpu::process_pending` (S5).
//!
//! The frozen map puts RAM at `0x0000_0000`–`0x003F_FFFF` and the framebuffer at
//! `0x0040_0000`–`0x0052_BFFF` (`docs/specs/MEMORY-MAP.md` §1); everything above the framebuffer
//! up to `0x0052_C000` is device memory with a hole after it. A GPU submit needs both at once: it
//! reads SPRITE rows from RAM and writes pixels into the framebuffer device. `Bus::split_mut`
//! borrows RAM and both device regions for the duration of one drain, and this type composes the
//! RAM and framebuffer halves into the single [`Memory`] the device consumes. Addresses in the
//! hole (`0x0052_C000`–`0x005F_FFFF`) are not contained, so an out-of-range read is reported as
//! such (SPRITE turns it into a no-op instead of faulting, MEMORY-MAP §3.1).

use vcpu::{Memory, Ram};
use vgpu::{FB_BASE, FB_SIZE, Vram};

/// RAM plus the framebuffer, over the frozen physical address space the GPU can touch.
pub struct GpuMemory<'a> {
    ram: &'a mut Ram,
    vram: &'a mut Vram,
}

impl<'a> GpuMemory<'a> {
    /// Builds the view over `ram` and `vram`.
    pub fn new(ram: &'a mut Ram, vram: &'a mut Vram) -> Self {
        Self { ram, vram }
    }

    fn framebuffer_offset(addr: u32) -> Option<usize> {
        let offset = addr.checked_sub(FB_BASE)?;
        (offset < FB_SIZE).then_some(offset as usize)
    }
}

impl Memory for GpuMemory<'_> {
    fn size(&self) -> u32 {
        FB_BASE + FB_SIZE
    }

    fn contains(&self, addr: u32) -> bool {
        addr < self.ram.size() || Self::framebuffer_offset(addr).is_some()
    }

    fn read8(&self, addr: u32) -> Option<u8> {
        if addr < self.ram.size() {
            self.ram.read8(addr)
        } else {
            Self::framebuffer_offset(addr).map(|offset| self.vram.pixels()[offset])
        }
    }

    fn read16(&self, addr: u32) -> Option<u16> {
        if addr < self.ram.size() {
            self.ram.read16(addr)
        } else {
            let offset = Self::framebuffer_offset(addr)?;
            let bytes = self.vram.pixels().get(offset..offset + 2)?;
            Some(u16::from_le_bytes([bytes[0], bytes[1]]))
        }
    }

    fn read32(&self, addr: u32) -> Option<u32> {
        if addr < self.ram.size() {
            self.ram.read32(addr)
        } else {
            let offset = Self::framebuffer_offset(addr)?;
            let bytes = self.vram.pixels().get(offset..offset + 4)?;
            Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        }
    }

    fn write8(&mut self, addr: u32, value: u8) -> bool {
        if addr < self.ram.size() {
            self.ram.write8(addr, value)
        } else if let Some(offset) = Self::framebuffer_offset(addr) {
            match self.vram.pixels_mut().get_mut(offset) {
                Some(slot) => {
                    *slot = value;
                    true
                }
                None => false,
            }
        } else {
            false
        }
    }

    fn write16(&mut self, addr: u32, value: u16) -> bool {
        if addr < self.ram.size() {
            self.ram.write16(addr, value)
        } else if let Some(offset) = Self::framebuffer_offset(addr) {
            match self.vram.pixels_mut().get_mut(offset..offset + 2) {
                Some(slice) => {
                    slice.copy_from_slice(&value.to_le_bytes());
                    true
                }
                None => false,
            }
        } else {
            false
        }
    }

    fn write32(&mut self, addr: u32, value: u32) -> bool {
        if addr < self.ram.size() {
            self.ram.write32(addr, value)
        } else if let Some(offset) = Self::framebuffer_offset(addr) {
            match self.vram.pixels_mut().get_mut(offset..offset + 4) {
                Some(slice) => {
                    slice.copy_from_slice(&value.to_le_bytes());
                    true
                }
                None => false,
            }
        } else {
            false
        }
    }
}
