//! S4a/S4b backend integration tests: golden IR/asm, determinism, ABI, execution and aggregate
//! lowering.
//!
//! Every execution test assembles the compiled program together with the runtime preludes
//! (`Language/runtime/rt0-halt.s` + `Language/runtime/mem.s`) on `vcpu` + `vdev` (mirroring
//! `Tools/vrun/src/loader.rs::boot` and the `runner.rs` step loop) and asserts the HALT status and
//! the UART transcript. No host I/O, clocks or threads are involved.
//!
//! Goldens live in `tests/backend/` and are generated from the current compiler output; the
//! ignored `golden_updater` test prints the current asm/IR so they can be refreshed deliberately.

use vcpu::{Bus, Machine, State};
use vdev::{TIMER_BASE, TIMER_SIZE, UART_BASE, UART_SIZE, Timer, Uart};
use vlang::backend::{compile, Compiled};
use vlang::{analyze, sema, Diagnostic, SourceProvider, SourceText};

/// Halt runtime prelude plus the S4b memory primitives, prepended by `vrun lang build` (ABI §4).
const RUNTIME: &str = include_str!("../../../Language/runtime/rt0-halt.s");
const RUNTIME_MEM: &str = include_str!("../../../Language/runtime/mem.s");
/// Step budget for one test program; every fixture is far below this.
const STEP_BUDGET: u64 = 200_000;

const CORE_SOURCE: &str = include_str!("backend/core.vl");
const CORE_ASM: &str = include_str!("backend/core.asm");
const CORE_IR: &str = include_str!("backend/core.ir");

struct NoImports;

impl SourceProvider for NoImports {
    fn load(&mut self, _from: &str, _import: &str) -> Result<SourceText, String> {
        Err("these tests do not use imports".to_string())
    }
}

/// Analyzes one root file, requiring a clean frontend, then runs the backend.
fn compile_source(source: &str) -> Result<Compiled, Vec<Diagnostic>> {
    let root = SourceText::new("main.vl", source);
    let out = analyze(vec![root], &mut NoImports, &sema::Options::default());
    if !out.diagnostics.is_empty() {
        let rendered = out
            .diagnostics
            .iter()
            .map(|diagnostic| out.sources.render(diagnostic))
            .collect::<Vec<_>>()
            .join("\n");
        panic!("frontend diagnostics:\n{rendered}");
    }
    compile(&out.unit, &out.checked)
}

/// Assembles `runtime + mem + program` at `base` and boots the same machine `vrun run` builds.
fn boot_at(compiled: &Compiled, base: u32) -> Machine {
    let source = format!("{RUNTIME}\n{RUNTIME_MEM}\n{}", compiled.asm);
    let image = match vasm::assemble(&source, base) {
        Ok(image) => image,
        Err(diagnostics) => {
            let rendered = diagnostics
                .iter()
                .map(vasm::Diagnostic::render)
                .collect::<Vec<_>>()
                .join("\n");
            panic!("assembly failed:\n{rendered}");
        }
    };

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

/// Steps until HALT, returning `(status, UART transcript)`.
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

/// Compiles and runs one source, returning `(status, transcript)`.
fn run(source: &str) -> (u32, Vec<u8>) {
    run_at(source, 0)
}

/// Compiles and runs one source at an explicit image base, returning `(status, transcript)`.
fn run_at(source: &str, base: u32) -> (u32, Vec<u8>) {
    let compiled = compile_source(source)
        .unwrap_or_else(|diagnostics| panic!("backend diagnostics:\n{diagnostics:?}"));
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

/// Compares whole texts and, on mismatch, shows the first differing line with context.
fn assert_text_eq(label: &str, expected: &str, actual: &str) {
    if expected == actual {
        return;
    }
    let expected_lines = expected.lines().collect::<Vec<_>>();
    let actual_lines = actual.lines().collect::<Vec<_>>();
    let mut first = 0;
    while first < expected_lines.len()
        && first < actual_lines.len()
        && expected_lines[first] == actual_lines[first]
    {
        first += 1;
    }
    let start = first.saturating_sub(3);
    let expected_start = start.min(expected_lines.len());
    let actual_start = start.min(actual_lines.len());
    let expected_end = (first + 4).min(expected_lines.len());
    let actual_end = (first + 4).min(actual_lines.len());
    panic!(
        "{label} differs at line {}:\n--- expected ---\n{}\n--- actual ---\n{}",
        first + 1,
        expected_lines[expected_start..expected_end].join("\n"),
        actual_lines[actual_start..actual_end].join("\n"),
    );
}

#[test]
fn golden_asm_and_ir() {
    let compiled = compile_source(CORE_SOURCE).expect("golden fixture compiles");
    assert_text_eq("program-only assembly", CORE_ASM, &compiled.asm);
    assert_text_eq("linear IR", CORE_IR, &compiled.ir);
}

/// Golden updater: prints the current program-only asm and IR to stdout.
///
/// Run deliberately, then copy the sections into `tests/backend/core.asm` and `core.ir`:
/// `cargo test -p vlang --test backend_core golden_updater -- --ignored --nocapture`
#[test]
#[ignore = "golden updater; prints the current compiler output"]
fn golden_updater() {
    let compiled = compile_source(CORE_SOURCE).expect("golden fixture compiles");
    println!("<<<CORE_ASM>>>");
    print!("{}", compiled.asm);
    println!("<<<CORE_IR>>>");
    print!("{}", compiled.ir);
    println!("<<<END>>>");
}

#[test]
fn codegen_is_deterministic() {
    let first = compile_source(CORE_SOURCE).expect("first compile");
    let second = compile_source(CORE_SOURCE).expect("second compile");
    assert_eq!(first.ir, second.ir, "IR must be byte-identical across runs");
    assert_eq!(first.asm, second.asm, "asm must be byte-identical across runs");

    let first_hash = fnv1a(first.asm.as_bytes());
    let second_hash = fnv1a(second.asm.as_bytes());
    assert_eq!(first_hash, second_hash, "asm hash must be stable");
    assert_ne!(first_hash, 0, "FNV-1a of the asm is never zero in practice");
    println!("backend asm FNV-1a: {first_hash:#018x}");
}

#[test]
fn calling_convention_at_four_and_above() {
    let source = r#"
fn mix(a: i32, b: i32, c: i32, d: i32) -> i32 {
    return a * 1000 + b * 100 + c * 10 + d;
}

fn seven(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32) -> i32 {
    return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6;
}

#[entry]
fn main() -> i32 {
    if mix(1, 2, 3, 4) != 1234 {
        return 1;
    }
    if seven(1, 2, 3, 4, 5, 6) != 91 {
        return 2;
    }
    return 0;
}
"#;
    let compiled = compile_source(source).expect("calls compile");
    let asm = &compiled.asm;

    assert!(asm.contains("call mix"), "4-arg call missing");
    assert!(asm.contains("call seven"), "6-arg call missing");
    for register in ["a0", "a1", "a2", "a3"] {
        assert!(
            asm.contains(&format!("lw {register}, ")),
            "argument register {register} was not loaded"
        );
    }
    // ABI §2: args 0-3 travel in a0-a3, each stacked arg is pushed with one 4-byte slot.
    // `seven` pushes 2 (6 - 4); `mix` pushes 0, so the whole program contains exactly 2 pushes.
    assert_eq!(
        asm.lines().filter(|line| line.trim() == "addi sp, sp, -4").count(),
        2,
        "expected exactly n-4 = 2 stack pushes for the 6-arg call"
    );
    assert_eq!(asm.matches("sw t0, 0(sp)").count(), 2);

    let (status, transcript) = run(source);
    assert_eq!(status, 0);
    assert!(transcript.is_empty());
}

#[test]
fn control_flow_executes() {
    let source = r#"
fn classify(n: i32) -> i32 {
    if n < 0 {
        return 10;
    } else if n == 0 {
        return 20;
    } else {
        return 30;
    }
}

#[entry]
fn main() -> i32 {
    var total: i32 = classify(-1) + classify(0) + classify(5);
    var i: i32 = 0;
    while i < 5 {
        i += 1;
    }
    for k in 0..4 {
        total += k;
    }
    var seen: i32 = 0;
    for k in 0..10 {
        if k == 2 {
            continue;
        }
        if k == 5 {
            break;
        }
        seen += 1;
    }
    return total + i + seen;
}
"#;
    let (status, transcript) = run(source);
    // 10 + 20 + 30 + (0+1+2+3) + 5 + 4 skipped-by-continue-and-break iterations = 75.
    assert_eq!(status, 75);
    assert!(transcript.is_empty());
}

#[test]
fn short_circuit_skips_right_hand_side() {
    let source = r#"
static mut COUNT: i32 = 0;

fn bump() -> bool {
    COUNT += 1;
    return true;
}

#[entry]
fn main() -> i32 {
    if false && bump() {
        return 1;
    }
    if true || bump() {
        COUNT += 0;
    } else {
        return 2;
    }
    return COUNT;
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 0, "neither right-hand side may run");
    assert!(transcript.is_empty());
}

#[test]
fn globals_consts_and_recursion() {
    let source = r#"
const LIMIT: i32 = 6;
const BANNER: *u8 = "v-lang";

static mut ACCUMULATOR: i32 = 0;

fn factorial(n: i32) -> i32 {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}

#[entry]
fn main() -> i32 {
    var i: i32 = 0;
    while i < LIMIT {
        ACCUMULATOR += i;
        i += 1;
    }
    if factorial(LIMIT) != 720 {
        return 1;
    }
    if BANNER == "v-lang" {
        return ACCUMULATOR;
    }
    return 2;
}
"#;
    let compiled = compile_source(source).expect("globals program compiles");
    assert!(compiled.asm.contains("ACCUMULATOR:"), "static global missing");
    assert!(
        compiled.asm.contains(".byte 118, 45, 108, 97, 110, 103, 0"),
        "const string bytes missing from .data"
    );

    let (status, transcript) = run(source);
    assert_eq!(status, 15, "0+1+2+3+4+5");
    assert!(transcript.is_empty());
}

#[test]
fn strings_are_deduped_and_zero_terminated() {
    let source = r#"
#[entry]
fn main() -> i32 {
    let first: *u8 = "same literal";
    let second: *u8 = "same literal";
    if first != second {
        return 1;
    }
    return 0;
}
"#;
    let compiled = compile_source(source).expect("string program compiles");
    let labels = compiled
        .asm
        .lines()
        .filter(|line| line.starts_with("__vl.str."))
        .collect::<Vec<_>>();
    assert_eq!(
        labels.len(),
        1,
        "identical literals must share one label, got {labels:?}"
    );
    let byte_runs = compiled
        .asm
        .lines()
        .filter(|line| line.trim_start().starts_with(".byte"))
        .collect::<Vec<_>>();
    assert_eq!(byte_runs.len(), 1, "identical literals must emit one byte run");
    assert!(
        compiled
            .asm
            .contains(".byte 115, 97, 109, 101, 32, 108, 105, 116, 101, 114, 97, 108, 0"),
        "string bytes must be zero-terminated"
    );

    let (status, transcript) = run(source);
    assert_eq!(status, 0, "pointer equality holds for deduplicated literals");
    assert!(transcript.is_empty());
}

#[test]
fn casts_and_subword_wrap() {
    let source = r#"
#[entry]
fn main() -> i32 {
    let byte_max: i8 = 127;
    let i8_wrap: i8 = byte_max + 1;
    let u8_max: u8 = 255;
    let u8_wrap: u8 = u8_max + 1;
    let i16_max: i16 = 32767;
    let i16_wrap: i16 = i16_max + 1;
    let u16_max: u16 = 65535;
    let u16_wrap: u16 = u16_max + 1;
    let i8_shift: i8 = 64;
    let i8_shifted: i8 = i8_shift << 1;
    let u8_shift: u8 = 128;
    let u8_shifted: u8 = u8_shift << 1;
    let negative: i8 = -8;
    let arithmetic_shift: i8 = negative >> 1;
    let high: u8 = 248;
    let logical_shift: u8 = high >> 1;
    let wide: i32 = 0x12345678;
    let narrowed: i16 = wide as i16;
    let minus_one: i32 = -1;
    let byte: u8 = minus_one as u8;
    let widened: i32 = byte as i32;

    if i8_wrap != -128 {
        return 1;
    }
    if u8_wrap != 0 {
        return 2;
    }
    if i16_wrap != -32768 {
        return 3;
    }
    if u16_wrap != 0 {
        return 4;
    }
    if i8_shifted != -128 {
        return 5;
    }
    if u8_shifted != 0 {
        return 6;
    }
    if arithmetic_shift != -4 {
        return 7;
    }
    if logical_shift != 124 {
        return 8;
    }
    if narrowed != 22136 {
        return 9;
    }
    if widened != 255 {
        return 10;
    }
    return 0;
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 0);
    assert!(transcript.is_empty());
}

#[test]
fn division_semantics() {
    let source = r#"
#[entry]
fn main() -> i32 {
    let zero: i32 = 0;
    let minus_one: i32 = -1;
    let minimum: i32 = -2147483648;
    let unsigned_zero: u32 = 0;

    if -7 / 2 != -3 {
        return 1;
    }
    if -7 % 2 != -1 {
        return 2;
    }
    if minimum / minus_one != minimum {
        return 3;
    }
    if 7 / zero != -1 {
        return 4;
    }
    if 7 % zero != 7 {
        return 5;
    }
    let dividend: i32 = 7;
    if dividend / zero != -1 {
        return 6;
    }
    if dividend % zero != dividend {
        return 7;
    }
    if 7 / unsigned_zero != 4294967295 {
        return 8;
    }
    if 7 % unsigned_zero != 7 {
        return 9;
    }
    return 0;
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 0);
    assert!(transcript.is_empty());
}

#[test]
fn builtins_mmio_read_write_and_halt() {
    let source = r#"
const UART_TX: u32 = 0x701000;
const UART_STATUS: u32 = 0x701004;

fn stop() -> void {
    HALT(7);
}

#[entry]
fn main() -> i32 {
    mmio_write8(UART_TX, 65);
    mmio_write8(UART_TX, 66);
    let status: u32 = mmio_read32(UART_STATUS);
    if status != 1 {
        return 1;
    }
    stop();
    return 0;
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 7, "HALT(7) must stop the machine with status 7");
    assert_eq!(transcript, b"AB");
}

#[test]
fn sizeof_alignof() {
    let source = r#"
struct Mixed {
    a: i8,
    b: i32,
    c: u16,
}

#[entry]
fn main() -> i32 {
    if sizeof(i32) != 4 {
        return 1;
    }
    if alignof(i16) != 2 {
        return 2;
    }
    if sizeof(Mixed) != 12 {
        return 3;
    }
    if alignof(Mixed) != 4 {
        return 4;
    }
    return 0;
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 0, "layout: a@0, b@4, c@8, size 12, align 4");
    assert!(transcript.is_empty());
}

#[test]
fn aggregates_and_pointers_execute() {
    let source = r#"
struct Pair {
    left: i32,
    right: i32,
}

fn sum(pair: Pair) -> i32 {
    return pair.left + pair.right;
}

#[entry]
fn main() -> i32 {
    let pair: Pair = Pair { left: 1, right: 2 };
    var copy: Pair = pair;
    copy.left = 10;
    let p: *Pair = &copy;
    p[0].right = 20;
    let base: *i32 = (&copy) as u32 as *i32;
    if base[0] != 10 {
        return 1;
    }
    if base[1] != 20 {
        return 2;
    }
    if pair.right != 2 {
        return 3;
    }
    if sum(copy) != 30 {
        return 4;
    }
    return 0;
}
"#;
    let compiled = compile_source(source).expect("aggregates and pointers compile");
    assert!(
        compiled.asm.contains("call __memcpy"),
        "the copy must go through the runtime primitive"
    );
    let (status, transcript) = run(source);
    assert_eq!(status, 0);
    assert!(transcript.is_empty());
}

#[test]
fn compound_assignment_evaluates_the_target_once() {
    // A compound target must be resolved once: `*(f()) += v` / `arr[g()] += v` evaluate the base
    // exactly once (LANGUAGE §5 evaluation order), so a side-effecting base must not run twice.
    let source = r#"
static mut CALLS: i32 = 0;
static mut VALUE: i32 = 0;

fn next_value() -> *i32 {
    CALLS += 1;
    return &VALUE;
}

fn next_index() -> i32 {
    CALLS += 1;
    return 1;
}

#[entry]
fn main() -> i32 {
    *(next_value()) += 5;
    if CALLS != 1 {
        return 1;
    }
    if VALUE != 5 {
        return 2;
    }
    let zero: *[i32;3] = 0x002F0000 as *[i32;3];
    var arr: [i32;3] = *zero;
    arr[next_index()] += 3;
    if CALLS != 2 {
        return 3;
    }
    if arr[1] != 3 {
        return 4;
    }
    return 0;
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 0, "a compound target base must be evaluated exactly once");
    assert!(transcript.is_empty());
}

#[test]
fn large_frame_mmio_write_targets_the_device() {
    // R1 regression: when the `MmioWrite` *value* operand is spilled, loading it uses `t2` as
    // address scratch for offsets outside the signed 12-bit guard range (-2048..=2047), so the
    // device address must be materialized in `t2` only *after* the value load (emit.rs
    // `Op::MmioWrite` loads the value first, then the address).
    let mut source = String::from("const UART_TX: u32 = 0x701000;\n#[entry]\nfn main() -> i32 {\n");
    // Each `var` is reassigned once, so every binding vreg is multi-def and pinned to a spill
    // slot: the compacted frame exceeds the signed 12-bit guard range.
    for index in 0..520 {
        source.push_str(&format!("    var x{index}: i32 = {index};\n    x{index} = x{index};\n"));
    }
    // Keep thirty single-def `let` bindings live across the MMIO write (all used in the return
    // sum below). That still exceeds the whole two-class pool (11 `t` + 6 `s` for
    // non-crossing intervals), so the pressure spills the value temps defined at the write: `name`
    // lowering copies the binding `v` to a fresh temp and truncates it for `u8`, and it is that
    // spilled truncate temp — not the pinned binding `v` itself — that is the `MmioWrite` value
    // operand. (The loading of `v`'s own slot for the `v = v` copy is a different slot; the
    // assertions below tie the asserted load to the truncate temp's slot by offset.)
    for index in 0..30 {
        source.push_str(&format!("    let a{index}: i32 = 0;\n"));
    }
    source.push_str("    var v: u8 = 65;\n    v = v;\n    mmio_write8(UART_TX, v);\n");
    let sum = (0..30).map(|index| format!("a{index}")).collect::<Vec<_>>().join("+");
    source.push_str(&format!("    return {sum};\n}}\n"));

    let compiled = compile_source(&source).expect("large-frame program compiles");
    assert!(
        compiled.asm.contains("li t2,"),
        "the frame must exceed the signed 12-bit guard range (-2048..=2047) for this regression"
    );
    // Immediately before the store, the spilled value must be loaded through `t2`
    // (`li t2,<off>; add t2,fp,t2; lw t0,0(t2)`), and only then may the device address be
    // materialized into `t2` (`mv t2,...`) for `sb t0, 0(t2)`.
    let asm_lines: Vec<&str> = compiled.asm.lines().collect();
    let sb_pos = asm_lines
        .iter()
        .position(|line| line.trim() == "sb t0, 0(t2)")
        .expect("the MMIO write must store through t2");
    assert!(sb_pos >= 7, "the MMIO store must be preceded by the value slot load");
    let li_offset = |line: &str| -> i64 {
        line.trim()
            .strip_prefix("li t2, ")
            .unwrap_or_else(|| panic!("expected `li t2, <off>`, got `{}`", line.trim()))
            .parse()
            .unwrap_or_else(|_| panic!("`li t2` offset must parse: `{}`", line.trim()))
    };
    let value_load_offset = li_offset(asm_lines[sb_pos - 4]);
    assert!(
        value_load_offset < -2048,
        "the MmioWrite value slot must lie outside the signed 12-bit guard range, got {value_load_offset}"
    );
    assert_eq!(asm_lines[sb_pos - 3].trim(), "add t2, fp, t2");
    assert_eq!(asm_lines[sb_pos - 2].trim(), "lw t0, 0(t2)");
    assert!(
        asm_lines[sb_pos - 1].trim().starts_with("mv t2,"),
        "the device address must be materialized into t2 after the value load, got `{}`",
        asm_lines[sb_pos - 1].trim()
    );
    // The load asserted above is the `MmioWrite` value load, not `v`'s own copy load: the
    // truncate temp's store triple (`li`/`add`/`sw t0, 0(t2)`) immediately precedes it and
    // uses the same slot offset.
    assert_eq!(asm_lines[sb_pos - 5].trim(), "sw t0, 0(t2)");
    assert_eq!(asm_lines[sb_pos - 6].trim(), "add t2, fp, t2");
    assert_eq!(li_offset(asm_lines[sb_pos - 7]), value_load_offset);
    let (status, transcript) = run(&source);
    assert_eq!(status, 0);
    assert_eq!(transcript, b"A", "the write must reach UART TX, not the stack");
}

#[test]
fn examples_hello_prints_and_exits_zero() {
    let hello = include_str!("../../../examples/hello.vl");
    let (status, transcript) = run(hello);
    assert_eq!(status, 0);
    assert_eq!(transcript, b"hello from v-lang\n");
}

#[test]
fn stack_arguments_six_and_seven() {
    let source = r#"
fn eight(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> i32 {
    return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g * 7 + h * 8;
}

#[entry]
fn main() -> i32 {
    return eight(1, 2, 3, 4, 5, 6, 7, 8);
}
"#;
    let compiled = compile_source(source).expect("eight-argument call compiles");
    let asm = &compiled.asm;

    // ABI §2: args 0-3 in a0-a3; args 4-7 are pushed right-to-left, so arg4 ends at 0(sp) and
    // arg7 at 12(sp) on entry to the callee (whose fp equals the caller's post-push sp).
    assert_eq!(
        asm.lines().filter(|line| line.trim() == "addi sp, sp, -4").count(),
        4,
        "an 8-arg call must push exactly n-4 = 4 stack slots"
    );
    assert_eq!(asm.matches("sw t0, 0(sp)").count(), 4);
    assert!(
        asm.contains("lw t0, 0(fp)"),
        "callee must load arg4 from 0(fp)"
    );
    assert!(
        asm.contains("lw t0, 12(fp)"),
        "callee must load arg7 from 12(fp)"
    );

    let (status, transcript) = run(source);
    assert_eq!(status, 204, "1 + 4 + 9 + 16 + 25 + 36 + 49 + 64");
    assert!(transcript.is_empty());
}

#[test]
fn unreachable_emits_ebreak() {
    let source = r#"
#[entry]
fn main() -> i32 {
    unreachable();
    return 0;
}
"#;
    let compiled = compile_source(source).expect("unreachable program compiles");
    assert!(
        compiled.asm.contains("ebreak"),
        "unreachable() must emit ebreak"
    );

    // The execution helper treats a trap as a test failure, so only the never-taken branch runs.
    let never_taken = r#"
#[entry]
fn main() -> i32 {
    if false {
        unreachable();
    }
    return 0;
}
"#;
    let (status, transcript) = run(never_taken);
    assert_eq!(status, 0);
    assert!(transcript.is_empty());
}

#[test]
fn bitwise_and_logical_operators() {
    // v1 rejects equality on `bool` (LANGUAGE.md §5), so the `!` checks use `if` directly.
    let source = r#"
#[entry]
fn main() -> i32 {
    let a: u8 = 240;
    let b: u8 = 15;
    if (a & b) != 0 {
        return 1;
    }
    if (a | b) != 255 {
        return 2;
    }
    if (a ^ b) != 255 {
        return 3;
    }
    if (~a) != 15 {
        return 4;
    }
    if !true {
        return 5;
    }
    if !(1 == 2) {
        let reached: i32 = 1;
    } else {
        return 6;
    }
    if ~0 != -1 {
        return 7;
    }
    if (-16 >> 2) != -4 {
        return 8;
    }
    if (240 & 15) != 0 {
        return 9;
    }
    return 0;
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 0);
    assert!(transcript.is_empty());
}

#[test]
fn barrier_crossing_temp_gets_callee_saved_register() {
    // The `40` temp is defined before `call id` and used after it (the `+`), so its interval
    // crosses the call: it must take an `s` register, not a caller-saved `t` and not a spill.
    let source = r#"
fn id(x: i32) -> i32 { return x; }
#[entry]
fn main() -> i32 { let y: i32 = 40 + id(2); return y; }
"#;
    let compiled = compile_source(source).expect("crossing program compiles");
    let asm = &compiled.asm;
    assert!(
        asm.contains("mv s0, t0"),
        "the barrier-crossing temp must be materialised into s0:\n{asm}"
    );
    assert!(
        asm.contains("mv t0, s0"),
        "the barrier-crossing temp must be read back from s0 after the call:\n{asm}"
    );
    let (status, transcript) = run(source);
    assert_eq!(status, 42);
    assert!(transcript.is_empty());
}

#[test]
fn non_crossing_temp_prefers_caller_saved_register() {
    // No barrier is crossed, so the `t` pool suffices and no callee-saved register (with its
    // per-function save/restore cost) may be burned.
    let source = r#"
#[entry]
fn main() -> i32 { let y: i32 = 40 + 2; return y; }
"#;
    let compiled = compile_source(source).expect("short program compiles");
    let asm = &compiled.asm;
    assert!(asm.contains("mv t3, t0"), "short temps use t3 first:\n{asm}");
    for reg in ["s0", "s1", "s2", "s3", "s4", "s5"] {
        assert!(
            !asm.contains(reg),
            "no s register may be assigned when the t pool suffices (found {reg}):\n{asm}"
        );
    }
    let (status, transcript) = run(source);
    assert_eq!(status, 42);
    assert!(transcript.is_empty());
}

#[test]
fn assigned_s_registers_are_saved_and_restored_exactly() {
    // Two temps are live across the second call: the first `id` result (s0) and the `20`
    // temp (s1). The prologue must save exactly {s0, s1} (below the spill slots: here
    // n_spilled = 0, so fp-44/fp-48) and the single return epilogue must restore exactly
    // those, before the `ra` restore.
    let source = r#"
fn id(x: i32) -> i32 { return x; }
#[entry]
fn main() -> i32 { let y: i32 = id(2) + (20 + id(3)); return y; }
"#;
    let compiled = compile_source(source).expect("two-crossing program compiles");
    let asm = &compiled.asm;
    for reg in ["s0", "s1"] {
        assert_eq!(
            asm.matches(&format!("sw {reg}, ")).count(),
            1,
            "exactly one prologue save for {reg}:\n{asm}"
        );
        assert_eq!(
            asm.matches(&format!("lw {reg}, ")).count(),
            1,
            "exactly one epilogue restore for {reg}:\n{asm}"
        );
    }
    assert!(asm.contains("sw s0, -44(fp)"), "s0 save slot:\n{asm}");
    assert!(asm.contains("sw s1, -48(fp)"), "s1 save slot:\n{asm}");
    assert!(asm.contains("lw s0, -44(fp)"), "s0 restore slot:\n{asm}");
    assert!(asm.contains("lw s1, -48(fp)"), "s1 restore slot:\n{asm}");
    for reg in ["s2", "s3", "s4", "s5"] {
        assert!(!asm.contains(reg), "unassigned {reg} must not appear:\n{asm}");
    }
    let save_pos = asm.find("sw s0,").expect("prologue save present");
    let body_pos = asm.find("li t0,").expect("body present");
    assert!(
        save_pos < body_pos,
        "the s saves must follow frame setup and precede the body:\n{asm}"
    );
    let ret_label = asm.find("__vl.Lmain.ret:").expect("return label present");
    let restore_pos = asm.find("lw s1,").expect("epilogue restore present");
    let ra_restore = asm[ret_label..]
        .find("lw ra,")
        .map(|offset| ret_label + offset)
        .expect("ra restore present");
    assert!(
        ret_label < restore_pos && restore_pos < ra_restore,
        "s restores belong on the return epilogue, before the ra restore:\n{asm}"
    );
    let (status, transcript) = run(source);
    assert_eq!(status, 25);
    assert!(transcript.is_empty());
}

#[test]
fn multi_def_and_addr_slot_crossing_barrier_stay_spilled() {
    // Multi-def pin: the binding vreg for `x` is defined twice (init + reassignment), so it
    // stays in spill slot 0 (fp-44) even though an interval derived from it crosses the
    // call. The single-def snapshot copy feeding the `+` is a distinct vreg and may take
    // s0; the binding vreg itself must be stored to / loaded from its slot.
    let multi_def = r#"
fn id(x: i32) -> i32 { return x; }
#[entry]
fn main() -> i32 { var x: i32 = 40; let y: i32 = x + id(2); x = x + 1; return y + x; }
"#;
    let compiled = compile_source(multi_def).expect("multi-def program compiles");
    let main_ir = compiled
        .ir
        .split("fn main")
        .nth(1)
        .expect("IR contains main");
    assert_eq!(
        main_ir.matches("\n  v0 =").count(),
        2,
        "the premise is a two-definition binding vreg:\n{}",
        compiled.ir
    );
    assert_eq!(
        compiled.asm.matches("sw t0, -44(fp)").count(),
        2,
        "both definitions of the multi-def binding must land in its spill slot:\n{}",
        compiled.asm
    );
    assert!(
        compiled.asm.contains("lw t0, -44(fp)"),
        "the multi-def binding must be reloaded from its spill slot:\n{}",
        compiled.asm
    );
    let (status, _) = run(multi_def);
    assert_eq!(status, 83);

    // AddrSlot pin: `&x` materialises the address of `x`'s pinned slot (v0), so that vreg's
    // value must live in memory at that slot even though its snapshot copy crosses the call.
    let addr_slot = r#"
fn id(x: i32) -> i32 { return x; }
#[entry]
fn main() -> i32 { var x: i32 = 40; let p: *i32 = &x; let y: i32 = x + id(2); return y + *p; }
"#;
    let compiled = compile_source(addr_slot).expect("addr-slot program compiles");
    assert!(
        compiled.ir.contains("addr.slot v0"),
        "the premise is an AddrSlot target on the binding vreg:\n{}",
        compiled.ir
    );
    assert!(
        compiled.asm.contains("addi t0, fp, -44"),
        "the AddrSlot target address must be its own spill slot:\n{}",
        compiled.asm
    );
    assert!(
        compiled.asm.contains("sw t0, -44(fp)"),
        "the AddrSlot target value must be stored to its spill slot:\n{}",
        compiled.asm
    );
    let (status, _) = run(addr_slot);
    assert_eq!(status, 82);
}

#[test]
fn crossing_spills_when_s_pool_exhausted() {
    // Seven single-def temps are simultaneously live across the last `id` call: 10, id(1),
    // 20, id(2), 30, id(3) and the 40 temp (all defined before that call, all used after it
    // in the right-nested sum). The s pool has only six registers, so the first six temps
    // take s0..s5 and the seventh (40) must spill: empirically spill slot 0 at -44(fp),
    // which also shifts the s saves to -48..-68(fp) (n_spilled = 1).
    let source = r#"
fn id(x: i32) -> i32 { return x; }
#[entry]
fn main() -> i32 { let y: i32 = 10 + (id(1) + (20 + (id(2) + (30 + (id(3) + (40 + id(4))))))); return y; }
"#;
    let compiled = compile_source(source).expect("seven-crossing program compiles");
    let asm = &compiled.asm;
    let main_asm = &asm[asm.find("\nmain:\n").expect("main function present") + 1..];
    for reg in ["s0", "s1", "s2", "s3", "s4", "s5"] {
        assert_eq!(
            main_asm
                .lines()
                .filter(|line| line.trim() == format!("mv {reg}, t0"))
                .count(),
            1,
            "each of s0..s5 must be materialised exactly once ({reg}):\n{asm}"
        );
    }
    // The 7th crossing temp spills: exactly one store to and one load from its slot. If it
    // were wrongly given a register, this slot would not exist (and the s saves would sit
    // at -44(fp) instead), so these assertions fail.
    assert_eq!(
        main_asm.matches("sw t0, -44(fp)").count(),
        1,
        "the seventh crossing temp must spill-store to slot 0 (-44(fp)) exactly once:\n{asm}"
    );
    assert_eq!(
        main_asm.matches("lw t0, -44(fp)").count(),
        1,
        "the seventh crossing temp must spill-load from slot 0 (-44(fp)) exactly once:\n{asm}"
    );
    assert!(main_asm.contains("sw s0, -48(fp)"), "s0 save shifted by n_spilled=1:\n{asm}");
    assert!(main_asm.contains("sw s5, -68(fp)"), "s5 save shifted by n_spilled=1:\n{asm}");
    // The spill store precedes the last call and its load follows it: it crosses the barrier.
    let spill_store = main_asm.find("sw t0, -44(fp)").expect("spill store present");
    let last_call = main_asm.rfind("call id").expect("last call present");
    let spill_load = main_asm.find("lw t0, -44(fp)").expect("spill load present");
    assert!(
        spill_store < last_call && last_call < spill_load,
        "the spilled crossing temp must be stored before and reloaded after the last call:\n{asm}"
    );
    let (status, transcript) = run(source);
    assert_eq!(status, 110, "10 + 1 + 20 + 2 + 30 + 3 + 40 + 4");
    assert!(transcript.is_empty());
}

#[test]
fn non_crossing_overflow_into_s_register_is_not_spilled() {
    // Twelve single-def locals are all live until the final sum. The short const/sum temps
    // take t3 (reused), the first ten bindings take t4..t13, and the remaining two bindings
    // overflow into s0/s1 rather than spilling: empirically n_spilled = 0 for main, so the
    // s saves sit at -44(fp) (s0) and -48(fp) (s1).
    let mut source = String::from("#[entry]\nfn main() -> i32 {\n");
    for index in 0..12 {
        source.push_str(&format!("    let a{index}: i32 = {};\n", index + 1));
    }
    let sum = (0..12).map(|index| format!("a{index}")).collect::<Vec<_>>().join("+");
    source.push_str(&format!("    return {sum};\n}}\n"));

    let compiled = compile_source(&source).expect("twelve-local program compiles");
    let asm = &compiled.asm;
    // main is the only function here, so its label opens the asm (no leading newline).
    let main_asm = asm.strip_prefix("main:\n").expect("main function present");
    for reg in ["s0", "s1"] {
        assert_eq!(
            main_asm
                .lines()
                .filter(|line| line.trim() == format!("mv {reg}, t0"))
                .count(),
            1,
            "the overflowed binding must be materialised into {reg} exactly once:\n{asm}"
        );
        assert_eq!(
            main_asm
                .lines()
                .filter(|line| line.trim() == format!("mv t0, {reg}"))
                .count(),
            1,
            "the overflowed binding must be read back from {reg} in the final sum:\n{asm}"
        );
    }
    assert_eq!(main_asm.matches("sw s0, ").count(), 1, "one prologue save of s0:\n{asm}");
    assert!(main_asm.contains("sw s0, -44(fp)"), "s0 save slot (n_spilled = 0):\n{asm}");
    assert!(main_asm.contains("sw s1, -48(fp)"), "s1 save slot (n_spilled = 0):\n{asm}");
    assert!(main_asm.contains("lw s0, -44(fp)"), "s0 restore slot (n_spilled = 0):\n{asm}");
    for reg in ["s2", "s3", "s4", "s5"] {
        assert!(!main_asm.contains(reg), "unassigned {reg} must not appear:\n{asm}");
    }
    // No spill-slot store/load of a t0-held temp anywhere in main: the overflowed temps
    // live in s registers, not in memory. (Any pressure spill would emit `sw/lw t0, -N(fp)`.)
    assert!(
        !main_asm.lines().any(|line| {
            let trimmed = line.trim();
            trimmed.starts_with("sw t0, -") || trimmed.starts_with("lw t0, -")
        }),
        "no temp may spill when the s-overflow pool has room:\n{asm}"
    );
    let (status, transcript) = run(&source);
    assert_eq!(status, 78, "1 + 2 + ... + 12");
    assert!(transcript.is_empty());
}

#[test]
fn two_ret_function_restores_each_s_register_once_via_shared_epilogue() {
    // `pick` has two value-returning Ret ops (one per branch) after crossing temps have
    // taken s registers: empirically the argument copy takes s0, the first id result s1
    // and the 20 temp s2, with n_spilled = 0 in pick (saves at -44/-48/-52(fp)). Both Ret
    // paths jump to the single shared epilogue, so each used s register is saved exactly
    // once and restored exactly once despite the two returns.
    let make_source = |arg: i32| {
        format!(
            r#"
fn id(x: i32) -> i32 {{ return x; }}
fn pick(c: i32) -> i32 {{
    let y: i32 = id(2) + (20 + id(3));
    if c != 0 {{
        return y + 1;
    }} else {{
        return y + 2;
    }}
}}
#[entry]
fn main() -> i32 {{ return pick({arg}); }}
"#
        )
    };
    let compiled = compile_source(&make_source(1)).expect("two-ret program compiles");
    let asm = &compiled.asm;
    let pick_ir = compiled
        .ir
        .split("fn pick")
        .nth(1)
        .expect("IR contains pick");
    assert_eq!(
        pick_ir.matches("\n  ret v").count(),
        2,
        "the premise is two value-returning Ret ops in pick:\n{}",
        compiled.ir
    );
    let pick_asm = &asm[asm.find("\npick:\n").expect("pick function present") + 1..];
    for reg in ["s0", "s1", "s2"] {
        assert_eq!(
            pick_asm.matches(&format!("sw {reg}, ")).count(),
            1,
            "exactly one prologue save for {reg} in pick:\n{asm}"
        );
        assert_eq!(
            pick_asm.matches(&format!("lw {reg}, ")).count(),
            1,
            "exactly one epilogue restore for {reg} in pick:\n{asm}"
        );
    }
    assert!(pick_asm.contains("sw s0, -44(fp)"), "s0 save slot in pick:\n{asm}");
    assert!(pick_asm.contains("sw s1, -48(fp)"), "s1 save slot in pick:\n{asm}");
    assert!(pick_asm.contains("sw s2, -52(fp)"), "s2 save slot in pick:\n{asm}");
    for reg in ["s3", "s4", "s5"] {
        assert!(!pick_asm.contains(reg), "unassigned {reg} must not appear in pick:\n{asm}");
    }
    assert!(
        pick_asm.matches("j __vl.Lpick.ret").count() >= 2,
        "both Ret paths must jump to the shared return epilogue:\n{asm}"
    );
    assert_eq!(
        pick_asm.matches("__vl.Lpick.ret:").count(),
        1,
        "there must be exactly one shared return epilogue label in pick:\n{asm}"
    );
    let ret_label = pick_asm.find("__vl.Lpick.ret:").expect("pick return label present");
    let restore_pos = pick_asm.find("lw s2,").expect("pick epilogue restore present");
    let ra_restore = pick_asm[ret_label..]
        .find("lw ra,")
        .map(|offset| ret_label + offset)
        .expect("pick ra restore present");
    assert!(
        ret_label < restore_pos && restore_pos < ra_restore,
        "the single s restore block must sit on the shared epilogue, before the ra restore:\n{asm}"
    );
    // Both branch paths execute: c != 0 returns y + 1 = 26, c == 0 returns y + 2 = 27,
    // with y = id(2) + (20 + id(3)) = 25.
    let (status, transcript) = run(&make_source(1));
    assert_eq!(status, 26, "the then-branch return must execute");
    assert!(transcript.is_empty());
    let (status, transcript) = run(&make_source(0));
    assert_eq!(status, 27, "the else-branch return must execute");
    assert!(transcript.is_empty());
}

#[test]
fn void_main_returns_zero() {
    let source = r#"
#[entry]
fn main() -> void {
    mmio_write8(0x701000, 90);
}
"#;
    let (status, transcript) = run(source);
    assert_eq!(status, 0, "void main must leave a0 = 0");
    assert_eq!(transcript, b"Z");
}

#[test]
fn static_data_for_bool_and_struct() {
    let source = r#"
struct Pair {
    a: i8,
    b: i32,
}

static FLAG: bool = true;
static PAIR: Pair = Pair { a: 7, b: 9 };

#[entry]
fn main() -> i32 {
    return 0;
}
"#;
    let compiled = compile_source(source).expect("bool and struct statics compile");
    let asm = &compiled.asm;
    assert!(
        asm.contains("FLAG:\n    .byte 1"),
        "bool static must emit one byte of 1"
    );
    // Pair layout: a@0, b@4 (3 bytes of padding), size 8, align 4.
    assert!(
        asm.contains("PAIR:\n    .byte 7\n    .space 3\n    .word 9"),
        "struct static must be flattened with padding"
    );

    let (status, transcript) = run(source);
    assert_eq!(status, 0);
    assert!(transcript.is_empty());
}
