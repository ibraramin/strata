//! The run loop: deterministic stepping, timer ticks, WFI fast-forward, deadlock and budget.
//!
//! The runner owns the step loop (rather than `Machine::run_until`) because `MTIME` must advance
//! with every retired CPU instruction: the timer's level is sampled between instructions, which is
//! exactly where interrupts are taken. The budget still counts **machine steps** — one per
//! `Machine::step` call, including faulted fetches and WFI wake retires — matching the
//! `run_until` rule documented in `Cpu/README.md` (v1 semantics note 9).

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use vcpu::{Machine, State, StepResult, csr};
use vdev::{TIMER_BASE, Timer, UART_BASE, Uart};
use vgpu::{FB_BASE, GPU_BASE, Gpu, Vram};

use crate::gpu_mem::GpuMemory;

/// Default step budget for `vrun run` / `vrun test`.
pub const DEFAULT_MAX_STEPS: u64 = 10_000_000;

/// Configuration for one run.
#[derive(Clone, Debug)]
pub struct RunConfig {
    /// Maximum machine steps before the run fails with exit code 1.
    pub max_steps: u64,
    /// Optional instruction trace file (one line per step).
    pub trace: Option<PathBuf>,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            max_steps: DEFAULT_MAX_STEPS,
            trace: None,
        }
    }
}

/// Result of a run.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// Process exit code: 0 when the machine halted with status 0, else 1.
    pub exit_code: u8,
    /// Every UART TX byte, in order.
    pub transcript: Vec<u8>,
    /// Machine steps executed (the budget unit).
    pub steps: u64,
    /// Instruction words fetched during the run.
    pub fetched: u64,
    /// Human-readable failure description (stderr material).
    pub diagnostic: Option<String>,
}

fn step_tag(result: StepResult) -> &'static str {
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

/// Runs a booted machine until it halts, traps, deadlocks or exhausts the budget.
pub fn run(machine: &mut Machine, config: &RunConfig) -> Result<Outcome, String> {
    let mut trace = match &config.trace {
        Some(path) => Some(BufWriter::new(
            File::create(path).map_err(|error| format!("cannot create trace `{}`: {error}", path.display()))?,
        )),
        None => None,
    };
    let start_fetched = machine.instr_count();
    let mut steps: u64 = 0;
    let (exit_code, diagnostic) = loop {
        // Keep MTIME in step with retired instructions before sampling the line.
        let retired = machine.instr_count();
        if let Some(timer) = machine.bus_mut().device_as_mut::<Timer>(TIMER_BASE) {
            timer.set_retired(retired);
        }

        match machine.state() {
            State::Halted { status } => {
                let pc = machine.pc();
                let fetched = machine.instr_count() - start_fetched;
                break if status == 0 {
                    (0, None)
                } else {
                    (
                        1,
                        Some(format!(
                            "halted with status {status} ({status:#010x}) at pc {pc:#010x} \
after {steps} steps ({fetched} instructions fetched)"
                        )),
                    )
                };
            }
            State::UnhandledTrap { cause, mtval, pc } => {
                let fetched = machine.instr_count() - start_fetched;
                break (
                    1,
                    Some(format!(
                        "unhandled trap: cause {cause}, mtval {mtval:#010x}, pc {pc:#010x} \
after {steps} steps ({fetched} instructions fetched)"
                    )),
                );
            }
            State::Suspended => {
                if !machine.wake_condition() {
                    let retired = machine.instr_count();
                    let mie = machine.csr(csr::MIE).unwrap_or(0);
                    let timer_can_assert = machine
                        .bus()
                        .device_as::<Timer>(TIMER_BASE)
                        .is_some_and(Timer::can_assert);
                    if mie & 1 != 0 && timer_can_assert {
                        let moved = {
                            let Some(timer) = machine.bus_mut().device_as_mut::<Timer>(TIMER_BASE) else {
                                break (
                                    1,
                                    Some(String::from(
                                        "deadlock: suspended with the timer device missing",
                                    )),
                                );
                            };
                            timer.set_retired(retired);
                            timer.fast_forward_to_deadline()
                        };
                        if moved && machine.wake_condition() {
                            continue;
                        }
                    }
                    let pc = machine.pc();
                    break (
                        1,
                        Some(format!(
                            "deadlock: WFI suspended at pc {pc:#010x} after {steps} steps \
                             ({} instructions fetched) with no armed timer or input source that \
                             can wake it (ISA §8)",
                            machine.instr_count() - start_fetched
                        )),
                    );
                }
            }
            State::Running => {}
        }

        if steps >= config.max_steps {
            let pc = machine.pc();
            let fetched = machine.instr_count() - start_fetched;
            break (
                1,
                Some(format!(
                    "instruction budget exhausted after {steps} steps \
({fetched} instructions fetched) at pc {pc:#010x}"
                )),
            );
        }

        let pc = machine.pc();
        // Only read the word for the trace: `--trace` is an observer, and the fetch must not
        // perturb a future side-effecting device region.
        let word = if trace.is_some() {
            machine.bus_mut().fetch32(pc).ok()
        } else {
            None
        };
        let result = machine.step();
        steps += 1;
        // A SUBMIT is synchronous (MEMORY-MAP §3): the GPU drains the ring right after the CPU
        // step that wrote it, before the next instruction retires. Spark work never advances MTIME.
        drain_gpu(machine)?;
        if let Some(writer) = trace.as_mut() {
            let next = machine.pc();
            let word_text = match word {
                Some(word) => format!("{word:#010x}"),
                None => String::from("----------"),
            };
            writeln!(
                writer,
                "{steps:>10} {pc:#010x} {word_text} -> {next:#010x} {}",
                step_tag(result)
            )
            .map_err(|error| format!("cannot write trace: {error}"))?;
        }
    };
    if let Some(mut writer) = trace {
        writer
            .flush()
            .map_err(|error| format!("cannot flush trace: {error}"))?;
    }
    let transcript = machine
        .bus_mut()
        .device_as_mut::<Uart>(UART_BASE)
        .map(Uart::take_transcript)
        .unwrap_or_default();
    Ok(Outcome {
        exit_code,
        transcript,
        steps,
        fetched: machine.instr_count() - start_fetched,
        diagnostic,
    })
}

/// Executes a pending GPU submit, if the CPU wrote `SUBMIT` on the step just taken.
///
/// The framebuffer and the GPU are two device regions (MEMORY-MAP §1), and SPRITE reads RAM, so
/// the drain borrows RAM plus both regions through `Bus::split_mut` and hands the GPU one
/// composed memory view. A machine booted without those devices (unit tests) is a no-op.
fn drain_gpu(machine: &mut Machine) -> Result<(), String> {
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
