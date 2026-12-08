//! Image validation and machine boot (`docs/specs/ABI.md` §1).
//!
//! The loader owns every host-side rule: header validation, RAM bounds, class caps by
//! `load_addr`, payload copy, and the reset state from `docs/specs/MEMORY-MAP.md` §2. Device
//! models are mapped here; the machine itself never touches the host.

use vasm::Image;
use vcpu::{Bus, Machine};
use vdev::{
    DISK_BASE, DISK_SIZE, Disk, KEYBOARD_BASE, KEYBOARD_SIZE, Keyboard, TIMER_BASE, TIMER_SIZE,
    Timer, UART_BASE, UART_SIZE, Uart,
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

/// Validates loader rules 1–3 for an image (`docs/specs/ABI.md` §1).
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
        // ABI §1 rule 3 calls any other RAM base "generic" but forbids overlapping the
        // kernel/slot regions. MEMORY-MAP §1 puts the kernel image/heap/stack/trap stack and all
        // app slots in 0x0000_0000–0x0017_FFFF, so 0x0018_0000 is the first safe generic base.
        return Err(format!(
            "generic image at {load:#010x} overlaps the kernel/slot region \
             (0x00000000–{:08x}); generic bases start at {GENERIC_MIN_BASE:#010x}",
            GENERIC_MIN_BASE - 1
        ));
    }
    Ok(())
}

/// Validates the image and boots a machine with the timer, UART, keyboard, disk, GPU and
/// framebuffer mapped.
///
/// Reset state: RAM zeroed with the payload copied in, `pc = entry`, `sp = stack_top`, `a0 = 0`,
/// all CSRs zero, UART `CTRL = 0b11`, keyboard queue empty or preloaded from `keys`, and the disk
/// controller backed by `disk` (`docs/specs/MEMORY-MAP.md` §2, ABI §5 `--keys`/`--disk`). The GPU
/// is present for every run (`docs/sessions/S5-gpu-spark.md` task 1); a program that never touches
/// `0x0060_0000` sees no difference, and `--frame-out` can always dump the framebuffer. The disk
/// is always mapped: an empty `disk` slice is a 0-sector device, which the kernel's `fs_init`
/// treats as the missing-disk panic path (OS §11).
pub fn boot(
    image: &Image,
    tick_instrs: u64,
    keys: &[u8],
    disk: &[u8],
) -> Result<Machine, String> {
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
