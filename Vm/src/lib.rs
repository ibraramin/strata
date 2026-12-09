//! `vmachine` — the shared host-I/O-free runner core for the VL Stack machine.
//!
//! Both wrappers drive the **same** machine construction and stepping logic from here:
//! `vrun` (`Tools/vrun`, native CLI) and `vshow` (`Showcase/vshow`, raw C-ABI wasm module).
//! This crate owns image validation + boot/device mapping ([`validate`]/[`boot`]), the GPU
//! memory view + drain ([`GpuMemory`]/[`drain_gpu`]), and one machine step ([`step_once`]) with
//! the load-bearing ordering both wrappers previously duplicated by hand: timer sync from
//! `instr_count` → halted/unhandled-trap/WFI state handling (including the timer
//! fast-forward) → the caller's budget decision → observational `fetch32` (only when the
//! caller asks for a trace word) → `Machine::step` → immediate GPU drain on `SUBMIT`.
//!
//! Wrapper policies deliberately stay in the wrappers, not here:
//! - `vrun` keeps CLI parsing, `--keys` preload parsing, `--trace`-gated fetch (it passes
//!   `want_fetch`), trace formatting/file output, diagnostic formatting, exit codes, PNG
//!   frame-out and transcript file output. A GPU-drain error aborts its run.
//! - `vshow` keeps the C ABI exports, the `thread_local!` session, its cumulative
//!   `MAX_STEPS` + slice budget policy (passed in here as a [`Budget`] decision and mapped by
//!   the wrapper to status codes), the status-int mapping, the trace ring + formatting,
//!   transcript synchronisation and the embedded images. A GPU-drain error appends a
//!   transcript diagnostic and yields its error status.
//!
//! The crate is `no_std` + `alloc`, performs no host I/O (no filesystem, environment,
//! threads or wall clock) and has no external dependencies, so it compiles unchanged to
//! `wasm32-unknown-unknown` for the exhibit and natively for the CLI. Trace *recording data*
//! (fetch word + step tag + PCs) is returned unformatted by [`step_once`]; string formatting
//! lives in the wrappers.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

use alloc::string::String;

use vasm::Image;
use vcpu::{Bus, Machine, Memory, Ram, State, StepResult, csr};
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
        return Err(alloc::format!(
            "load address {load:#010x} is outside RAM (0x00000000–0x003FFFFF)"
        ));
    }
    let end = image.end_addr();
    if end > u64::from(RAM_SIZE) {
        return Err(alloc::format!(
            "payload ends at {end:#010x}, past the end of RAM ({RAM_SIZE:#010x})"
        ));
    }
    if load == 0 {
        if size > KERNEL_MAX_PAYLOAD {
            return Err(alloc::format!(
                "kernel payload is {size} bytes; the kernel cap is {KERNEL_MAX_PAYLOAD} bytes (512 KiB)"
            ));
        }
    } else if is_slot_base(load) {
        if size > APP_MAX_PAYLOAD {
            return Err(alloc::format!(
                "app payload is {size} bytes; the app cap is {APP_MAX_PAYLOAD} bytes (48 KiB - 24)"
            ));
        }
    } else if load < GENERIC_MIN_BASE {
        // ABI §1 rule 3 calls any other RAM base "generic" but forbids overlapping the
        // kernel/slot regions. MEMORY-MAP §1 puts the kernel image/heap/stack/trap stack and all
        // app slots in 0x0000_0000–0x0017_FFFF, so 0x0018_0000 is the first safe generic base.
        return Err(alloc::format!(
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
    .map_err(|error| alloc::format!("cannot map the timer at {TIMER_BASE:#010x}: {error:?}"))?;
    bus.map(UART_BASE, UART_SIZE, Uart::new())
        .map_err(|error| alloc::format!("cannot map the UART at {UART_BASE:#010x}: {error:?}"))?;
    bus.map(
        KEYBOARD_BASE,
        KEYBOARD_SIZE,
        Keyboard::with_keys(KEYBOARD_BASE, keys),
    )
    .map_err(|error| alloc::format!("cannot map the keyboard at {KEYBOARD_BASE:#010x}: {error:?}"))?;
    bus.map(DISK_BASE, DISK_SIZE, Disk::with_image(DISK_BASE, disk))
        .map_err(|error| alloc::format!("cannot map the disk at {DISK_BASE:#010x}: {error:?}"))?;
    bus.map(FB_BASE, FB_SIZE, Vram::new())
        .map_err(|error| alloc::format!("cannot map the framebuffer at {FB_BASE:#010x}: {error:?}"))?;
    bus.map(GPU_BASE, GPU_SIZE, Gpu::new())
        .map_err(|error| alloc::format!("cannot map the GPU at {GPU_BASE:#010x}: {error:?}"))?;
    let mut machine = Machine::new(bus);
    let copied = machine
        .bus_mut()
        .ram_mut()
        .load(image.load_addr, &image.payload);
    if !copied {
        return Err(alloc::format!(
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

/// RAM plus the framebuffer, over the frozen physical address space the GPU can touch.
///
/// The frozen map puts RAM at `0x0000_0000`–`0x003F_FFFF` and the framebuffer at
/// `0x0040_0000`–`0x0052_BFFF` (`docs/specs/MEMORY-MAP.md` §1); everything above the framebuffer
/// up to `0x0052_C000` is device memory with a hole after it. A GPU submit needs both at once: it
/// reads SPRITE rows from RAM and writes pixels into the framebuffer device. `Bus::split_mut`
/// borrows RAM and both device regions for the duration of one drain, and this type composes the
/// RAM and framebuffer halves into the single [`Memory`] the device consumes. Addresses in the
/// hole (`0x0052_C000`–`0x005F_FFFF`) are not contained, so an out-of-range read is reported as
/// such (SPRITE turns it into a no-op instead of faulting, MEMORY-MAP §3.1).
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
/// A SUBMIT is synchronous (MEMORY-MAP §3): the GPU drains the ring right after the CPU step
/// that wrote it, before the next instruction retires. Spark work never advances MTIME. The
/// drain borrows RAM plus both regions through `Bus::split_mut` and hands the GPU one composed
/// memory view. A machine booted without those devices is a no-op.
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

/// The trace tag column for a step result (the exact strings both wrappers printed).
pub fn step_tag(result: StepResult) -> &'static str {
    match result {
        StepResult::Executed => "exec",
        StepResult::Trapped => "trap",
        StepResult::Interrupt => "irq",
        StepResult::Halted => "halt",
        StepResult::UnhandledTrap => "unhandled",
        StepResult::Suspended => "wfi",
        StepResult::Stopped => "stopped",
    }
}

/// The caller's budget decision for one [`step_once`] call.
///
/// The wrapper computes this from its own counters *before* the call; [`step_once`] only
/// consults it after the timer sync and state handling, exactly where both wrappers checked
/// their budgets. `vrun` uses only [`Budget::Available`]/[`Budget::Exhausted`]; `vshow` maps
/// `SessionExhausted` to its cumulative-budget status and `SliceExhausted` to "still running".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Budget {
    /// A step may be taken.
    Available,
    /// The caller-wide (session/run) step budget is exhausted.
    SessionExhausted,
    /// This slice's step budget is exhausted (the machine may continue on the next slice).
    SliceExhausted,
}

/// Why a suspended machine can never wake (ISA §8 deadlock).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeadlockKind {
    /// The timer device is missing (unreachable for a [`boot`] machine; `vrun` reported it
    /// with its own diagnostic text).
    TimerMissing,
    /// WFI with no armed+enabled timer (`mie` bit 0 clear, or no deadline that wakes it).
    Suspended,
}

/// The unformatted record of one taken step: the data behind a trace line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepRecord {
    /// PC before the step.
    pub pc: u32,
    /// Instruction word at `pc`, present only when the step fetched observationally.
    pub word: Option<u32>,
    /// PC after the step.
    pub next: u32,
    /// How the step ended.
    pub result: StepResult,
}

/// The outcome of one [`step_once`] call. No step was taken for the terminal, deadlock and
/// budget variants; a step *was* taken for [`StepOutcome::Stepped`] and
/// [`StepOutcome::GpuDrainError`] (the caller's step counters advance in both cases).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    /// One step was taken and any pending GPU submit was drained.
    Stepped(StepRecord),
    /// The machine halted; `status` is `a0`.
    Halted {
        /// Machine stop status (`a0`), 32 bits.
        status: u32,
    },
    /// A trap was taken while `mtvec == 0`.
    UnhandledTrap {
        /// Trap cause (`mcause`).
        cause: u32,
        /// Trap value (`mtval`).
        mtval: u32,
        /// Faulting PC (`mepc`).
        pc: u32,
    },
    /// WFI suspended with no wake source that can fire.
    Deadlock(DeadlockKind),
    /// The caller's session/run budget decision was exhausted.
    BudgetExhausted,
    /// The caller's slice budget decision was exhausted.
    SliceExhausted,
    /// The step was taken but draining its GPU submit failed. The message is data: the
    /// wrapper decides what it means (`vrun` aborts the run, `vshow` appends a transcript
    /// diagnostic and reports its error status), exactly as before the extraction.
    GpuDrainError {
        /// The step that was taken before the failed drain.
        record: StepRecord,
        /// The drain failure message (the same text [`drain_gpu`] returns).
        message: String,
    },
}

/// Takes (at most) one machine step, preserving the exact ordering both wrappers shared:
///
/// timer sync from `instr_count` → state match (`Halted`/`UnhandledTrap` return, `Suspended`
/// attempts the WFI timer fast-forward and re-checks) → `budget` decision → observational
/// `fetch32` (only when `want_fetch`) → `Machine::step` → immediate GPU drain on `SUBMIT`.
///
/// Budget policy stays with the caller: `budget` is consulted only after the state handling
/// above, and neither its value nor the caller's counters change during the fast-forward
/// retry, so the decision is the one the wrapper would have made at that point in its loop.
pub fn step_once(machine: &mut Machine, want_fetch: bool, budget: Budget) -> StepOutcome {
    // Keep MTIME in step with retired instructions before sampling the line. The WFI
    // fast-forward `continue`s back to here, re-syncing with the same retired count.
    loop {
        let retired = machine.instr_count();
        if let Some(timer) = machine.bus_mut().device_as_mut::<Timer>(TIMER_BASE) {
            timer.set_retired(retired);
        }

        match machine.state() {
            State::Halted { status } => return StepOutcome::Halted { status },
            State::UnhandledTrap { cause, mtval, pc } => {
                return StepOutcome::UnhandledTrap { cause, mtval, pc };
            }
            State::Suspended => {
                if !machine.wake_condition() {
                    // The retired count cannot have moved since the sync above.
                    let mie = machine.csr(csr::MIE).unwrap_or(0);
                    let timer_can_assert = machine
                        .bus()
                        .device_as::<Timer>(TIMER_BASE)
                        .is_some_and(Timer::can_assert);
                    if mie & 1 != 0 && timer_can_assert {
                        let moved = {
                            let Some(timer) = machine.bus_mut().device_as_mut::<Timer>(TIMER_BASE)
                            else {
                                return StepOutcome::Deadlock(DeadlockKind::TimerMissing);
                            };
                            timer.set_retired(retired);
                            timer.fast_forward_to_deadline()
                        };
                        if moved && machine.wake_condition() {
                            continue;
                        }
                    }
                    return StepOutcome::Deadlock(DeadlockKind::Suspended);
                }
            }
            State::Running => {}
        }
        break;
    }

    match budget {
        Budget::SessionExhausted => return StepOutcome::BudgetExhausted,
        Budget::SliceExhausted => return StepOutcome::SliceExhausted,
        Budget::Available => {}
    }

    let pc = machine.pc();
    // Only read the word for the trace: the fetch is an observer and must not perturb a
    // future side-effecting device region.
    let word = if want_fetch {
        machine.bus_mut().fetch32(pc).ok()
    } else {
        None
    };
    let result = machine.step();
    // A SUBMIT is synchronous (MEMORY-MAP §3): drain right after the CPU step that wrote it,
    // before the next instruction retires. (The drain cannot move the CPU PC; reading `next`
    // after it keeps the wrappers' original trace point.)
    match drain_gpu(machine) {
        Ok(()) => StepOutcome::Stepped(StepRecord {
            pc,
            word,
            next: machine.pc(),
            result,
        }),
        Err(message) => StepOutcome::GpuDrainError {
            record: StepRecord {
                pc,
                word,
                next: machine.pc(),
                result,
            },
            message,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vcpu::Device as _;

    // Note: `DeadlockKind::TimerMissing` is unreachable by construction and deliberately has
    // no test here: the fast-forward branch is entered only when `timer_can_assert` (which
    // requires `device_as::<Timer>(TIMER_BASE)` to be `Some`) already held, so the timer
    // device cannot be missing when that branch re-borrows it.

    /// Tick size handed to `boot`: large enough that retiring the single `wfi` word does not
    /// itself reach the deadline, so only the fast-forward can move `MTIME` there.
    const TICK_INSTRS: u64 = 50_000;
    /// Small future `MTIMECMP_LO` deadline used by the wakeable-`WFI` setups.
    const DEADLINE: u32 = 10;
    /// Timer register offsets (MEMORY-MAP §5), mirrored from the device model.
    const TIMER_MTIMECMP_LO: u32 = 0x08;
    const TIMER_CTRL: u32 = 0x10;

    fn boot_source(source: &str) -> Machine {
        let image = vasm::assemble(source, 0).expect("synthetic program assembles");
        boot(&image, TICK_INSTRS, &[], &[]).expect("synthetic program boots")
    }

    fn boot_source_with_tick_instrs(source: &str, tick_instrs: u64) -> Machine {
        let image = vasm::assemble(source, 0).expect("synthetic program assembles");
        boot(&image, tick_instrs, &[], &[]).expect("synthetic program boots")
    }

    fn arm_timer(machine: &mut Machine, deadline: u32) {
        let timer = machine
            .bus_mut()
            .device_as_mut::<Timer>(TIMER_BASE)
            .expect("boot maps a timer");
        timer.write32(TIMER_BASE + TIMER_CTRL, 1);
        timer.write32(TIMER_BASE + TIMER_MTIMECMP_LO, deadline);
    }

    fn timer_mtime(machine: &Machine) -> u64 {
        machine
            .bus()
            .device_as::<Timer>(TIMER_BASE)
            .expect("boot maps a timer")
            .mtime()
    }

    /// Steps with `Budget::Available` until the machine suspends in `WFI`.
    fn step_until_suspended(machine: &mut Machine) {
        let mut suspended = false;
        let mut last = None;
        for _ in 0..16 {
            let outcome = step_once(machine, false, Budget::Available);
            suspended = matches!(
                outcome,
                StepOutcome::Stepped(StepRecord {
                    result: StepResult::Suspended,
                    ..
                })
            );
            last = Some(outcome);
            if suspended {
                break;
            }
        }
        assert!(
            suspended,
            "machine did not suspend within 16 steps; last outcome {last:?}"
        );
        assert_eq!(machine.state(), State::Suspended);
    }

    /// Boots a bare `wfi` program and steps it into `Suspended`; when `armed`, the timer is
    /// enabled with a future deadline and `mie` bit 0 set *before* stepping (the wakeable
    /// setup shared by the fast-forward and budget-precedence pins).
    fn suspended_wfi(armed: bool) -> Machine {
        let mut machine = boot_source("_start:\n    wfi\n");
        if armed {
            arm_timer(&mut machine, DEADLINE);
            assert!(machine.set_csr(csr::MIE, 1));
        }
        step_until_suspended(&mut machine);
        machine
    }

    #[test]
    fn wfi_fast_forward_wakes_at_deadline_without_retiring() {
        let mut machine = suspended_wfi(true);
        let wfi_pc = machine.pc();
        let count_before = machine.instr_count();
        assert_eq!(timer_mtime(&machine), 0, "deadline is still in the future");

        let outcome = step_once(&mut machine, false, Budget::Available);

        assert_eq!(
            outcome,
            StepOutcome::Stepped(StepRecord {
                pc: wfi_pc,
                word: None,
                next: wfi_pc + 4,
                result: StepResult::Executed,
            })
        );
        assert_eq!(timer_mtime(&machine), u64::from(DEADLINE));
        assert_eq!(machine.instr_count(), count_before);
        assert_eq!(machine.state(), State::Running);
    }

    #[test]
    fn bare_wfi_deadlocks_at_step_once() {
        let mut machine = suspended_wfi(false);
        let count_before = machine.instr_count();

        let outcome = step_once(&mut machine, false, Budget::Available);

        assert_eq!(outcome, StepOutcome::Deadlock(DeadlockKind::Suspended));
        assert_eq!(machine.state(), State::Suspended);
        assert_eq!(machine.instr_count(), count_before);
    }

    #[test]
    fn budget_session_exhausted_on_running_machine_does_not_step() {
        let mut machine = boot_source("_start:\n    li a0, 0\n    halt\n");
        let pc_before = machine.pc();

        let outcome = step_once(&mut machine, false, Budget::SessionExhausted);

        assert_eq!(outcome, StepOutcome::BudgetExhausted);
        assert_eq!(machine.instr_count(), 0);
        assert_eq!(machine.pc(), pc_before);
    }

    #[test]
    fn budget_slice_exhausted_on_running_machine_does_not_step() {
        let mut machine = boot_source("_start:\n    li a0, 0\n    halt\n");
        let pc_before = machine.pc();

        let outcome = step_once(&mut machine, false, Budget::SliceExhausted);

        assert_eq!(outcome, StepOutcome::SliceExhausted);
        assert_eq!(machine.instr_count(), 0);
        assert_eq!(machine.pc(), pc_before);
    }

    #[test]
    fn halted_state_beats_session_budget() {
        let mut machine = boot_source("_start:\n    li a0, 7\n    halt\n");
        for _ in 0..16 {
            match step_once(&mut machine, false, Budget::Available) {
                StepOutcome::Stepped(record) if record.result == StepResult::Halted => break,
                StepOutcome::Stepped(_) => {}
                other => panic!("expected Stepped steps to halt, got {other:?}"),
            }
        }
        assert_eq!(machine.state(), State::Halted { status: 7 });
        let count_before = machine.instr_count();

        let outcome = step_once(&mut machine, false, Budget::SessionExhausted);

        assert_eq!(outcome, StepOutcome::Halted { status: 7 });
        assert_eq!(machine.instr_count(), count_before);
    }

    #[test]
    fn unhandled_trap_state_beats_slice_budget() {
        let mut machine = boot_source("_start:\n    ebreak\n");
        // One available step executes the `ebreak` into the unhandled-trap state.
        let first = step_once(&mut machine, false, Budget::Available);
        assert_eq!(
            first,
            StepOutcome::Stepped(StepRecord {
                pc: 0,
                word: None,
                next: 0,
                result: StepResult::UnhandledTrap,
            })
        );
        let count_before = machine.instr_count();

        let outcome = step_once(&mut machine, false, Budget::SliceExhausted);

        // Cause 3 is `CAUSE_BREAKPOINT` (`Cpu/src/csr.rs`); `ebreak` traps with `mtval == 0`.
        assert_eq!(
            outcome,
            StepOutcome::UnhandledTrap {
                cause: 3,
                mtval: 0,
                pc: 0,
            }
        );
        assert_eq!(machine.instr_count(), count_before);
    }

    #[test]
    fn unhandled_trap_distinguishes_mtval_from_pc_after_preceding_instruction() {
        // A preceding instruction puts `ebreak` at pc 4, so the trap pc (4) differs from
        // `mtval` (0: `raise(Cause::Breakpoint, 0, pc)` in `Cpu/src/machine.rs`). Unlike the
        // pc-0 case above, a swap of the `mtval`/`pc` fields in `step_once` would fail here.
        let mut machine = boot_source("_start:\n    li a0, 0\n    ebreak\n");
        let first = step_once(&mut machine, false, Budget::Available);
        assert_eq!(
            first,
            StepOutcome::Stepped(StepRecord {
                pc: 0,
                word: None,
                next: 4,
                result: StepResult::Executed,
            })
        );
        let second = step_once(&mut machine, false, Budget::Available);
        assert_eq!(
            second,
            StepOutcome::Stepped(StepRecord {
                pc: 4,
                word: None,
                next: 4,
                result: StepResult::UnhandledTrap,
            })
        );
        let count_before = machine.instr_count();

        let outcome = step_once(&mut machine, false, Budget::SliceExhausted);

        assert_eq!(
            outcome,
            StepOutcome::UnhandledTrap {
                cause: 3,
                mtval: 0,
                pc: 4,
            }
        );
        assert_eq!(machine.instr_count(), count_before);
    }

    #[test]
    fn loop_top_timer_sync_advances_mtime_before_wfi() {
        // With `tick_instrs = 1` one retired instruction is one tick. The `li` retires
        // (instr_count 1); the loop-top sync at the start of the next `step_once` must
        // advance MTIME to 1 *before* the `wfi` is executed into Suspended. Deleting that
        // sync leaves the timer's retired count at 0 here (no fast-forward has run yet).
        let mut machine =
            boot_source_with_tick_instrs("_start:\n    li a0, 0\n    wfi\n", 1);
        arm_timer(&mut machine, DEADLINE);
        assert_eq!(timer_mtime(&machine), 0);

        let first = step_once(&mut machine, false, Budget::Available);
        assert_eq!(
            first,
            StepOutcome::Stepped(StepRecord {
                pc: 0,
                word: None,
                next: 4,
                result: StepResult::Executed,
            })
        );
        assert_eq!(machine.instr_count(), 1);

        let second = step_once(&mut machine, false, Budget::Available);
        assert_eq!(
            second,
            StepOutcome::Stepped(StepRecord {
                pc: 4,
                word: None,
                next: 4,
                result: StepResult::Suspended,
            })
        );
        assert_eq!(machine.state(), State::Suspended);
        assert_eq!(
            timer_mtime(&machine),
            1,
            "loop-top sync must advance MTIME from the one pre-WFI instruction"
        );
    }

    #[test]
    fn masked_mie_timer_deadlocks_without_fast_forward() {
        // Timer armed+enabled but `mie` bit 0 clear: no fast-forward may run, so the
        // suspended machine deadlocks with MTIME unchanged.
        let mut machine = boot_source("_start:\n    wfi\n");
        arm_timer(&mut machine, DEADLINE);
        assert_eq!(machine.csr(csr::MIE).unwrap_or(0), 0, "mie bit 0 stays clear");
        step_until_suspended(&mut machine);
        let count_before = machine.instr_count();
        assert_eq!(timer_mtime(&machine), 0);

        let outcome = step_once(&mut machine, false, Budget::Available);

        assert_eq!(outcome, StepOutcome::Deadlock(DeadlockKind::Suspended));
        assert_eq!(machine.state(), State::Suspended);
        assert_eq!(timer_mtime(&machine), 0, "masked mie must not fast-forward MTIME");
        assert_eq!(machine.instr_count(), count_before);
    }

    #[test]
    fn deadlocked_suspended_beats_session_budget() {
        let mut machine = suspended_wfi(false);
        let count_before = machine.instr_count();

        let outcome = step_once(&mut machine, false, Budget::SessionExhausted);

        assert_eq!(outcome, StepOutcome::Deadlock(DeadlockKind::Suspended));
        assert_eq!(machine.state(), State::Suspended);
        assert_eq!(machine.instr_count(), count_before);
    }

    #[test]
    fn wakeable_suspended_fast_forwards_before_slice_budget_returns() {
        let mut machine = suspended_wfi(true);
        let wfi_pc = machine.pc();
        let count_before = machine.instr_count();
        assert_eq!(timer_mtime(&machine), 0);

        let outcome = step_once(&mut machine, false, Budget::SliceExhausted);

        // The slice budget wins the return value, but the state handling (and its timer
        // fast-forward side effect) has already happened by the time it is consulted.
        assert_eq!(outcome, StepOutcome::SliceExhausted);
        assert_eq!(timer_mtime(&machine), u64::from(DEADLINE));
        assert_eq!(machine.state(), State::Suspended);
        assert_eq!(machine.pc(), wfi_pc);
        assert_eq!(machine.instr_count(), count_before);
    }

    #[test]
    fn gpu_submit_without_framebuffer_is_drain_error_and_stays_pending() {
        // Hand-build a machine with only the GPU mapped (no framebuffer `Vram`), so
        // `drain_gpu`'s `split_mut(FB_BASE, GPU_BASE)` must fail after the `SUBMIT` store.
        let image = vasm::assemble(
            "_start:\n    li t0, 0x00600024\n    li t1, 1\n    sw t1, 0(t0)\n    halt\n",
            0,
        )
        .expect("synthetic program assembles");
        let sw_pc = vasm::disassemble_image(&image)
            .into_iter()
            .find(|line| line.text.starts_with("sw "))
            .expect("program stores to SUBMIT")
            .addr;

        let mut bus = Bus::new();
        bus.map(GPU_BASE, GPU_SIZE, Gpu::new())
            .expect("GPU maps alone");
        let mut machine = Machine::new(bus);
        assert!(machine
            .bus_mut()
            .ram_mut()
            .load(image.load_addr, &image.payload));
        machine.set_pc(image.entry);
        machine.set_gpr(2, image.stack_top);

        let mut outcome = None;
        for _ in 0..16 {
            match step_once(&mut machine, false, Budget::Available) {
                StepOutcome::Stepped(_) => {}
                other => {
                    outcome = Some(other);
                    break;
                }
            }
        }
        let outcome = outcome.expect("the SUBMIT store ends stepping with a drain error");

        assert_eq!(
            outcome,
            StepOutcome::GpuDrainError {
                record: StepRecord {
                    pc: sw_pc,
                    word: None,
                    next: sw_pc + 4,
                    result: StepResult::Executed,
                },
                message: String::from(
                    "a GPU submit was issued but the framebuffer/GPU devices are not mapped",
                ),
            }
        );
        let gpu = machine
            .bus()
            .device_as::<Gpu>(GPU_BASE)
            .expect("GPU is mapped");
        assert!(
            gpu.submit_pending(),
            "the failed drain must leave the submit pending"
        );
    }
}
