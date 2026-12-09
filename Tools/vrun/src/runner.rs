//! The native run wrapper around the shared `vmachine` step core.
//!
//! Machine construction, timer sync, state handling, WFI fast-forward, observational fetch,
//! stepping and the GPU drain all live in `vmachine` (shared with `vshow`). What stays here
//! is the `vrun` policy: the `--max-instr` budget, `--trace`-gated fetch and trace-file
//! formatting, the exact diagnostic strings and exit-code mapping, and transcript extraction.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use vcpu::Machine;
use vdev::{UART_BASE, Uart};
use vmachine::{Budget, DeadlockKind, StepOutcome, step_once, step_tag};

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
        let budget = if steps >= config.max_steps {
            Budget::SessionExhausted
        } else {
            Budget::Available
        };
        // `--trace` is an observer: only then does the shared core read the fetch word.
        match step_once(machine, trace.is_some(), budget) {
            StepOutcome::Halted { status } => {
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
            StepOutcome::UnhandledTrap { cause, mtval, pc } => {
                let fetched = machine.instr_count() - start_fetched;
                break (
                    1,
                    Some(format!(
                        "unhandled trap: cause {cause}, mtval {mtval:#010x}, pc {pc:#010x} \
                         after {steps} steps ({fetched} instructions fetched)"
                    )),
                );
            }
            StepOutcome::Deadlock(DeadlockKind::TimerMissing) => {
                break (
                    1,
                    Some(String::from(
                        "deadlock: suspended with the timer device missing",
                    )),
                );
            }
            StepOutcome::Deadlock(DeadlockKind::Suspended) => {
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
            StepOutcome::BudgetExhausted => {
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
            // `vrun` never asks for a slice budget.
            StepOutcome::SliceExhausted => unreachable!("vrun passes no slice budget"),
            StepOutcome::GpuDrainError { message, .. } => {
                // The original `drain_gpu(machine)?`: abort the run with the drain message.
                return Err(message);
            }
            StepOutcome::Stepped(record) => {
                steps += 1;
                if let Some(writer) = trace.as_mut() {
                    let word_text = match record.word {
                        Some(word) => format!("{word:#010x}"),
                        None => String::from("----------"),
                    };
                    writeln!(
                        writer,
                        "{steps:>10} {:#010x} {word_text} -> {:#010x} {}",
                        record.pc,
                        record.next,
                        step_tag(record.result),
                    )
                    .map_err(|error| format!("cannot write trace: {error}"))?;
                }
            }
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
