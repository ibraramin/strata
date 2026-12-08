//! Machine boot and GPU drain for the wasm exhibit.
//!
//! This is a deliberate mirror of `Tools/vrun/src/loader.rs` (`validate` + `boot`),
//! `Tools/vrun/src/gpu_mem.rs` (`GpuMemory`) and the `drain_gpu` half of
//! `Tools/vrun/src/runner.rs`. `vrun` is a binary crate, so the code cannot be shared; keeping the
//! logic byte-for-byte identical (same constants, same device order, same reset values, same
//! submit rule) is the parity contract, and the S8 evidence runs the native and wasm machines on
//! the same image + keys and compares transcript bytes and step counts.

use vasm::Image;
use vcpu::{Bus, Machine, Memory, Ram};
use vdev::{
    DISK_BASE, DISK_SIZE, Disk, KEYBOARD_BASE, KEYBOARD_SIZE, Keyboard, TIMER_BASE, TIMER_SIZE,
    Timer, Uart, UART_BASE, UART_SIZE,
};
use vgpu::{FB_BASE, FB_SIZE, GPU_BASE, GPU_SIZE, Gpu, Vram};

/// RAM size from the frozen map (`0x0000_0000`–`0x003F_FFFF`).
pub const RAM_SIZE: u32 = 0x0040_0000;
/// Kernel payload cap (`docs/specs/ABI.md` §1 rule 3).
pub const KERNEL_MAX_PAYLOAD: u32 = 0x0008_0000;
/// App payload cap: 48 KiB minus the 24-byte header.
pub const APP_MAX_PAYLOAD: u32 = 48 * 1024 - 24;
/// Base of app slot 0.
pub const SLOT_BASE: u32 = 0x0010_0000;
/// Size of one app slot.
pub const SLOT_SIZE: u32 = 0x1_0000;
/// Number of app slots.
pub const SLOT_COUNT: u32 = 8;
/// Lowest generic base that does not overlap the kernel/slot regions.
pub const GENERIC_MIN_BASE: u32 = 0x0018_0000;

fn is_slot_base(addr: u32) -> bool {
    (SLOT_BASE..SLOT_BASE + SLOT_COUNT * SLOT_SIZE).contains(&addr)
        && (addr - SLOT_BASE).is_multiple_of(SLOT_SIZE)
}

/// Validates loader rules 1–3 for an image (`docs/specs/ABI.md` §1), as `vrun` does.
pub fn validate(image: &Image) -> Result<(), String> {
    let size = image.image_size();
    let load = image.load_addr;
    if load >= RAM_SIZE {
        return Err(format!(
            "load address {load:#010x} is outside RAM (0x00000000–0x003FFFFF)"
        ));
    }
    let end = image.end_addr();
    if end > u64::from(RAM_SIZE) {
        return Err(format!(
            "payload ends at {end:#010x}, past the end of RAM ({RAM_SIZE:#010x})"
        ));
    }
    if load == 0 {
        if size > KERNEL_MAX_PAYLOAD {
            return Err(format!(
                "kernel payload is {size} bytes; the kernel cap is {KERNEL_MAX_PAYLOAD} bytes (512 KiB)"
            ));
        }
    } else if is_slot_base(load) {
        if size > APP_MAX_PAYLOAD {
            return Err(format!(
                "app payload is {size} bytes; the app cap is {APP_MAX_PAYLOAD} bytes (48 KiB - 24)"
            ));
        }
    } else if load < GENERIC_MIN_BASE {
        return Err(format!(
            "generic image at {load:#010x} overlaps the kernel/slot region \
             (0x00000000–{:08x}); generic bases start at {GENERIC_MIN_BASE:#010x}",
            GENERIC_MIN_BASE - 1
        ));
    }
    Ok(())
}

/// Validates the image and boots a machine with the timer, UART, keyboard, disk, GPU and
/// framebuffer mapped (the exact reset state of `vrun`'s loader).
pub fn boot(image: &Image, tick_instrs: u64, keys: &[u8], disk: &[u8]) -> Result<Machine, String> {
    validate(image)?;
    let mut bus = Bus::new();
    bus.map(
        TIMER_BASE,
        TIMER_SIZE,
        Timer::at(TIMER_BASE, tick_instrs),
    )
    .map_err(|error| format!("cannot map the timer at {TIMER_BASE:#010x}: {error:?}"))?;
    bus.map(UART_BASE, UART_SIZE, Uart::new())
        .map_err(|error| format!("cannot map the UART at {UART_BASE:#010x}: {error:?}"))?;
    bus.map(
        KEYBOARD_BASE,
        KEYBOARD_SIZE,
        Keyboard::with_keys(KEYBOARD_BASE, keys),
    )
    .map_err(|error| format!("cannot map the keyboard at {KEYBOARD_BASE:#010x}: {error:?}"))?;
    bus.map(DISK_BASE, DISK_SIZE, Disk::with_image(DISK_BASE, disk))
        .map_err(|error| format!("cannot map the disk at {DISK_BASE:#010x}: {error:?}"))?;
    bus.map(FB_BASE, FB_SIZE, Vram::new())
        .map_err(|error| format!("cannot map the framebuffer at {FB_BASE:#010x}: {error:?}"))?;
    bus.map(GPU_BASE, GPU_SIZE, Gpu::new())
        .map_err(|error| format!("cannot map the GPU at {GPU_BASE:#010x}: {error:?}"))?;
    let mut machine = Machine::new(bus);
    let copied = machine
        .bus_mut()
        .ram_mut()
        .load(image.load_addr, &image.payload);
    if !copied {
        return Err(format!(
            "payload of {} bytes does not fit at {:#010x}",
            image.image_size(),
            image.load_addr
        ));
    }
    machine.set_pc(image.entry);
    machine.set_gpr(2, image.stack_top);
    machine.set_gpr(4, 0);
    Ok(machine)
}

/// RAM plus the framebuffer, the physical address space the GPU can touch (`vrun`'s `GpuMemory`).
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

/// Executes a pending GPU submit, if the CPU wrote `SUBMIT` on the step just taken.
///
/// A SUBMIT is synchronous (MEMORY-MAP §3); the drain borrows RAM plus both device regions through
/// `Bus::split_mut` and hands the GPU one composed memory view. A machine without those devices is
/// a no-op (it never is here — `boot` maps both).
pub fn drain_gpu(machine: &mut Machine) -> Result<(), String> {
    let pending = machine
        .bus()
        .device_as::<Gpu>(GPU_BASE)
        .is_some_and(Gpu::submit_pending);
    if !pending {
        return Ok(());
    }
    let (ram, framebuffer, gpu) = machine.bus_mut().split_mut(FB_BASE, GPU_BASE).ok_or_else(|| {
        String::from("a GPU submit was issued but the framebuffer/GPU devices are not mapped")
    })?;
    let Some(vram) = framebuffer.as_any_mut().downcast_mut::<Vram>() else {
        return Err(String::from(
            "the region at the framebuffer base does not hold a Vram device",
        ));
    };
    let Some(gpu) = gpu.as_any_mut().downcast_mut::<Gpu>() else {
        return Err(String::from(
            "the region at the GPU base does not hold a Gpu device",
        ));
    };
    gpu.process_pending(&mut GpuMemory::new(ram, vram));
    Ok(())
}
