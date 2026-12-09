//! S4b execution suite: every `tests/exec/*.vl` program (repo root) is compiled, assembled with the runtime
//! preludes (`rt0-halt.s` + `mem.s`), booted on `vcpu` + `vdev`, and checked against its companion
//! `<name>.out` (exact UART transcript) and `<name>.exit` (HALT status) — the same data convention
//! as the S2 `.s` conformance corpus.
//!
//! The harness owns the two filesystem reads (sources and expectations); the compiler library itself
//! stays host-I/O-free. `base_slot.vl` is built at the app slot base `0x0015_0000` to pin `--base`
//! biasing for aggregate addresses; every other program is built at base 0.
//!
//! There is no GPU in this session, so transcript + exit status are the observable state.

use std::fs;
use std::path::{Path, PathBuf};

use vcpu::{Bus, Machine, State};
use vdev::{TIMER_BASE, TIMER_SIZE, UART_BASE, UART_SIZE, Timer, Uart};
use vlang::backend::{compile, Compiled};
use vlang::{analyze, sema, SourceProvider, SourceText};

/// Runtime preludes prepended by `vrun lang build` (ABI §4).
const RUNTIME: &str = include_str!("../../../Language/runtime/rt0-halt.s");
const RUNTIME_MEM: &str = include_str!("../../../Language/runtime/mem.s");
/// Step budget: every fixture is far below this (largest is the recursive fib example).
const STEP_BUDGET: u64 = 2_000_000;
/// App slot base used by the `base_slot` fixture (`0x0010_0000 + 5·0x1_0000`).
const SLOT_BASE: u32 = 0x0015_0000;

struct NoImports;

impl SourceProvider for NoImports {
    fn load(&mut self, _from: &str, _import: &str) -> Result<SourceText, String> {
        Err("exec fixtures are single-file programs".to_string())
    }
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/exec")
}

fn base_for(name: &str) -> u32 {
    if name == "base_slot" {
        SLOT_BASE
    } else {
        0
    }
}

fn compile_source(name: &str, source: &str) -> Compiled {
    let root = SourceText::new(name.to_string(), source);
    let out = analyze(vec![root], &mut NoImports, &sema::Options::default());
    if !out.diagnostics.is_empty() {
        let rendered = out
            .diagnostics
            .iter()
            .map(|diagnostic| out.sources.render(diagnostic))
            .collect::<Vec<_>>()
            .join("\n");
        panic!("{name}: frontend diagnostics:\n{rendered}");
    }
    compile(&out.unit, &out.checked)
        .unwrap_or_else(|diagnostics| panic!("{name}: backend diagnostics:\n{diagnostics:?}"))
}

/// Assembles `runtime + mem + program` at `base` and boots the machine `vrun run` builds.
fn boot_at(compiled: &Compiled, base: u32) -> Machine {
    let source = format!("{RUNTIME}\n{RUNTIME_MEM}\n{}", compiled.asm);
    let image = vasm::assemble(&source, base).unwrap_or_else(|diagnostics| {
        let rendered = diagnostics
            .iter()
            .map(vasm::Diagnostic::render)
            .collect::<Vec<_>>()
            .join("\n");
        panic!("assembly failed:\n{rendered}");
    });

    let mut bus = Bus::new();
    bus.map(TIMER_BASE, TIMER_SIZE, Timer::new())
        .unwrap_or_else(|error| panic!("cannot map the timer: {error:?}"));
    bus.map(UART_BASE, UART_SIZE, Uart::new())
        .unwrap_or_else(|error| panic!("cannot map the UART: {error:?}"));

    let mut machine = Machine::new(bus);
    let copied = machine
        .bus_mut()
        .ram_mut()
        .load(image.load_addr, &image.payload);
    assert!(
        copied,
        "payload of {} bytes does not fit at {:#010x}",
        image.payload.len(),
        image.load_addr
    );
    machine.set_pc(image.entry);
    machine.set_gpr(2, image.stack_top);
    machine.set_gpr(4, 0);
    machine
}

fn run_until_halt(machine: &mut Machine) -> (u32, Vec<u8>) {
    let mut steps: u64 = 0;
    loop {
        match machine.state() {
            State::Halted { status } => {
                let transcript = machine
                    .bus_mut()
                    .device_as_mut::<Uart>(UART_BASE)
                    .expect("UART is mapped")
                    .take_transcript();
                return (status, transcript);
            }
            State::UnhandledTrap { cause, mtval, pc } => panic!(
                "unhandled trap: cause {cause}, mtval {mtval:#010x}, pc {pc:#010x} after {steps} steps"
            ),
            State::Suspended => panic!(
                "unexpected WFI suspend at pc {:#010x} after {steps} steps",
                machine.pc()
            ),
            State::Running => {}
        }
        assert!(
            steps < STEP_BUDGET,
            "step budget exhausted after {steps} steps at pc {:#010x}",
            machine.pc()
        );
        machine.step();
        steps += 1;
    }
}

fn run_source(name: &str, source: &str, base: u32) -> (u32, Vec<u8>) {
    let compiled = compile_source(name, source);
    let mut machine = boot_at(&compiled, base);
    run_until_halt(&mut machine)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn fixture_names() -> Vec<String> {
    let dir = fixture_dir();
    let mut names = fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "vl"))
        .filter_map(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>();
    names.sort();
    names
}

#[test]
fn exec_suite() {
    let names = fixture_names();
    assert!(
        names.len() >= 20,
        "the S4b exec suite needs at least 20 programs, found {} ({names:?})",
        names.len()
    );

    let dir = fixture_dir();
    let mut failures = Vec::new();
    for name in &names {
        let source = fs::read_to_string(dir.join(format!("{name}.vl")))
            .unwrap_or_else(|error| panic!("{name}: cannot read the source: {error}"));
        let expected_transcript = fs::read(dir.join(format!("{name}.out")))
            .unwrap_or_else(|error| panic!("{name}: cannot read `{name}.out`: {error}"));
        let expected_status = fs::read_to_string(dir.join(format!("{name}.exit")))
            .unwrap_or_else(|error| panic!("{name}: cannot read `{name}.exit`: {error}"))
            .trim()
            .parse::<u32>()
            .unwrap_or_else(|error| panic!("{name}: `{name}.exit` is not a status: {error}"));

        let base = base_for(name);
        let (status, transcript) = run_source(name, &source, base);
        if transcript != expected_transcript {
            failures.push(format!(
                "{name} (base {base:#010x}): transcript mismatch\n  expected: {:?}\n  actual:   {:?}",
                String::from_utf8_lossy(&expected_transcript),
                String::from_utf8_lossy(&transcript),
            ));
            continue;
        }
        if status != expected_status {
            failures.push(format!(
                "{name} (base {base:#010x}): expected HALT status {expected_status}, got {status}"
            ));
            continue;
        }
        println!("PASS {name} (base {base:#010x}, {status})");
    }

    assert!(
        failures.is_empty(),
        "{} of {} fixtures failed:\n{}",
        failures.len(),
        names.len(),
        failures.join("\n")
    );
}

#[test]
fn example_fib_prints_the_expected_transcript() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/fib.vl");
    let source = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let (status, transcript) = run_source("fib.vl", &source, 0);
    assert_eq!(status, 0);
    assert_eq!(transcript, b"fib(10) = 55\nrec(10) = 55\n");
}

#[test]
fn aggregate_codegen_is_deterministic() {
    let path = fixture_dir().join("struct_copy.vl");
    let source = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let first = compile_source("struct_copy.vl", &source);
    let second = compile_source("struct_copy.vl", &source);
    assert_eq!(first.ir, second.ir, "aggregate IR must be byte-identical across runs");
    assert_eq!(first.asm, second.asm, "aggregate asm must be byte-identical across runs");
    assert_eq!(fnv1a(first.asm.as_bytes()), fnv1a(second.asm.as_bytes()));
    assert!(first.asm.contains("call __memcpy"), "fixture must exercise aggregate copies");
    // Cross-process/regression pin: the aggregate codegen output is byte-stable. If this changes,
    // the change is deliberate — regenerate the constant with the observed value.
    // (Re-pinned for two-class allocation: temps live across `__memcpy` calls now take
    // callee-saved `s` registers instead of spill slots. Value observed identically in two
    // independent test processes.)
    assert_eq!(
        fnv1a(first.asm.as_bytes()),
        0xdfb0_ebb6_8398_9b6d,
        "aggregate asm changed; regenerate this pin deliberately"
    );
}
