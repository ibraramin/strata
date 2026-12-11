//! Host-side V-lang compile + halt-mode run harness (P3 Stage-1 timeboxed spike).
//!
//! The Rust `vlang` compiler is linked into this same wasm module and runs on the host side
//! of the wasm boundary (in the browser/Node host, via the raw C ABI below). The compiled
//! halt-mode image (`rt0-halt.s` + `mem.s` + program asm) is booted on the emulated vCPU via
//! [`vmachine::boot`] with NO kernel image loaded. This is NOT compiling or running "inside
//! V-OS": no shell, syscalls, or disk filesystem are involved; `vmachine::boot` merely maps
//! the devices (including an empty disk) and loads the image at its load address.
//!
//! Status codes here are a DISTINCT namespace from the `vshow_step` statuses in the crate
//! root — the `vshow STATUS_*` meanings (1 = halted ok, 3 = trap, ...) do not apply:
//!
//! | Code | Constant | Meaning |
//! |---|---|---|
//! | `0` | [`COMPILE_OK`] | ran and halted with status 0 |
//! | `1` | [`COMPILE_FRONTEND_ERROR`] | V-lang frontend/backend diagnostics (see diag buffer) |
//! | `2` | [`COMPILE_ASM_ERROR`] | `vasm` assembly diagnostics (see diag buffer) |
//! | `3` | [`COMPILE_HALTED_NONZERO`] | ran and halted with a non-zero status |
//! | `4` | [`COMPILE_TRAP`] | unhandled trap |
//! | `5` | [`COMPILE_BUDGET`] | step budget exhausted |
//! | `6` | [`COMPILE_DEADLOCK`] | WFI with no wake source |
//! | `7` | [`COMPILE_INVALID_INPUT`] | non-UTF-8, oversized or out-of-bounds source passed to `vcompile_run` |
//! | `-1` | [`COMPILE_INTERNAL`] | boot/GPU-drain/internal failure (see diag buffer) |
//!
//! Empty source is not special-cased: it goes through the pipeline and fails the frontend
//! entry check (status [`COMPILE_FRONTEND_ERROR`]).

use std::cell::{Cell, RefCell};

use vcpu::State;
use vdev::{UART_BASE, Uart};
use vlang::sema::{Options, Rt0};
use vlang::{Severity, SourceProvider, SourceText, analyze};
use vmachine::{Budget, StepOutcome, step_once};

/// The `halt` runtime prelude (`Language/runtime/rt0-halt.s`): `_start` → `main` → `halt`.
const RUNTIME_HALT: &str = include_str!("../../../Language/runtime/rt0-halt.s");
/// The memory/string runtime primitives (`__memcpy`, `__memset`, `__strlen`, `__streq`).
const RUNTIME_MEM: &str = include_str!("../../../Language/runtime/mem.s");

/// Maximum V-lang source size accepted by `vcompile_run` (and the internal pipeline).
pub(crate) const MAX_SOURCE_BYTES: usize = 64 * 1024;
/// Default step budget for `vcompile_run` / [`compile_and_run`].
pub(crate) const MAX_COMPILE_STEPS: u64 = 10_000_000;

/// Ran and halted with status 0.
pub(crate) const COMPILE_OK: i32 = 0;
/// V-lang frontend/backend error diagnostics.
pub(crate) const COMPILE_FRONTEND_ERROR: i32 = 1;
/// `vasm` assembly error diagnostics.
pub(crate) const COMPILE_ASM_ERROR: i32 = 2;
/// Ran and halted with a non-zero status.
pub(crate) const COMPILE_HALTED_NONZERO: i32 = 3;
/// Unhandled trap.
pub(crate) const COMPILE_TRAP: i32 = 4;
/// Step budget exhausted.
pub(crate) const COMPILE_BUDGET: i32 = 5;
/// WFI with no wake source (deadlock).
pub(crate) const COMPILE_DEADLOCK: i32 = 6;
/// Non-UTF-8, oversized or out-of-bounds source passed to `vcompile_run`.
pub(crate) const COMPILE_INVALID_INPUT: i32 = 7;
/// Boot/GPU-drain/internal failure.
pub(crate) const COMPILE_INTERNAL: i32 = -1;

thread_local! {
    /// Last-run diagnostics (UTF-8 text, empty on success).
    static COMPILE_DIAG: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Last-run combined assembly text (preludes + program asm; empty before the backend stage).
    static COMPILE_ASM: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Last-run UART transcript bytes.
    static COMPILE_TRANSCRIPT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Last-run status code (this module's namespace).
    static COMPILE_STATUS: Cell<i32> = const { Cell::new(COMPILE_INTERNAL) };
    /// Last-run retired instruction count.
    static COMPILE_INSTR_COUNT: Cell<u64> = const { Cell::new(0) };
}

/// The result of one compile-and-run invocation.
pub(crate) struct Outcome {
    /// Status in this module's namespace (see the module docs).
    pub status: i32,
    /// Rendered diagnostics (empty on success).
    pub diag: String,
    /// Combined assembly text, stored even when assembly itself fails.
    pub asm: String,
    /// UART transcript bytes produced by the run (empty when the program never ran).
    pub transcript: Vec<u8>,
    /// Retired instructions.
    pub instr_count: u64,
}

/// Import resolver that rejects every import (the snippet is a single source file).
struct NoImports;

impl SourceProvider for NoImports {
    fn load(&mut self, _from_path: &str, import: &str) -> Result<SourceText, String> {
        Err(format!("cannot resolve import `{import}`"))
    }
}

/// `.include` resolver that rejects every include.
struct RejectIncludes;

impl vasm::IncludeResolver for RejectIncludes {
    fn resolve(
        &mut self,
        requested: &str,
        _from: &str,
    ) -> Result<vasm::IncludeFile, String> {
        Err(format!(
            "cannot resolve `.include \"{requested}\"`: includes are not supported"
        ))
    }
}

/// Compiles `source` in halt mode and runs it with the default [`MAX_COMPILE_STEPS`] budget.
pub(crate) fn compile_and_run(source: &str) -> Outcome {
    compile_and_run_with_budget(source, MAX_COMPILE_STEPS)
}

/// Compiles `source` in halt mode (single file `snippet.vl`, no imports/includes) and runs
/// the assembled image for at most `budget` machine steps.
pub(crate) fn compile_and_run_with_budget(source: &str, budget: u64) -> Outcome {
    let empty = |status: i32, diag: String, asm: String| Outcome {
        status,
        diag,
        asm,
        transcript: Vec::new(),
        instr_count: 0,
    };

    if source.len() > MAX_SOURCE_BYTES {
        return empty(
            COMPILE_INVALID_INPUT,
            format!(
                "source too large: {} bytes (max {MAX_SOURCE_BYTES})\n",
                source.len()
            ),
            String::new(),
        );
    }

    let root = SourceText::new("snippet.vl", source.to_string());
    let mut provider = NoImports;
    let frontend = analyze(vec![root], &mut provider, &Options { rt0: Rt0::Halt });

    let mut diag = String::new();
    let mut has_error = false;
    for diagnostic in &frontend.diagnostics {
        if diagnostic.severity == Severity::Error {
            has_error = true;
            diag.push_str(&frontend.sources.render(diagnostic));
            diag.push('\n');
        }
    }
    if has_error {
        return empty(COMPILE_FRONTEND_ERROR, diag, String::new());
    }
    if frontend.checked.entry.is_none() {
        return empty(
            COMPILE_FRONTEND_ERROR,
            String::from(
                "snippet.vl: no #[entry] function (halt mode requires #[entry] fn main)\n",
            ),
            String::new(),
        );
    }

    let compiled = match vlang::backend::compile(&frontend.unit, &frontend.checked) {
        Ok(compiled) => compiled,
        Err(diagnostics) => {
            let mut diag = String::new();
            for diagnostic in &diagnostics {
                diag.push_str(&frontend.sources.render(diagnostic));
                diag.push('\n');
            }
            return empty(COMPILE_FRONTEND_ERROR, diag, String::new());
        }
    };

    let asm_text = format!("{RUNTIME_HALT}\n{RUNTIME_MEM}\n{}", compiled.asm);

    let mut resolver = RejectIncludes;
    let image = match vasm::assemble_named("snippet.vl", &asm_text, 0, &mut resolver) {
        Ok(image) => image,
        Err(diagnostics) => {
            let mut diag = String::new();
            for diagnostic in &diagnostics {
                diag.push_str(&diagnostic.render());
                diag.push('\n');
            }
            return empty(COMPILE_ASM_ERROR, diag, asm_text);
        }
    };

    let mut machine = match vmachine::boot(&image, vdev::TICK_INSTRS_DEFAULT, &[], &[]) {
        Ok(machine) => machine,
        Err(message) => return empty(COMPILE_INTERNAL, format!("{message}\n"), asm_text),
    };

    let mut status = COMPILE_BUDGET;
    let mut diag = String::new();
    for _ in 0..budget {
        match step_once(&mut machine, false, Budget::Available) {
            StepOutcome::Stepped(_) => {}
            StepOutcome::Halted { status: 0 } => {
                status = COMPILE_OK;
                break;
            }
            StepOutcome::Halted { .. } => {
                status = COMPILE_HALTED_NONZERO;
                break;
            }
            StepOutcome::UnhandledTrap { .. } => {
                status = COMPILE_TRAP;
                break;
            }
            StepOutcome::Deadlock(_) => {
                status = COMPILE_DEADLOCK;
                break;
            }
            StepOutcome::BudgetExhausted | StepOutcome::SliceExhausted => {
                status = COMPILE_BUDGET;
                break;
            }
            StepOutcome::GpuDrainError { message, .. } => {
                diag = format!("{message}\n");
                status = COMPILE_INTERNAL;
                break;
            }
        }
    }

    // Budget-boundary probe: `step_once` checks the machine state before its budget
    // decision, so a HALT/trap retiring on the very last counted step is only observed
    // by a further call the budget no longer allows. Probe once after exhaustion so
    // that run is reported by its terminal outcome, not as a budget exhaustion.
    if status == COMPILE_BUDGET {
        status = match machine.state() {
            State::Halted { status: 0 } => COMPILE_OK,
            State::Halted { .. } => COMPILE_HALTED_NONZERO,
            State::UnhandledTrap { .. } => COMPILE_TRAP,
            _ => COMPILE_BUDGET,
        };
    }

    let transcript = machine
        .bus()
        .device_as::<Uart>(UART_BASE)
        .map_or_else(Vec::new, |uart| uart.transcript().to_vec());
    Outcome {
        status,
        diag,
        asm: asm_text,
        transcript,
        instr_count: machine.instr_count(),
    }
}

/// Stores an outcome into the thread-local buffers the `vcompile_*` getters read.
fn store(outcome: &Outcome) {
    COMPILE_STATUS.with(|cell| cell.set(outcome.status));
    COMPILE_INSTR_COUNT.with(|cell| cell.set(outcome.instr_count));
    COMPILE_DIAG.with(|diag| {
        let mut diag = diag.borrow_mut();
        diag.clear();
        diag.extend_from_slice(outcome.diag.as_bytes());
    });
    COMPILE_ASM.with(|asm| {
        let mut asm = asm.borrow_mut();
        asm.clear();
        asm.extend_from_slice(outcome.asm.as_bytes());
    });
    COMPILE_TRANSCRIPT.with(|transcript| {
        *transcript.borrow_mut() = outcome.transcript.clone();
    });
}

/// Compiles and runs V-lang source in halt mode; returns this module's status code.
///
/// # Safety
///
/// The JavaScript caller must pass a pointer/length pair valid in the module's current
/// linear memory for the duration of the call. Sources over [`MAX_SOURCE_BYTES`], with
/// non-UTF-8 bytes, or with an out-of-bounds pointer/length return
/// [`COMPILE_INVALID_INPUT`] (7) without running the pipeline.
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_run(src_ptr: u32, src_len: u32) -> i32 {
    if src_len as usize > MAX_SOURCE_BYTES {
        let outcome = Outcome {
            status: COMPILE_INVALID_INPUT,
            diag: format!(
                "source too large: {src_len} bytes (max {MAX_SOURCE_BYTES})\n"
            ),
            asm: String::new(),
            transcript: Vec::new(),
            instr_count: 0,
        };
        store(&outcome);
        return outcome.status;
    }
    // SAFETY: raw C ABI; the range is bounds-checked before any dereference.
    let bytes = match unsafe { super::copy_in_capped(src_ptr, src_len, MAX_SOURCE_BYTES) } {
        Ok(bytes) => bytes,
        Err(err) => {
            // TooLarge is unreachable while the `MAX_SOURCE_BYTES` pre-check at the top of
            // `vcompile_run` exists; kept explicit.
            let diag = match err {
                super::CopyInError::TooLarge => {
                    format!("source too large: {src_len} bytes (max {MAX_SOURCE_BYTES})\n")
                }
                super::CopyInError::OutOfBounds => {
                    format!("source pointer/length out of bounds: ptr {src_ptr} len {src_len}\n")
                }
            };
            let outcome = Outcome {
                status: COMPILE_INVALID_INPUT,
                diag,
                asm: String::new(),
                transcript: Vec::new(),
                instr_count: 0,
            };
            store(&outcome);
            return outcome.status;
        }
    };
    let source = match core::str::from_utf8(&bytes) {
        Ok(source) => source.to_owned(),
        Err(_) => {
            let outcome = Outcome {
                status: COMPILE_INVALID_INPUT,
                diag: String::from("source is not valid UTF-8\n"),
                asm: String::new(),
                transcript: Vec::new(),
                instr_count: 0,
            };
            store(&outcome);
            return outcome.status;
        }
    };
    let outcome = compile_and_run(&source);
    let status = outcome.status;
    store(&outcome);
    status
}

/// Status of the last `vcompile_run` (this module's namespace; see the module docs).
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_status() -> i32 {
    COMPILE_STATUS.with(Cell::get)
}

/// Pointer to the last run's diagnostic bytes (valid until the next `vcompile_run`).
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_diag_ptr() -> u32 {
    COMPILE_DIAG.with(|diag| diag.borrow().as_ptr() as usize as u32)
}

/// Diagnostic length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_diag_len() -> u32 {
    COMPILE_DIAG
        .with(|diag| u32::try_from(diag.borrow().len()).unwrap_or(u32::MAX))
}

/// Pointer to the last run's combined assembly bytes (valid until the next `vcompile_run`).
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_asm_ptr() -> u32 {
    COMPILE_ASM.with(|asm| asm.borrow().as_ptr() as usize as u32)
}

/// Assembly length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_asm_len() -> u32 {
    COMPILE_ASM.with(|asm| u32::try_from(asm.borrow().len()).unwrap_or(u32::MAX))
}

/// Pointer to the last run's UART transcript bytes (valid until the next `vcompile_run`).
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_transcript_ptr() -> u32 {
    COMPILE_TRANSCRIPT.with(|transcript| transcript.borrow().as_ptr() as usize as u32)
}

/// Transcript length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_transcript_len() -> u32 {
    COMPILE_TRANSCRIPT
        .with(|transcript| u32::try_from(transcript.borrow().len()).unwrap_or(u32::MAX))
}

/// Retired instructions of the last run.
#[unsafe(no_mangle)]
pub extern "C" fn vcompile_instr_count() -> u64 {
    COMPILE_INSTR_COUNT.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints `fib(10)=55\n` over the UART (same `mmio_write8` pattern as `examples/fib.vl`).
    const PRESET: &str = r##"
const UART_TX: u32 = 0x701000;

fn putc(c: u8) {
    mmio_write8(UART_TX, c);
}

fn puts(s: *u8) {
    var i: u32 = 0;
    while s[i] != 0 {
        putc(s[i]);
        i += 1;
    }
}

fn putu(n: i32) {
    if n >= 10 {
        putu(n / 10);
    }
    putc((n % 10 + 48) as u8);
}

#[entry]
fn main() -> i32 {
    var a: i32 = 0;
    var b: i32 = 1;
    for i in 0..10 {
        let next: i32 = a + b;
        a = b;
        b = next;
    }
    puts("fib(10)=");
    putu(a);
    putc('\n');
    return 0;
}
"##;

    const TYPE_ERROR: &str = "#[entry]\nfn main() -> i32 { return \"x\"; }\n";

    const IMPORT_SNIPPET: &str =
        "import \"nope.vl\";\n#[entry]\nfn main() -> i32 { return 0; }\n";

    const INFINITE_LOOP: &str = "#[entry]\nfn main() -> i32 {\n    var x: i32 = 0;\n    while x == 0 { }\n    return 0;\n}\n";

    const TRAP_SNIPPET: &str =
        "#[entry]\nfn main() -> i32 { unreachable(); return 0; }\n";

    #[test]
    fn preset_runs_ok_deterministically() {
        let first = compile_and_run(PRESET);
        assert_eq!(first.status, COMPILE_OK, "diag: {}", first.diag);
        assert_eq!(first.transcript, b"fib(10)=55\n");
        assert!(first.asm.contains("_start:"), "asm missing _start:\n{}", first.asm);
        assert!(first.asm.contains("call main"), "asm missing `call main`");
        assert!(first.instr_count > 0);

        let second = compile_and_run(PRESET);
        assert_eq!(second.status, first.status);
        assert_eq!(second.diag, first.diag);
        assert_eq!(second.asm, first.asm);
        assert_eq!(second.transcript, first.transcript);
        assert_eq!(second.instr_count, first.instr_count);
    }

    #[test]
    fn type_error_is_frontend_error() {
        let outcome = compile_and_run(TYPE_ERROR);
        assert_eq!(outcome.status, COMPILE_FRONTEND_ERROR);
        assert!(
            outcome.diag.contains("snippet.vl:"),
            "unexpected diag: {}",
            outcome.diag
        );
        assert!(outcome.transcript.is_empty());
    }

    #[test]
    fn import_is_frontend_error() {
        let outcome = compile_and_run(IMPORT_SNIPPET);
        assert_eq!(outcome.status, COMPILE_FRONTEND_ERROR);
        assert!(
            outcome.diag.contains("cannot resolve") && outcome.diag.contains("nope"),
            "unexpected diag: {}",
            outcome.diag
        );
    }

    #[test]
    fn infinite_loop_exhausts_budget() {
        let outcome = compile_and_run_with_budget(INFINITE_LOOP, 100_000);
        assert_eq!(outcome.status, COMPILE_BUDGET, "diag: {}", outcome.diag);
        // The budget counts `step_once` calls; every call taken by this snippet
        // fetches and retires exactly one instruction (no trap/interrupt/WFI-wake
        // step without a fetch), so the fetched count equals the budget exactly.
        assert_eq!(outcome.instr_count, 100_000);
    }

    #[test]
    fn unreachable_traps() {
        let outcome = compile_and_run(TRAP_SNIPPET);
        assert_eq!(outcome.status, COMPILE_TRAP, "diag: {}", outcome.diag);
    }

    #[test]
    fn halted_nonzero_keeps_transcript() {
        // PRESET variant whose `main` returns 1 instead of 0.
        let source = PRESET.replace("return 0;", "return 1;");
        assert_ne!(source, PRESET);
        let outcome = compile_and_run(&source);
        assert_eq!(
            outcome.status, COMPILE_HALTED_NONZERO,
            "diag: {}",
            outcome.diag
        );
        assert_eq!(outcome.transcript, b"fib(10)=55\n");
    }

    #[test]
    fn halt_on_last_budgeted_step_is_ok_not_budget() {
        // PRESET fetches exactly 1192 instructions (pinned here and in compile-smoke;
        // the preset determinism test asserts only > 0): the HALT retires on the
        // 1192nd `step_once` call, whose
        // state check ran before that step. The post-loop probe must therefore report
        // COMPILE_OK at exactly 1192, and COMPILE_BUDGET one step earlier.
        let at_boundary = compile_and_run_with_budget(PRESET, 1192);
        assert_eq!(at_boundary.status, COMPILE_OK, "diag: {}", at_boundary.diag);
        assert_eq!(at_boundary.instr_count, 1192);
        assert_eq!(at_boundary.transcript, b"fib(10)=55\n");

        let below_boundary = compile_and_run_with_budget(PRESET, 1191);
        assert_eq!(below_boundary.status, COMPILE_BUDGET);
        assert_eq!(below_boundary.instr_count, 1191);
    }
}
