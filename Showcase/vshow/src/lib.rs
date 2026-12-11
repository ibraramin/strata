//! `vshow` — the browser exhibit harness for the VL Stack (`docs/sessions/S8-showcase.md`).
//!
//! This crate is the only wasm-shaped surface in the repository. It compiles the **same** machine
//! (`vcpu` + `vdev` + `vgpu`) that `vrun` drives natively and exposes it with a raw C ABI: no
//! wasm-bindgen, no imports, no JavaScript glue beyond reading integers and memory out of the wasm
//! instance. The kernel image and the VBFS disk are embedded at compile time with
//! `include_bytes!`, so a single `.wasm` file is a complete, self-contained machine (no `fetch` of
//! the OS, no CDN). `Showcase/build.sh` runs `OS/build.sh` first, which is why the embed paths
//! under `build/` must exist before this crate compiles.
//!
//! **Parity contract.** Machine construction and stepping come from the shared `vmachine`
//! crate (`Vm/`), the same core `vrun` drives natively: MTIME is synced from
//! `Machine::instr_count` before every step, the halted/unhandled-trap/WFI states are checked
//! in the same order, a suspended machine with an armed+enabled timer (and `mie` bit 0) is
//! fast-forwarded to its deadline, a GPU `SUBMIT` is drained immediately after the step that
//! wrote it, and the budget counts machine steps. What stays here is the wasm policy: the
//! cumulative `MAX_STEPS` + slice budgets (passed to `vmachine::step_once` as a decision and
//! mapped to the status codes below), the trace ring, transcript sync and the C ABI. There is
//! no host time, no thread and no randomness anywhere in the machinery; `tools`/`web` only
//! ever observe bytes. Parity is pinned by matching FNV-1a goldens on both sides
//! (`Tools/vrun/tests/smoke.rs` and `Showcase/test/smoke.mjs`) run on the same canonical
//! script.
//!
//! **Status codes** (shared by `vshow_step` and `vshow_create`):
//!
//! | Code | Meaning |
//! |---|---|
//! | `1` | halted with status 0 (clean shutdown) |
//! | `2` | halted with non-zero status |
//! | `3` | unhandled trap |
//! | `4` | deadlock (WFI with no wake source) |
//! | `5` | machine-step budget exhausted ([`MAX_STEPS`]) |
//! | `0` | still running (slice exhausted, call again) |
//! | `-1` | no session, boot failure or internal error |
//!
//! A failed `vshow_create` leaves the diagnostic text in the transcript buffer so the page can show
//! it; `vshow_step` after a terminal status is a no-op that returns the same status.
//!
//! **Compile-and-run exports** (`mod compile`, P3 Stage-1 spike): `vcompile_run` and the
//! `vcompile_*` accessors compile host-side V-lang source (the Rust `vlang` compiler linked into
//! this same wasm module) in halt mode and run the resulting image on a fresh emulated machine
//! with no kernel image loaded. Their status codes are a distinct namespace documented in
//! `compile.rs` and deliberately do not reuse the `vshow_step` meanings above.

use core::fmt::Write as _;
use std::cell::RefCell;

use vcpu::Machine;
use vdev::{KEYBOARD_BASE, Keyboard, TICK_INSTRS_DEFAULT, UART_BASE, Uart};
use vgpu::{FB_BASE, FB_SIZE, Vram};
use vmachine::{Budget, StepOutcome, step_once, step_tag};

mod compile;
mod trace;

use trace::{Trace, TraceEntry};

/// The embedded kernel image (`build/kernel.vbin`, built by `bash OS/build.sh`).
const KERNEL_VBIN: &[u8] = include_bytes!("../../../build/kernel.vbin");
/// The embedded VBFS disk (`build/disk.img`, built by `bash OS/build.sh`).
const DISK_IMG: &[u8] = include_bytes!("../../../build/disk.img");

/// Maximum machine steps per session. Matches the 400 M cap the session gates use for `vrun`
/// (`ABI.md` §5 `--max-instr`); a boot-to-shell session spends ~40 M of it and the canonical smoke
/// script, at the current pin, spends fetched 41,165,547 (asserted in both runners' smokes) /
/// steps 41,165,580.
pub const MAX_STEPS: u64 = 400_000_000;

/// Maximum caller-supplied kernel-image length accepted on the `vshow_create` copy path:
/// the guest contract cap (`vmachine::KERNEL_MAX_PAYLOAD` in `Vm/src/lib.rs`, the ABI loader
/// cap, 512 KiB). Referenced rather than duplicated so the two cannot drift.
pub(crate) const MAX_KERNEL_IMAGE_BYTES: usize = vmachine::KERNEL_MAX_PAYLOAD as usize;

/// Maximum caller-supplied disk-image length accepted on the `vshow_create` copy path
/// (1 MiB): a deliberate vshow-only input limit. The shipped disk is 138,240 B (270 sectors)
/// and the guest contract / native runner allow larger disks; this cap applies only to the
/// wasm `vshow_create` copy path (the embedded zero-length path is unaffected).
pub(crate) const MAX_DISK_IMAGE_BYTES: usize = 1024 * 1024;

/// Slice-returned status: the requested budget was consumed, the machine is still runnable.
pub const STATUS_RUNNING: i32 = 0;
/// Terminal status: the machine HALTed with `a0 == 0`.
pub const STATUS_HALTED_OK: i32 = 1;
/// Terminal status: the machine HALTed with a non-zero status word.
pub const STATUS_HALTED_FAIL: i32 = 2;
/// Terminal status: an unhandled trap stopped the machine.
pub const STATUS_UNHANDLED_TRAP: i32 = 3;
/// Terminal status: WFI with no interrupt source that can wake it (ISA §8 deadlock).
pub const STATUS_DEADLOCK: i32 = 4;
/// Terminal status: [`MAX_STEPS`] reached with the machine still running.
pub const STATUS_BUDGET: i32 = 5;
/// No session / boot failure / internal error.
pub const STATUS_ERROR: i32 = -1;

thread_local! {
    /// The live session; created by `vshow_create`, dropped by `vshow_free`.
    static SESSION: RefCell<Option<Show>> = const { RefCell::new(None) };
    /// Boot diagnostics shown in the transcript pane when no session exists.
    static DIAG: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// One booted machine plus the buffers the page reads: transcript bytes, trace ring, status.
struct Show {
    machine: Machine,
    /// Machine steps taken since `vshow_create` (the run-local counter `vrun --trace` prints).
    steps: u64,
    status: i32,
    /// Cumulative UART TX bytes (the transcript), appended as the UART buffer grows.
    transcript: Vec<u8>,
    transcript_seen: usize,
    trace: Trace,
    /// Formatted trace text, rebuilt on `vshow_trace_ptr` so stepping never pays for formatting.
    trace_text: String,
}

impl Show {
    fn new(machine: Machine) -> Self {
        Self {
            machine,
            steps: 0,
            status: STATUS_RUNNING,
            transcript: Vec::new(),
            transcript_seen: 0,
            trace: Trace::new(),
            trace_text: String::new(),
        }
    }

    /// Appends UART bytes produced since the last call (the UART buffer is never drained).
    fn sync_transcript(&mut self) {
        if let Some(uart) = self.machine.bus().device_as::<Uart>(UART_BASE) {
            let all = uart.transcript();
            if all.len() > self.transcript_seen {
                self.transcript.extend_from_slice(&all[self.transcript_seen..]);
                self.transcript_seen = all.len();
            }
        }
    }

    /// Executes `budget` machine steps (or stops earlier at a terminal state / [`MAX_STEPS`]).
    ///
    /// Stepping itself is `vmachine::step_once` (shared with `vrun`); this wrapper owns only
    /// the budget policy — cumulative [`MAX_STEPS`] first, then this slice's `budget` — the
    /// status mapping and the trace ring. A GPU-drain failure appends the diagnostic to the
    /// transcript and reports [`STATUS_ERROR`], without recording the step (as before).
    fn run_slice(&mut self, budget: u32) -> i32 {
        if self.status != STATUS_RUNNING || budget == 0 {
            return self.status;
        }
        let mut taken: u64 = 0;
        loop {
            let decision = if self.steps >= MAX_STEPS {
                Budget::SessionExhausted
            } else if taken >= u64::from(budget) {
                Budget::SliceExhausted
            } else {
                Budget::Available
            };
            match step_once(&mut self.machine, true, decision) {
                StepOutcome::Halted { status } => {
                    self.status = if status == 0 {
                        STATUS_HALTED_OK
                    } else {
                        STATUS_HALTED_FAIL
                    };
                    return self.status;
                }
                StepOutcome::UnhandledTrap { .. } => {
                    self.status = STATUS_UNHANDLED_TRAP;
                    return self.status;
                }
                StepOutcome::Deadlock(_) => {
                    self.status = STATUS_DEADLOCK;
                    return self.status;
                }
                StepOutcome::BudgetExhausted => {
                    self.status = STATUS_BUDGET;
                    return self.status;
                }
                StepOutcome::SliceExhausted => return self.status,
                StepOutcome::GpuDrainError { message, .. } => {
                    self.steps += 1;
                    self.push_diag(&message);
                    self.status = STATUS_ERROR;
                    return self.status;
                }
                StepOutcome::Stepped(record) => {
                    self.steps += 1;
                    taken += 1;
                    self.trace.push(TraceEntry {
                        steps: self.steps,
                        pc: record.pc,
                        word: record.word,
                        next: record.next,
                        tag: step_tag(record.result),
                    });
                }
            }
        }
    }

    /// Rebuilds the formatted trace text (oldest entry first).
    fn format_trace(&mut self) {
        self.trace_text.clear();
        for entry in self.trace.iter() {
            let word_text = match entry.word {
                Some(word) => format!("{word:#010x}"),
                None => String::from("----------"),
            };
            let _ = writeln!(
                self.trace_text,
                "{:>10} {:#010x} {} -> {:#010x} {}",
                entry.steps, entry.pc, word_text, entry.next, entry.tag
            );
        }
    }

    fn push_diag(&mut self, text: &str) {
        self.sync_transcript();
        self.transcript
            .extend_from_slice(format!("vshow: {text}\n").as_bytes());
        self.transcript_seen = self
            .machine
            .bus()
            .device_as::<Uart>(UART_BASE)
            .map_or(self.transcript_seen, |uart| uart.transcript().len());
    }
}

fn with_session<R>(f: impl FnOnce(&mut Show) -> R) -> Option<R> {
    SESSION.with(|cell| cell.borrow_mut().as_mut().map(f))
}

fn set_diag(text: &str) {
    DIAG.with(|diag| {
        let mut diag = diag.borrow_mut();
        diag.clear();
        diag.extend_from_slice(format!("vshow: {text}\n").as_bytes());
    });
}

fn create_from(kernel: &[u8], disk: &[u8]) -> i32 {
    DIAG.with(|diag| diag.borrow_mut().clear());
    let outcome = (|| {
        let image = vasm::Image::from_bytes(kernel)
            .map_err(|error| format!("kernel image: {error}"))?;
        let machine = vmachine::boot(&image, TICK_INSTRS_DEFAULT, &[], disk)?;
        Ok::<Show, String>(Show::new(machine))
    })();
    match outcome {
        Ok(show) => {
            SESSION.with(|cell| *cell.borrow_mut() = Some(show));
            STATUS_RUNNING
        }
        Err(error) => {
            SESSION.with(|cell| *cell.borrow_mut() = None);
            set_diag(&error);
            STATUS_ERROR
        }
    }
}

/// Validates a caller-supplied `(ptr, len)` pair against the linear-memory length and a
/// per-site maximum copied length.
///
/// Zero length always succeeds as an empty range at `ptr` (preserving the existing
/// zero-length behaviour, where callers substitute the embedded images / empty source).
/// A non-zero length rejects a null pointer, `ptr + len` overflow, any range whose
/// end exceeds `mem_len`, and any length over `max_len` (enforced even when the range
/// itself would be in bounds).
fn checked_range(ptr: u32, len: u32, mem_len: usize, max_len: usize) -> Option<(usize, usize)> {
    let start = ptr as usize;
    if len == 0 {
        return Some((start, 0));
    }
    if len as usize > max_len {
        return None;
    }
    if ptr == 0 {
        return None;
    }
    // Checked in the u32 domain first: on a 64-bit host a `usize` add would not
    // overflow for a near-`u32::MAX` pointer, but the wasm32 ABI pointer must not wrap.
    let end = ptr.checked_add(len)? as usize;
    if end > mem_len {
        return None;
    }
    Some((start, len as usize))
}

/// Current wasm linear-memory length in bytes.
#[cfg(target_arch = "wasm32")]
fn linear_mem_len() -> usize {
    // Memory 0 is the module's sole linear memory; `memory_size` is a pure query.
    let pages = core::arch::wasm32::memory_size(0);
    pages.saturating_mul(65536)
}

/// Host (non-wasm) linear-memory length.
///
/// The raw-pointer exports are a wasm32 surface; host tests drive the internal
/// `create_from` / `compile_and_run` paths and never a real non-zero-length raw
/// pointer, so fail closed with length 0 (a non-zero `copy_in` is always rejected).
#[cfg(not(target_arch = "wasm32"))]
fn linear_mem_len() -> usize {
    0
}

/// Why a caller-supplied copy was rejected: the range is out of bounds, or its length
/// exceeds the site's cap (see [`checked_range`]).
#[derive(Debug, PartialEq, Eq)]
enum CopyInError {
    OutOfBounds,
    TooLarge,
}

/// Copies `len` bytes from a caller-supplied wasm linear-memory pointer, if the
/// `(ptr, len)` pair is in bounds and `len <= max_len` (see [`checked_range`]):
/// cap violations are reported distinctly ([`CopyInError::TooLarge`]) from bounds
/// failures ([`CopyInError::OutOfBounds`]) so callers can word their diagnostics.
///
/// # Safety
///
/// On wasm32 the caller must pass a pointer/length pair valid in the module's current
/// linear memory for the duration of the call (the page passes `0, 0` to use the embedded
/// images); the checked range is then dereferenced. On host targets the length check
/// fails closed, so no non-zero range is ever dereferenced.
unsafe fn copy_in_capped(ptr: u32, len: u32, max_len: usize) -> Result<Vec<u8>, CopyInError> {
    // Early cap check classifies TooLarge vs bounds; checked_range re-checks the cap as the
    // standalone-validator defense (both layers pinned by tests).
    if len as usize > max_len {
        return Err(CopyInError::TooLarge);
    }
    let (start, len) =
        checked_range(ptr, len, linear_mem_len(), max_len).ok_or(CopyInError::OutOfBounds)?;
    if len == 0 {
        return Ok(Vec::new());
    }
    // SAFETY: `checked_range` proved `[start, start+len)` lies inside linear memory.
    let slice = unsafe { core::slice::from_raw_parts(start as *const u8, len) };
    Ok(slice.to_vec())
}

/// Creates the machine from a caller-supplied kernel/disk **or** the embedded images.
///
/// Pass `len_kernel == 0` and `len_disk == 0` to boot the compile-time embedded
/// `build/kernel.vbin` + `build/disk.img` (what the page does). Non-zero lengths copy that many
/// bytes out of wasm linear memory instead; the kernel is still validated by the loader rules.
///
/// Returns [`STATUS_RUNNING`] (0) on success, [`STATUS_ERROR`] (-1) on a bad image or boot failure
/// (the message lands in the transcript buffer). Any existing session is replaced.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_create(
    kernel_ptr: u32,
    disk_ptr: u32,
    len_kernel: u32,
    len_disk: u32,
) -> i32 {
    // SAFETY: raw C ABI; the range is bounds-checked before any dereference.
    let kernel = if len_kernel == 0 {
        KERNEL_VBIN.to_vec()
    } else {
        match unsafe { copy_in_capped(kernel_ptr, len_kernel, MAX_KERNEL_IMAGE_BYTES) } {
            Ok(bytes) => bytes,
            Err(CopyInError::TooLarge) => {
                SESSION.with(|cell| *cell.borrow_mut() = None);
                let diag =
                    format!("kernel image: length {len_kernel} exceeds maximum {MAX_KERNEL_IMAGE_BYTES}");
                set_diag(&diag);
                return STATUS_ERROR;
            }
            Err(CopyInError::OutOfBounds) => {
                SESSION.with(|cell| *cell.borrow_mut() = None);
                set_diag("kernel image: pointer/length out of bounds");
                return STATUS_ERROR;
            }
        }
    };
    // SAFETY: same bounds-checked contract for the disk image.
    let disk = if len_disk == 0 {
        DISK_IMG.to_vec()
    } else {
        match unsafe { copy_in_capped(disk_ptr, len_disk, MAX_DISK_IMAGE_BYTES) } {
            Ok(bytes) => bytes,
            Err(CopyInError::TooLarge) => {
                SESSION.with(|cell| *cell.borrow_mut() = None);
                let diag =
                    format!("disk image: length {len_disk} exceeds maximum {MAX_DISK_IMAGE_BYTES}");
                set_diag(&diag);
                return STATUS_ERROR;
            }
            Err(CopyInError::OutOfBounds) => {
                SESSION.with(|cell| *cell.borrow_mut() = None);
                set_diag("disk image: pointer/length out of bounds");
                return STATUS_ERROR;
            }
        }
    };
    create_from(&kernel, &disk)
}

/// Runs up to `budget` machine steps and returns the status code (see the crate docs).
///
/// `budget == 0` is an observer: it returns the current status without touching the machine.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_step(budget: u32) -> i32 {
    with_session(|show| {
        let status = show.run_slice(budget);
        show.sync_transcript();
        status
    })
    .unwrap_or(STATUS_ERROR)
}

/// Pointer to the live framebuffer bytes (RGBA8, 640 × 480, row-major) in wasm linear memory.
///
/// The pointer is valid until the next `vshow_*` call; re-read `vshow_fb_ptr`/`vshow_fb_len` after
/// every step call. Returns 0 when there is no session.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_fb_ptr() -> u32 {
    with_session(|show| {
        show.machine
            .bus()
            .device_as::<Vram>(FB_BASE)
            .map_or(0, |vram| vram.pixels().as_ptr() as usize as u32)
    })
    .unwrap_or(0)
}

/// Framebuffer length in bytes (1,228,800 for 640 × 480 RGBA8), or 0 without a session.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_fb_len() -> u32 {
    with_session(|_| FB_SIZE).unwrap_or(0)
}

/// Pointer to the cumulative UART transcript bytes (the shell/app output).
#[unsafe(no_mangle)]
pub extern "C" fn vshow_transcript_ptr() -> u32 {
    let pointer = with_session(|show| {
        show.sync_transcript();
        show.transcript.as_ptr() as usize as u32
    });
    pointer.unwrap_or_else(|| DIAG.with(|diag| diag.borrow().as_ptr() as usize as u32))
}

/// Transcript length in bytes (0 before the first byte, or when boot failed without output).
#[unsafe(no_mangle)]
pub extern "C" fn vshow_transcript_len() -> u32 {
    let length = with_session(|show| {
        show.sync_transcript();
        u32::try_from(show.transcript.len()).unwrap_or(u32::MAX)
    });
    length.unwrap_or_else(|| {
        DIAG.with(|diag| u32::try_from(diag.borrow().len()).unwrap_or(u32::MAX))
    })
}

/// Enqueues one keyboard byte (the device drops it when the 256-byte queue is full).
///
/// Returns the queue length after the push, or [`STATUS_ERROR`] without a session.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_key(byte: u32) -> i32 {
    with_session(|show| {
        show.machine
            .bus_mut()
            .device_as_mut::<Keyboard>(KEYBOARD_BASE)
            .map_or(STATUS_ERROR, |keyboard| {
                keyboard.push(byte as u8);
                i32::try_from(keyboard.count()).unwrap_or(i32::MAX)
            })
    })
    .unwrap_or(STATUS_ERROR)
}

/// Instruction words fetched since `vshow_create` (a `u64`; JavaScript sees a BigInt).
#[unsafe(no_mangle)]
pub extern "C" fn vshow_instr_count() -> u64 {
    with_session(|show| show.machine.instr_count()).unwrap_or(0)
}

/// Session machine-step cap ([`MAX_STEPS`]; a `u64`, JavaScript BigInt). The page reads this
/// for its budget meter instead of duplicating the literal across the wasm boundary.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_max_steps() -> u64 {
    MAX_STEPS
}

/// Pointer to the formatted last-[`trace::TRACE_CAP`] trace lines (UTF-8, one line per step,
/// the same columns `vrun --trace` writes). Rebuilt on call; re-read the length after each call.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_trace_ptr() -> u32 {
    with_session(|show| {
        show.format_trace();
        show.trace_text.as_ptr() as usize as u32
    })
    .unwrap_or(0)
}

/// Trace text length in bytes (0 before the first step or without a session).
#[unsafe(no_mangle)]
pub extern "C" fn vshow_trace_len() -> u32 {
    with_session(|show| {
        show.format_trace();
        u32::try_from(show.trace_text.len()).unwrap_or(u32::MAX)
    })
    .unwrap_or(0)
}

/// Recreates the machine from the embedded images (fresh RAM, VRAM, disk and buffers).
#[unsafe(no_mangle)]
pub extern "C" fn vshow_reset() -> i32 {
    create_from(KERNEL_VBIN, DISK_IMG)
}

/// Drops the session and every buffer. Safe to call twice.
#[unsafe(no_mangle)]
pub extern "C" fn vshow_free() {
    SESSION.with(|cell| *cell.borrow_mut() = None);
    DIAG.with(|diag| diag.borrow_mut().clear());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_images_parse_and_boot() {
        assert_eq!(vshow_create(0, 0, 0, 0), STATUS_RUNNING);
        assert_eq!(vshow_fb_len(), FB_SIZE);
        assert_eq!(vshow_instr_count(), 0);
        assert_eq!(vshow_reset(), STATUS_RUNNING);
        assert_eq!(vshow_instr_count(), 0);
        vshow_free();
    }

    #[test]
    fn step_runs_the_machine_and_traces() {
        assert_eq!(vshow_create(0, 0, 0, 0), STATUS_RUNNING);
        let status = vshow_step(1);
        assert_eq!(status, STATUS_RUNNING);
        assert_eq!(vshow_instr_count(), 1);
        assert!(vshow_fb_ptr() != 0);
        assert!(vshow_trace_len() > 0);
        vshow_free();
    }

    #[test]
    fn a_bad_kernel_reports_a_diagnostic() {
        // The raw-pointer argument path is a wasm32 surface (u32 pointers); a host test would
        // truncate a 48-bit pointer, so drive the boot-failure path through the same internal
        // entry point `vshow_create` uses.
        let status = create_from(&[0u8; 16], DISK_IMG);
        assert_eq!(status, STATUS_ERROR);
        assert_eq!(vshow_fb_len(), 0);
        assert!(vshow_transcript_len() > 0);
        let diagnostic = DIAG.with(|diag| String::from_utf8(diag.borrow().clone()).unwrap());
        assert!(
            diagnostic.contains("kernel image"),
            "unexpected diagnostic: {diagnostic}"
        );
        vshow_free();
    }

    #[test]
    fn checked_range_validates_bounds() {
        // Generous cap for the pure bounds cases below.
        const CAP: usize = 4096;
        // Valid interior range and a range ending exactly at mem_len.
        assert_eq!(checked_range(16, 32, 1024, CAP), Some((16, 32)));
        assert_eq!(checked_range(992, 32, 1024, CAP), Some((992, 32)));
        // Null pointer with non-zero length.
        assert_eq!(checked_range(0, 1, 1024, CAP), None);
        // ptr+len overflow (near u32::MAX).
        assert_eq!(checked_range(u32::MAX - 8, 16, usize::MAX, CAP), None);
        assert_eq!(checked_range(u32::MAX, 1, usize::MAX, CAP), None);
        // Out-of-bounds end.
        assert_eq!(checked_range(1000, 32, 1024, CAP), None);
        assert_eq!(checked_range(1024, 1, 1024, CAP), None);
        // Cap boundary: len == max is allowed, len == max+1 is rejected even when the
        // range is well inside a huge memory; zero length stays allowed.
        assert_eq!(checked_range(16, 32, 1024, 32), Some((16, 32)));
        assert_eq!(checked_range(16, 33, 1024, 32), None);
        assert_eq!(checked_range(16, 33, usize::MAX, 32), None);
        assert_eq!(
            checked_range(16, (MAX_KERNEL_IMAGE_BYTES + 1) as u32, usize::MAX, MAX_KERNEL_IMAGE_BYTES),
            None
        );
        // Zero length preserves the existing behaviour at any ptr.
        assert_eq!(checked_range(0, 0, 0, CAP), Some((0, 0)));
        assert_eq!(checked_range(123, 0, 0, CAP), Some((123, 0)));
        assert_eq!(checked_range(123, 0, 0, 0), Some((123, 0)));
    }

    #[test]
    fn copy_in_capped_classifies_cap_before_bounds() {
        // Over-cap classifies as TooLarge before any bounds check (host mem_len is 0).
        assert_eq!(
            // SAFETY: over-cap is rejected before any dereference.
            unsafe {
                copy_in_capped(0, (MAX_DISK_IMAGE_BYTES + 1) as u32, MAX_DISK_IMAGE_BYTES)
            },
            Err(CopyInError::TooLarge)
        );
        // In-cap nonzero on host (mem_len 0) is OutOfBounds. Host-only premise: on wasm32
        // linear memory is non-empty, so this assert is skipped there.
        if cfg!(not(target_arch = "wasm32")) {
            assert_eq!(
                // SAFETY: bounds check fails closed on host before any dereference.
                unsafe { copy_in_capped(16, 8, MAX_DISK_IMAGE_BYTES) },
                Err(CopyInError::OutOfBounds)
            );
        }
        // Zero-len copies empty at any ptr.
        assert_eq!(
            // SAFETY: zero-len range never dereferences.
            unsafe { copy_in_capped(123, 0, MAX_DISK_IMAGE_BYTES) },
            Ok(Vec::new())
        );
    }

    #[test]
    fn step_without_a_session_is_an_error() {
        vshow_free();
        assert_eq!(vshow_step(1), STATUS_ERROR);
        assert_eq!(vshow_instr_count(), 0);
        // The cap export is session-independent: it must answer before any create.
        assert_eq!(vshow_max_steps(), MAX_STEPS);
        assert_eq!(vshow_key(u32::from(b'h')), STATUS_ERROR);
    }

    /// Assembles a tiny synthetic program into `.vbin` bytes via the public `vasm` API
    /// (`vasm::assemble(source, 0)` at base 0, then `Image::to_bytes()`), for use as the kernel
    /// argument to `create_from` with the embedded disk.
    fn synthetic_kernel(source: &str) -> Vec<u8> {
        vasm::assemble(source, 0)
            .expect("synthetic program assembles")
            .to_bytes()
    }

    /// Boots `source`, steps in `slice` chunks to `expected`, then pins the post-terminal no-op:
    /// a further step returns the same status without advancing the instruction count.
    fn assert_reaches_terminal(source: &str, slice: u32, expected: i32) {
        let kernel = synthetic_kernel(source);
        assert_eq!(create_from(&kernel, DISK_IMG), STATUS_RUNNING);
        let mut status = STATUS_RUNNING;
        while status == STATUS_RUNNING {
            status = vshow_step(slice);
        }
        assert_eq!(status, expected);
        let count = vshow_instr_count();
        assert_eq!(vshow_step(slice), expected);
        assert_eq!(vshow_instr_count(), count);
        vshow_free();
    }

    #[test]
    fn halt_nonzero_reports_status_2() {
        // `halt` reads `a0` (Cpu `exec_halt`); a non-zero `a0` is STATUS_HALTED_FAIL.
        assert_reaches_terminal("_start:\n    li a0, 7\n    halt\n", 16, STATUS_HALTED_FAIL);
    }

    #[test]
    fn unhandled_trap_reports_status_3() {
        // No handler installed (`mtvec == 0`), so `ebreak` is unhandled.
        assert_reaches_terminal("_start:\n    ebreak\n", 16, STATUS_UNHANDLED_TRAP);
    }

    #[test]
    fn deadlock_reports_status_4() {
        // Bare `wfi`: the timer was never enabled and `mie` bit 0 is clear, so nothing can wake it.
        assert_reaches_terminal("_start:\n    wfi\n", 16, STATUS_DEADLOCK);
    }

    // Runs 400M steps (`MAX_STEPS`) by design, so it cannot run in the debug suite: run it
    // explicitly as release evidence with
    // `cargo test --release -p vshow --lib tests::budget_exhaustion_reports_status_5 -- --ignored --exact --nocapture`.
    #[test]
    #[ignore = "runs 400M steps to STATUS_BUDGET; explicit release-profile evidence run only"]
    fn budget_exhaustion_reports_status_5() {
        assert_reaches_terminal("_start:\nloop:\n    j loop\n", 10_000_000, STATUS_BUDGET);
    }
}
