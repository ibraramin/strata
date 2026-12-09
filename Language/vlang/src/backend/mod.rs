//! S4a backend: checked V-lang → linear IR → deterministic vasm assembly.
//!
//! This module is host-I/O-free like the rest of the library: it takes a parsed [`TranslationUnit`]
//! plus the frontend's [`Checked`] tables and returns text. Only `vrun lang build` touches files.
//!
//! Scope is the S4a core (functions, frames, arguments, locals, globals/constants, strings, scalar
//! expressions and control flow, casts and builtins) plus the S4b aggregates: arrays, structs,
//! pointers, address computation and copy-on-assign. Aggregate values live in memory, never in a
//! register; copies call the `__memcpy` runtime primitive.
//!
//! Lowering (`ir`) produces one linear operation list per function over virtual registers;
//! a post-IR allocation pass (`regalloc`) assigns fresh single-definition temporaries to
//! caller-saved registers and pins everything else to compacted frame slots; emission (`emit`)
//! then writes plain vasm. All passes are deterministic: functions and statics are sorted by name,
//! string literals are sorted by bytes, and nothing iterates a hash map.

mod emit;
mod ir;
mod regalloc;

use crate::ast::TranslationUnit;
use crate::diag::Diagnostic;
use crate::sema::Checked;

/// One successful backend run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compiled {
    /// Stable textual IR dump (`vrun lang build --emit=ir`).
    pub ir: String,
    /// The program's vasm assembly, without the runtime prelude (`--emit=asm` shows the full unit).
    pub asm: String,
}

/// Lowers a checked unit to IR and vasm assembly.
///
/// Returns backend diagnostics (with source spans) for constructs outside the S4a core.
pub fn compile(unit: &TranslationUnit, checked: &Checked) -> Result<Compiled, Vec<Diagnostic>> {
    let program = ir::lower(unit, checked)?;
    let allocations = regalloc::allocate_program(&program);
    Ok(Compiled {
        ir: ir::dump(&program),
        asm: emit::emit(&program, &allocations),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diag::Diagnostic;
    use crate::sema::Options;
    use crate::{analyze, FrontendOutput, SourceProvider, SourceText};

    struct NoImports;

    impl SourceProvider for NoImports {
        fn load(&mut self, _from: &str, _import: &str) -> Result<SourceText, String> {
            Err("imports are not used by these tests".to_string())
        }
    }

    fn analyze_source(source: &str) -> FrontendOutput {
        let root = SourceText::new("main.vl", source);
        analyze(vec![root], &mut NoImports, &Options::default())
    }

    fn compile_source(source: &str) -> Result<Compiled, Vec<Diagnostic>> {
        let out = analyze_source(source);
        assert!(out.diagnostics.is_empty(), "frontend: {:?}", out.diagnostics);
        compile(&out.unit, &out.checked)
    }

    #[test]
    fn compiles_scalar_expressions() {
        let source = r#"#[entry]
fn main() -> i32 {
    let a: i32 = 7;
    return a * 6 - 2;
}
"#;
        let compiled = compile_source(source).expect("scalar program compiles");
        assert!(compiled.asm.contains("main:"));
        assert!(compiled.asm.contains("mul t0, t0, t1"));
        assert!(compiled.asm.contains("ret"));
        assert!(compiled.ir.contains("fn main() -> i32 {"));
    }

    #[test]
    fn compilation_is_deterministic() {
        let source = r#"static mut TICKS: u32 = 0;
fn bump(n: u32) -> u32 {
    TICKS += n;
    return TICKS;
}
#[entry]
fn main() -> i32 {
    return bump(3) as i32;
}
"#;
        let first = compile_source(source).expect("compiles");
        let second = compile_source(source).expect("compiles");
        assert_eq!(first, second);
    }

    #[test]
    fn passes_stack_arguments_per_abi() {
        let source = r#"fn sum6(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32) -> i32 {
    return a + b + c + d + e + f;
}
#[entry]
fn main() -> i32 {
    return sum6(1, 2, 3, 4, 5, 6);
}
"#;
        let compiled = compile_source(source).expect("compiles");
        assert!(compiled.asm.contains("call sum6"));
        // Two stack arguments are pushed and the caller cleans them up.
        assert!(compiled.asm.contains("addi sp, sp, 8"));
        assert!(compiled.asm.contains("lw t0, 0(fp)"));
    }

    #[test]
    fn short_circuit_uses_labels() {
        let source = r#"fn both(a: bool, b: bool) -> bool {
    return a && b;
}
fn either(a: bool, b: bool) -> bool {
    return a || b;
}
#[entry]
fn main() -> i32 {
    if both(true, false) || either(false, true) {
        return 0;
    }
    return 1;
}
"#;
        let compiled = compile_source(source).expect("compiles");
        assert!(compiled.asm.contains("beqz t0, __vl.Lboth."));
        assert!(compiled.asm.contains("beqz t0, __vl.Leither."));
    }

    #[test]
    fn emits_statics_and_strings_as_data() {
        let source = r#"static mut COUNTER: u32 = 0xDEADBEEF;
static LABEL: *u8 = "hi";
#[entry]
fn main() -> i32 {
    COUNTER = 1;
    return COUNTER as i32;
}
"#;
        let compiled = compile_source(source).expect("compiles");
        assert!(compiled.asm.contains("COUNTER:"));
        assert!(compiled.asm.contains(".word 3735928559"));
        assert!(compiled.asm.contains("LABEL:"));
        assert!(compiled.asm.contains("__vl.str.0:"));
        assert!(compiled.asm.contains(".byte 104, 105, 0"));
    }

    #[test]
    fn supports_for_ranges() {
        let source = r#"#[entry]
fn main() -> i32 {
    var total: i32 = 0;
    for i in 0..4 {
        total += i;
    }
    return total;
}
"#;
        let compiled = compile_source(source).expect("compiles");
        assert!(compiled.asm.contains("__vl.Lmain.0:"));
        assert!(compiled.asm.contains("slt t0, t0, t1"));
    }

    #[test]
    fn compiles_aggregates_and_pointer_code() {
        let source = r#"struct Pair {
    left: i32,
    right: i32,
}
fn take(pair: Pair) -> i32 {
    return pair.left + pair.right;
}
#[entry]
fn main() -> i32 {
    var a: Pair = Pair { left: 3, right: 4 };
    var b: Pair = a;
    b.left = 10;
    let p: *Pair = &a;
    p[0].right = 5;
    return take(b) + a.right;
}
"#;
        let compiled = compile_source(source).expect("aggregates and pointers compile");
        assert!(
            compiled.asm.contains("call __memcpy"),
            "struct copies must call the runtime primitive"
        );
        assert!(compiled.asm.contains("call take"), "aggregate argument call missing");
        assert!(compiled.ir.contains("memcpy"), "IR must record the aggregate copy");
    }

    #[test]
    fn rejects_more_than_eight_parameters_cleanly() {
        let source = r#"fn nine(
    a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) -> i32 {
    return a;
}
#[entry]
fn main() -> i32 {
    return 0;
}
"#;
        let out = analyze_source(source);
        let errors = compile(&out.unit, &out.checked).expect_err("nine parameters rejected");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("more than 8 parameters"))
        );
    }

    #[test]
    fn lowers_builtins() {
        let source = r#"#[entry]
fn main() -> i32 {
    mmio_write8(0x001F0000, 65);
    let byte: u8 = mmio_read8(0x001F0004);
    return syscall(3, byte as i32, 0, 0, 0);
}
"#;
        let compiled = compile_source(source).expect("compiles");
        assert!(compiled.asm.contains("sb t0, 0(t2)"));
        assert!(compiled.asm.contains("lbu t0, 0(t2)"));
        assert!(compiled.asm.contains("ecall"));
        assert!(compiled.asm.contains("mv sn, t0"));
    }

    #[test]
    fn allows_null_on_either_side_of_equality() {
        let source = r#"#[entry]
fn main() -> i32 {
    let p: *u8 = "x";
    let q: *u8 = null;
    if (null == q) && (null != p) && (q == null) && (p != q) && (p == p) {
        return 0;
    }
    return 1;
}
"#;
        let compiled = compile_source(source).expect("pointer/null comparisons compile");
        assert!(compiled.asm.contains("sltiu t0, t0, 1"));
    }

    #[test]
    fn supports_frames_beyond_the_direct_offset_range() {
        // Each `var` is reassigned once, so every binding vreg is multi-def and pinned to a
        // spill slot: the compacted frame still exceeds the direct 12-bit offset range
        // (the conservative -2048..=2047 guard in emit's memory/frame_address).
        let mut source = String::from("#[entry]\nfn main() -> i32 {\n    var x0: i32 = 1;\n    x0 = x0;\n");
        for index in 1..600 {
            source.push_str(&format!(
                "    var x{index}: i32 = x{} + 1;\n    x{index} = x{index};\n",
                index - 1
            ));
        }
        source.push_str("    return x599 - 600;\n}\n");
        let compiled = compile_source(&source).expect("large frame compiles");
        assert!(compiled.asm.contains("li t2,"));
    }
}
