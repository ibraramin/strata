//! S5 spark-target integration suite.
//!
//! Every fixture under `tests/spark/` (repo root) is loaded with the parse-only frontend
//! (`vlang::load`) and compiled with [`vlang::spark::compile`]. Positive fixtures assert the exact
//! instruction words or opcode nibbles; restriction fixtures assert stable diagnostic prefixes.
//! The library itself never touches the filesystem: this harness owns the one read.

use std::fs;
use std::path::{Path, PathBuf};

use vlang::spark::{self, Program};
use vlang::{Diagnostic, LoadedUnit, SourceProvider, SourceText};

struct NoImports;

impl SourceProvider for NoImports {
    fn load(&mut self, _from: &str, _import: &str) -> Result<SourceText, String> {
        Err("spark fixtures are single-file programs".to_string())
    }
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/spark")
}

fn load_fixture(name: &str) -> LoadedUnit {
    let path = fixture_dir().join(name);
    let source = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let root = SourceText::new(name.to_string(), source);
    vlang::load(vec![root], &mut NoImports)
}

fn render(out: &LoadedUnit, diagnostics: &[Diagnostic]) -> String {
    diagnostics
        .iter()
        .map(|diagnostic| out.sources.render(diagnostic))
        .collect::<Vec<_>>()
        .join("\n")
}

fn compile_ok(name: &str) -> Program {
    let out = load_fixture(name);
    if !out.diagnostics.is_empty() {
        panic!("{name}: frontend diagnostics:\n{}", render(&out, &out.diagnostics));
    }
    spark::compile(&out.unit).unwrap_or_else(|diagnostics| {
        panic!("{name}: spark diagnostics:\n{}", render(&out, &diagnostics))
    })
}

fn error_text(name: &str) -> String {
    let out = load_fixture(name);
    match spark::compile(&out.unit) {
        Ok(_) => panic!("{name}: expected the spark compiler to reject this fixture"),
        Err(diagnostics) => render(&out, &diagnostics),
    }
}

fn compile_source(source: &str) -> Result<Program, String> {
    let root = SourceText::new("generated.vl".to_string(), source.to_string());
    let out = vlang::load(vec![root], &mut NoImports);
    if !out.diagnostics.is_empty() {
        panic!("generated source has frontend diagnostics:\n{}", render(&out, &out.diagnostics));
    }
    spark::compile(&out.unit).map_err(|diagnostics| render(&out, &diagnostics))
}

/// The `basic.vl` fixture, hand-derived from the frozen encoding
/// `op[31:26] rd[25:21] ra[20:16] rb[15:11] imm11[10:0]` (LANGUAGE.md §9.2):
///
/// ```text
/// let a: i32 = 1;               MOVI r8, 64              (1.0 = 0x10000 = 64 * 1/64 units)
/// let b: i32 = 2;               MOVI r9, 128
/// let c: i32 = a + b;           ADD  r10, r8, r9
/// return pack(c, c, c);         MOV  r28, r10
///                               MOV  r29, r10
///                               MOV  r30, r10
///                               PACK r31                 (r31 = 0xFF000000 | b<<16 | g<<8 | r)
///                               HALT
/// ```
///
/// `MOVI` imm = value / 1024 = 1.0*65536/1024 = 64, and 2.0 → 128.
const BASIC_WORDS: [u32; 8] = [
    0x0500_0040, // MOVI r8, 64
    0x0520_0080, // MOVI r9, 128
    0x0D48_4800, // ADD  r10, r8, r9
    0x0B8A_0000, // MOV  r28, r10
    0x0BAA_0000, // MOV  r29, r10
    0x0BCA_0000, // MOV  r30, r10
    0x43E0_0000, // PACK r31
    0x0000_0000, // HALT
];

fn opcode(word: u32) -> u32 {
    word >> 26
}

#[test]
fn golden_basic_program_matches_hand_derived_words() {
    let program = compile_ok("basic.vl");
    assert_eq!(program.words(), &BASIC_WORDS[..]);
    let bytes = program.to_bytes();
    assert_eq!(bytes.len(), program.len_bytes());
    assert_eq!(&bytes[..4], &BASIC_WORDS[0].to_le_bytes());
}

#[test]
fn disassembly_lists_one_halt_terminated_line_per_word() {
    let program = compile_ok("basic.vl");
    let listing = spark::disassemble(program.words());
    assert_eq!(listing.lines().count(), BASIC_WORDS.len());
    let last = listing.lines().last().expect("non-empty listing");
    assert!(last.contains("halt"), "last line is `{last}`");
}

#[test]
fn every_spark_builtin_emits_its_opcode() {
    let program = compile_ok("builtins.vl");
    let opcodes: Vec<u32> = program.words().iter().map(|word| opcode(*word)).collect();
    // min=max? no: min=7, max=8, abs=9, floor=10, frac=11, sin=12, cos=13, sqrt=14, clamp01=15.
    for expected in [7u32, 8, 9, 10, 11, 12, 13, 14, 15] {
        assert!(
            opcodes.contains(&expected),
            "missing opcode {expected} in {opcodes:?}"
        );
    }
}

#[test]
fn pack_is_lowered_to_r28_r29_r30_then_pack_r31_and_halt() {
    let program = compile_ok("basic.vl");
    let words = program.words();
    let pack = words
        .iter()
        .position(|word| opcode(*word) == 16)
        .expect("PACK word");
    assert_eq!((words[pack] >> 21) & 0x1F, 31, "PACK writes r31");
    assert_eq!(opcode(words[pack + 1]), 0, "HALT follows PACK");
    for (offset, rd) in [(3usize, 28u32), (2, 29), (1, 30)] {
        let word = words[pack - offset];
        assert_eq!(opcode(word), 2, "argument edge is a MOV");
        assert_eq!((word >> 21) & 0x1F, rd, "argument lands in r{rd}");
    }
}

#[test]
fn negative_literal_folds_into_a_negative_movi_immediate() {
    let program = compile_ok("negative_literal.vl");
    let movi = program
        .words()
        .iter()
        .find(|word| opcode(**word) == 1 && ((**word >> 21) & 0x1F) == 8)
        .expect("MOVI r8");
    let imm = ((movi & 0x7FF) as i32) << 21 >> 21;
    assert_eq!(imm, -192, "-3.0 is -192 in 1/64 units");
}

#[test]
fn division_lowers_to_the_signed_div_opcode() {
    // Exact words pin the operands, not just the opcode: rd = the local, ra = the left operand,
    // rb = the right operand. `division.vl` is `a = 8; b = 2; q = a / b; return pack(q,q,q)`.
    let program = compile_ok("division.vl");
    assert_eq!(
        program.words(),
        &[
            0x0500_0200, // MOVI r8, 512       (8.0)
            0x0520_0080, // MOVI r9, 128       (2.0)
            0x1948_4800, // DIV  r10, r8, r9   ((r8 << 16) / r9)
            0x0B8A_0000, // MOV  r28, r10
            0x0BAA_0000, // MOV  r29, r10
            0x0BCA_0000, // MOV  r30, r10
            0x43E0_0000, // PACK r31
            0x0000_0000, // HALT
        ],
        "division lowering drifted: {:08x?}",
        program.words()
    );

    // Subtraction in the same shape, compiled from an inline source: SUB rd=10 ra=r8 rb=r9.
    let source = "#[shader]\nfn shade(x: i32, y: i32, u0: i32, u1: i32, u2: i32, u3: i32) -> u32 {\n    let a: i32 = 8;\n    let b: i32 = 2;\n    let d: i32 = a - b;\n    return pack(d, d, d);\n}\n";
    let subtract = compile_source(source).expect("subtraction compiles");
    assert_eq!(
        subtract.words()[2],
        0x1148_4800,
        "SUB rd=10 ra=8 rb=9, got {:08x?}",
        subtract.words()
    );
}

#[test]
fn casts_are_identity_in_the_encoding() {
    let cast = compile_ok("cast_identity.vl");
    let plain = compile_ok("no_cast.vl");
    assert_eq!(cast.words(), plain.words());
}

#[test]
fn let_and_var_declarations_compile() {
    let program = compile_ok("locals_var.vl");
    assert_eq!(opcode(*program.words().last().expect("HALT")), 0);
}

#[test]
fn let_reassignment_is_rejected() {
    let text = error_text("assign_let.vl");
    assert!(
        text.contains("spark: cannot assign to immutable `let` binding `a`"),
        "{text}"
    );
}

#[test]
fn var_reassignment_is_rejected_too() {
    // LANGUAGE.md §9.1 allows the `var` declaration form but not assignment statements.
    let text = error_text("assign_var.vl");
    assert!(text.contains("spark: assignments are not supported"), "{text}");
}

#[test]
fn restrictions_report_stable_prefixes() {
    let cases: [(&str, &str); 27] = [
        ("no_shade.vl", "spark: the shader function must be named `shade`"),
        ("wrong_signature.vl", "spark: `shade` must return `u32`"),
        ("two_functions.vl", "spark: only one function is allowed"),
        ("import.vl", "spark: imports are not supported"),
        ("struct.vl", "spark: only a `shade` function is allowed"),
        ("const.vl", "spark: only a `shade` function is allowed"),
        ("static.vl", "spark: only a `shade` function is allowed"),
        ("if.vl", "spark: `if` is not supported"),
        ("while.vl", "spark: `while` is not supported"),
        ("for.vl", "spark: `for` is not supported"),
        ("comparison.vl", "spark: comparisons are not supported"),
        ("logical.vl", "spark: logical operators are not supported"),
        ("bitwise.vl", "spark: bitwise operators are not supported"),
        ("shift.vl", "spark: shifts are not supported"),
        ("deref.vl", "spark: pointer dereference is not supported"),
        ("index.vl", "spark: array indexing is not supported"),
        ("field.vl", "spark: struct fields are not supported"),
        ("struct_literal.vl", "spark: struct literals are not supported"),
        ("sizeof.vl", "spark: `sizeof` is not supported"),
        ("syscall.vl", "spark: `syscall` is not a spark builtin"),
        ("mmio.vl", "spark: `mmio_write32` is not a spark builtin"),
        (
            "pack_not_return.vl",
            "spark: `pack` may only be the returned expression",
        ),
        ("return_void.vl", "spark: `return` must return a `u32` value"),
        (
            "code_after_return.vl",
            "spark: unreachable code after `return`",
        ),
        (
            "literal_range.vl",
            "spark: literal 16 is outside the spark MOVI range",
        ),
        (
            "mixed_types.vl",
            "spark: operands of `+` must have the same type",
        ),
        (
            "negate_u32.vl",
            "spark: unary `-` requires a signed integer, found `u32`",
        ),
    ];
    for (name, needle) in cases {
        let text = error_text(name);
        assert!(text.contains(needle), "{name}: expected `{needle}` in:\n{text}");
    }
}

#[test]
fn budget_overflow_is_rejected() {
    let mut source = String::from(
        "fn shade(x: i32, y: i32, u0: i32, u1: i32, u2: i32, u3: i32) -> u32 {\n    return 1",
    );
    for _ in 0..1100 {
        source.push_str(" + 1");
    }
    source.push_str(";\n}\n");
    let text = compile_source(&source).expect_err("an over-budget program must be rejected");
    assert!(text.contains("spark: spark program is"), "{text}");
    assert!(text.contains("the budget is 1024"), "{text}");
}

#[test]
fn register_pool_exhaustion_is_an_error_not_a_panic() {
    let mut source = String::from(
        "fn shade(x: i32, y: i32, u0: i32, u1: i32, u2: i32, u3: i32) -> u32 {\n",
    );
    for index in 0..21 {
        source.push_str(&format!("    let a{index}: i32 = 1;\n"));
    }
    source.push_str("    return pack(a0, a0, a0);\n}\n");
    let text = compile_source(&source).expect_err("the 21st local must not be allocated");
    assert!(text.contains("spark: out of spark registers"), "{text}");
}

#[test]
fn compilation_is_deterministic() {
    let out = load_fixture("basic.vl");
    let first = spark::compile(&out.unit).expect("first compile");
    let second = spark::compile(&out.unit).expect("second compile");
    assert_eq!(first.to_bytes(), second.to_bytes());
    assert_eq!(first.words(), second.words());
}
