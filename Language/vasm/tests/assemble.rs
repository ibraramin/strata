//! Assembler conformance: pseudo expansions, directives, `--base` biasing, includes, diagnostics.

mod common;

use common::{assemble_image, assemble_words, enc_b, enc_i, enc_j, enc_r, enc_s, enc_u, li_words, op};
use vasm::{IncludeFile, IncludeResolver, assemble, assemble_named};

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[test]
fn li_expansion_is_exact_for_edge_constants() {
    // Bits 11, 27 and 31; low-12 = 0x800 and 0xFFFF; zero; small; mixed.
    let values = [
        0x8000_0800u32,
        0x8000_0000,
        0xFFFF_FFFF,
        0x0000_0800,
        0xFFFF_F800,
        0x0000_0000,
        0x0000_0005,
        0x1234_5678,
        0x0800_0800,
        0x0000_0FFF,
    ];
    for value in values {
        let source = format!("li a0, {value:#x}");
        assert_eq!(
            assemble_words(&source, 0),
            li_words(4, value),
            "li a0, {value:#010x}"
        );
    }
    assert_eq!(assemble_words("li a0, -1", 0), li_words(4, 0xFFFF_FFFF));
    assert_eq!(assemble_words("li a0, 0xFFFFFFF", 0), li_words(4, 0x0FFF_FFFF));
}

#[test]
fn pseudo_expansions_are_exact() {
    assert_eq!(assemble_words("nop", 0), vec![enc_i(op::ADDI, 0, 0, 0)]);
    assert_eq!(assemble_words("mv a0, a1", 0), vec![enc_i(op::ADDI, 4, 5, 0)]);
    assert_eq!(assemble_words("not a0, a1", 0), vec![enc_i(op::XORI, 4, 5, 0xFFFF)]);
    assert_eq!(assemble_words("neg a0, a1", 0), vec![enc_r(op::ALU_R, 4, 0, 5, 1)]);
    assert_eq!(assemble_words("jr a0", 0), vec![enc_i(op::JALR, 0, 4, 0)]);
    assert_eq!(assemble_words("ret", 0), vec![enc_i(op::JALR, 0, 1, 0)]);
    assert_eq!(
        assemble_words("j target\ntarget:\nhalt", 0),
        vec![enc_j(op::JAL, 0, 4), enc_i(op::HALT, 0, 0, 0)]
    );
    assert_eq!(
        assemble_words("call target\ntarget:\nhalt", 0),
        vec![enc_j(op::JAL, 1, 4), enc_i(op::HALT, 0, 0, 0)]
    );
    assert_eq!(
        assemble_words("beqz a0, target\ntarget:\nhalt", 0),
        vec![enc_b(op::BEQ, 4, 0, 4), enc_i(op::HALT, 0, 0, 0)]
    );
    assert_eq!(
        assemble_words("bnez a0, target\ntarget:\nhalt", 0),
        vec![enc_b(op::BNE, 4, 0, 4), enc_i(op::HALT, 0, 0, 0)]
    );
    // Numeric control-transfer operands are byte offsets (the disassembler's spelling).
    assert_eq!(assemble_words("j +8", 0), vec![enc_j(op::JAL, 0, 8)]);
    assert_eq!(assemble_words("j -4", 0), vec![enc_j(op::JAL, 0, 0x1F_FFFC)]);
}

#[test]
fn la_is_base_biased_and_omits_ori_at_zero_low_bits() {
    let source = "_start:\ntarget:\n    la a0, target\n    halt\n";
    let image = assemble_image(source, 0x0010_0000);
    assert_eq!(image.entry, 0x0010_0000);
    assert_eq!(image.load_addr, 0x0010_0000);
    assert_eq!(image.stack_top, 0x0011_0000);
    assert_eq!(
        assemble_words(source, 0x0010_0000),
        vec![enc_u(op::LUI, 4, 0x100), enc_i(op::HALT, 0, 0, 0)]
    );
}

#[test]
fn la_to_forward_label_with_nonzero_low_bits_emits_two_words() {
    let source = "\
_start:
    la a0, far
    halt
.org 0x1008
far:
    halt
";
    let image = assemble_image(source, 0x0010_0000);
    assert_eq!(u32_at(&image.payload, 0), enc_u(op::LUI, 4, 0x101));
    assert_eq!(u32_at(&image.payload, 4), enc_i(op::ORI, 4, 4, 8));
    assert_eq!(u32_at(&image.payload, 8), enc_i(op::HALT, 0, 0, 0));
    // .org 0x1008 biases the label to base + 0x1008 = 0x0010_1008.
    assert_eq!(image.payload.len(), 0x1008 + 4);
    let materialized = ((u32_at(&image.payload, 0) & 0xF_FFFF) << 12) | (u32_at(&image.payload, 4) & 0xFFF);
    assert_eq!(materialized, 0x0010_1008);
}

#[test]
fn base_biasing_applies_to_labels_org_and_the_header() {
    let source = "_start:\n    .word target\n.org 0x40\ntarget:\n    .byte 1\n";
    let image = assemble_image(source, 0x0020_0000);
    assert_eq!(u32_at(&image.payload, 0), 0x0020_0040);
    assert_eq!(image.payload[0x40], 1);
    assert_eq!(image.payload.len(), 0x41);
    assert_eq!(image.entry, 0x0020_0000);
    assert_eq!(image.load_addr, 0x0020_0000);
    assert_eq!(image.stack_top, 0x0021_0000);
}

#[test]
fn entry_defaults_to_base_without_a_start_label() {
    let image = assemble_image("    halt\n", 0x0020_0000);
    assert_eq!(image.entry, 0x0020_0000);
}

#[test]
fn directives_emit_exact_bytes_with_auto_alignment() {
    let source = "\
_start:
.byte 1, 0xFF
.half 0x1234
.word 0xDEADBEEF
.ascii \"ab\"
.asciz \"c\"
.space 3, 0xAA
";
    let image = assemble_image(source, 0);
    assert_eq!(
        image.payload,
        vec![
            0x01, 0xFF, // .byte
            0x34, 0x12, // .half
            0xEF, 0xBE, 0xAD, 0xDE, // .word
            0x61, 0x62, // .ascii "ab"
            0x63, 0x00, // .asciz "c"
            0xAA, 0xAA, 0xAA, // .space 3, 0xAA
        ]
    );
    assert_eq!(image.entry, 0);

    let padded = assemble_image(
        "_start:\n.byte 1\n.half 0x1234\n.byte 2\n.word 0x11223344\n",
        0,
    );
    assert_eq!(
        padded.payload,
        vec![1, 0, 0x34, 0x12, 2, 0, 0, 0, 0x44, 0x33, 0x22, 0x11]
    );
}

#[test]
fn equ_and_set_resolve_constants() {
    let source = "\
.equ COUNT, 3
_start:
    li t0, COUNT
.set LIMIT, 5
    li t1, LIMIT
.set LIMIT, 7
    li t2, LIMIT
";
    let mut expected = Vec::new();
    expected.extend(li_words(8, 3));
    expected.extend(li_words(9, 5));
    expected.extend(li_words(10, 7));
    assert_eq!(assemble_words(source, 0), expected);
}

#[test]
fn equ_may_reference_a_forward_label_through_the_layout_fixpoint() {
    let source = "\
_start:
    li t0, here
here:
    halt
";
    assert_eq!(
        assemble_words(source, 0),
        vec![
            enc_u(op::LUI, 8, 0),
            enc_i(op::ORI, 8, 8, 8),
            enc_i(op::HALT, 0, 0, 0)
        ]
    );

    let source = "\
_start:
.equ TARGET, later
    li t0, TARGET
    halt
later:
    halt
";
    assert_eq!(
        assemble_words(source, 0),
        vec![
            enc_u(op::LUI, 8, 0),
            enc_i(op::ORI, 8, 8, 12),
            enc_i(op::HALT, 0, 0, 0),
            enc_i(op::HALT, 0, 0, 0)
        ]
    );
}

struct MapResolver {
    files: Vec<(&'static str, &'static str)>,
    last_from: Option<String>,
}

impl IncludeResolver for MapResolver {
    fn resolve(&mut self, requested: &str, from: &str) -> Result<IncludeFile, String> {
        self.last_from = Some(from.to_string());
        self.files
            .iter()
            .find(|(name, _)| *name == requested)
            .map(|(name, text)| IncludeFile {
                name: (*name).to_string(),
                text: (*text).to_string(),
            })
            .ok_or_else(|| format!("no such file: {requested}"))
    }
}

#[test]
fn include_is_resolved_through_the_injected_resolver() {
    let mut resolver = MapResolver {
        files: vec![("lib.s", "    li a0, 7\n")],
        last_from: None,
    };
    let image = assemble_named("main.s", "    .include \"lib.s\"\n    halt\n", 0, &mut resolver)
        .expect("assembles");
    assert_eq!(
        image
            .payload
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect::<Vec<_>>(),
        vec![
            enc_u(op::LUI, 4, 0),
            enc_i(op::ORI, 4, 4, 7),
            enc_i(op::HALT, 0, 0, 0)
        ]
    );
    assert_eq!(resolver.last_from.as_deref(), Some("main.s"));

    let mut resolver = MapResolver {
        files: Vec::new(),
        last_from: None,
    };
    let errors = assemble_named("main.s", ".include \"missing.s\"\n", 0, &mut resolver)
        .expect_err("must fail");
    assert_eq!(errors[0].file, "main.s");
    assert_eq!(errors[0].line, 1);
    assert!(errors[0].message.contains("cannot include"));
}

#[test]
fn plain_assemble_rejects_includes() {
    let errors = assemble(".include \"x.s\"\n", 0).expect_err("must fail");
    assert!(errors[0].message.contains("needs a resolver"));
}

#[test]
fn diagnostics_carry_file_line_and_column() {
    let errors = assemble("bogus\n", 0).expect_err("must fail");
    assert_eq!(errors[0].file, "<source>");
    assert_eq!(errors[0].line, 1);
    assert_eq!(errors[0].column, 1);
    assert!(errors[0].render().starts_with("<source>:1:1:"));
    assert!(errors[0].message.contains("unknown instruction"));

    let errors = assemble("addi a0, a1, 70000\n", 0).expect_err("must fail");
    assert!(errors[0].message.contains("16-bit"));

    let errors = assemble("slli a0, a1, 32\n", 0).expect_err("must fail");
    assert!(errors[0].message.contains("0..=31"));

    let errors = assemble("dup:\ndup:\n", 0).expect_err("must fail");
    assert!(errors.iter().any(|error| error.message.contains("duplicate symbol")));

    let errors = assemble(".org 4\n.org 0\n", 0).expect_err("must fail");
    assert!(errors.iter().any(|error| error.message.contains("move forward")));

    let errors = assemble("la a0, missing\n", 0).expect_err("must fail");
    assert!(errors.iter().any(|error| error.message.contains("unknown symbol")));

    let errors = assemble("beq a0, a1, missing\n", 0).expect_err("must fail");
    assert!(errors.iter().any(|error| error.message.contains("unknown symbol")));

    let errors = assemble("addi a0, a0\n", 0).expect_err("must fail");
    assert!(errors.iter().any(|error| error.message.contains("operand")));
}

#[test]
fn branch_and_jal_ranges_are_enforced_with_distance() {
    let errors = assemble(
        "_start:\n    beq a0, a1, far\n    .space 32768\nfar:\n    halt\n",
        0,
    )
    .expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("bytes away")),
        "{errors:?}"
    );

    let errors = assemble(
        "_start:\n    jal ra, far\n    .space 1048576\nfar:\n    halt\n",
        0,
    )
    .expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("bytes away")),
        "{errors:?}"
    );

    let errors = assemble("_start:\n    beq a0, a1, 6\n", 0).expect_err("must fail");
    assert!(errors.iter().any(|error| error.message.contains("multiple of 4")));
}

#[test]
fn stack_top_rules_follow_the_abi() {
    assert_eq!(assemble_image("    halt\n", 0).stack_top, 0x000F_0000);
    assert_eq!(
        assemble_image("    halt\n", 0x0010_0000).stack_top,
        0x0011_0000
    );
}

#[test]
fn scalar_instruction_encodings_match_the_isa() {
    assert_eq!(
        assemble_words("add a0, a1, a2", 0),
        vec![enc_r(op::ALU_R, 4, 5, 6, 0)]
    );
    assert_eq!(
        assemble_words("addi a0, a1, -4", 0),
        vec![enc_i(op::ADDI, 4, 5, 0xFFFC)]
    );
    assert_eq!(
        assemble_words("slli a0, a1, 31", 0),
        vec![enc_i(op::SLLI, 4, 5, 31)]
    );
    assert_eq!(
        assemble_words("lui a0, 0xFFFFF", 0),
        vec![enc_u(op::LUI, 4, 0xF_FFFF)]
    );
    assert_eq!(
        assemble_words("auipc a0, 1", 0),
        vec![enc_u(op::AUIPC, 4, 1)]
    );
    assert_eq!(
        assemble_words("lw a0, -4(sp)", 0),
        vec![enc_i(op::LW, 4, 2, 0xFFFC)]
    );
    assert_eq!(
        assemble_words("sw a0, 8(sp)", 0),
        vec![enc_s(op::SW, 4, 2, 8)]
    );
    assert_eq!(
        assemble_words("jalr a0, a1, 12", 0),
        vec![enc_i(op::JALR, 4, 5, 12)]
    );
    assert_eq!(
        assemble_words("jalr a0, 12(a1)", 0),
        vec![enc_i(op::JALR, 4, 5, 12)]
    );
    assert_eq!(
        assemble_words("csrrw a0, mstatus, a1", 0),
        vec![enc_i(op::CSRRW, 4, 5, 0x300)]
    );
    assert_eq!(
        assemble_words("csrrsi a0, mie, 3", 0),
        vec![enc_i(op::CSRRSI, 4, 3, 0x304)]
    );
    assert_eq!(assemble_words("ecall", 0), vec![op::ECALL << 26]);
    assert_eq!(assemble_words("mret", 0), vec![op::MRET << 26]);
    assert_eq!(assemble_words("ebreak", 0), vec![op::EBREAK << 26]);
    assert_eq!(assemble_words("wfi", 0), vec![op::WFI << 26]);
    assert_eq!(assemble_words("halt", 0), vec![op::HALT << 26]);
    assert_eq!(
        assemble_words("bltu a0, a1, -4", 0),
        vec![enc_b(op::BLTU, 4, 5, 0xFFFC)]
    );
}

#[test]
fn global_is_accepted_and_expressions_use_the_documented_precedence() {
    let words = assemble_words(
        ".global _start\n_start:\n    addi a0, zero, 2 + 3 * 4\n    addi a1, zero, (2 + 3) * 4\n",
        0,
    );
    assert_eq!(words[0], enc_i(op::ADDI, 4, 0, 14));
    assert_eq!(words[1], enc_i(op::ADDI, 5, 0, 20));

    let words = assemble_words("    li a0, 1 << 5 | 3\n", 0);
    assert_eq!(words, li_words(4, 35));

    let words = assemble_words("    li a0, 0xFF & 0x0F ^ 0x30\n", 0);
    assert_eq!(words, li_words(4, 0x3F));
}

#[test]
fn trailing_data_does_not_hide_bytes() {
    let image = assemble_image("_start:\n.byte 1\n", 0);
    assert_eq!(image.payload, vec![1]);
}

struct CycleResolver;

impl IncludeResolver for CycleResolver {
    fn resolve(&mut self, requested: &str, _from: &str) -> Result<IncludeFile, String> {
        Ok(IncludeFile {
            name: requested.to_string(),
            text: format!(".include \"{requested}\"\n"),
        })
    }
}

#[test]
fn include_cycles_are_rejected() {
    let mut resolver = CycleResolver;
    let errors = assemble_named("a.s", ".include \"a.s\"\n", 0, &mut resolver)
        .expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("include cycle")),
        "{errors:?}"
    );
}

#[test]
fn diagnostics_inside_an_included_file_name_that_file() {
    let mut resolver = MapResolver {
        files: vec![("lib.s", "bogus\n")],
        last_from: None,
    };
    let errors = assemble_named("main.s", ".include \"lib.s\"\n", 0, &mut resolver)
        .expect_err("must fail");
    assert_eq!(errors[0].file, "lib.s");
    assert_eq!(errors[0].line, 1);
}

#[test]
fn align_pads_to_the_requested_boundary() {
    let image = assemble_image("_start:\n.byte 1\n.align 8\n.byte 2\n", 0);
    assert_eq!(image.payload, vec![1, 0, 0, 0, 0, 0, 0, 0, 2]);

    let errors = assemble(".align 3\n", 0).expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("power of two")),
        "{errors:?}"
    );

    let errors = assemble(".align 2097152\n", 0).expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("2^20")),
        "{errors:?}"
    );
}

#[test]
fn duplicate_equ_is_an_error_and_set_is_not() {
    let errors = assemble(".equ X, 1\n.equ X, 2\n", 0).expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("duplicate symbol")),
        "{errors:?}"
    );
    assert_eq!(
        assemble_words(".set X, 1\n.set X, 2\nli a0, X\n", 0),
        li_words(4, 2)
    );
}

#[test]
fn layout_directives_reject_label_derived_operands() {
    let errors = assemble("start:\n.org start\n", 0).expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("constant expression")),
        "{errors:?}"
    );

    let errors = assemble("_start:\n.space 4, near\nnear:\n.byte 1\n", 0)
        .expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("constant expression")),
        "{errors:?}"
    );
}

#[test]
fn containers_range_check_32_bit() {
    for (source, needle) in [
        ("li a0, 0x1_0000_0000\n", "32-bit"),
        (".word 0x1_0000_0000\n", "32-bit"),
        (".byte 256\n", "byte"),
        (".half 65536\n", "halfword"),
        (".space -1\n", "negative"),
        ("lui a0, 0x100000\n", "20-bit"),
        ("auipc a0, -1\n", "20-bit"),
    ] {
        let errors = match assemble(source, 0) {
            Ok(_) => panic!("`{source}` must fail"),
            Err(errors) => errors,
        };
        assert!(
            errors.iter().any(|error| error.message.contains(needle)),
            "`{source}`: {errors:?}"
        );
    }
}

#[test]
fn label_differences_are_constants() {
    // `end - start` is a byte distance, not an address: `.space` must accept it.
    let image = assemble_image(
        "_start:\n.org 0x10\nstart:\n.byte 1, 2\nend:\n.space (end - start)\n",
        0,
    );
    assert_eq!(image.payload.len(), 0x14);
    assert_eq!(&image.payload[0x10..0x12], &[1, 2]);
    assert_eq!(&image.payload[0x12..0x14], &[0, 0]);

    // The same applies with a non-zero base: the base cancels in the difference.
    let image = assemble_image(
        "_start:\nstart:\n.byte 1, 2\nend:\n.space (end - start)\n",
        0x0020_0000,
    );
    assert_eq!(image.payload.len(), 4);
}

struct DeepResolver {
    count: usize,
}

impl IncludeResolver for DeepResolver {
    fn resolve(&mut self, _requested: &str, _from: &str) -> Result<IncludeFile, String> {
        self.count += 1;
        Ok(IncludeFile {
            name: format!("f{}.s", self.count),
            text: String::from(".include \"next.s\"\n"),
        })
    }
}

#[test]
fn include_depth_is_bounded() {
    let mut resolver = DeepResolver { count: 0 };
    let errors = assemble_named("root.s", ".include \"next.s\"\n", 0, &mut resolver)
        .expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("depth")),
        "{errors:?}"
    );
}

#[test]
fn expression_precedence_and_nesting_are_bounded() {
    // Shift binds looser than addition (documented table): (1 + 2) << 3.
    assert_eq!(assemble_words("li a0, 1 + 2 << 3\n", 0), li_words(4, 24));
    // Modulo is truncating on signed values.
    assert_eq!(assemble_words("li a0, -7 % 3\n", 0), li_words(4, (-1i32) as u32));

    let source = format!("li a0, {}1{}\n", "(".repeat(100), ")".repeat(100));
    let errors = assemble(&source, 0).expect_err("must fail");
    assert!(
        errors.iter().any(|error| error.message.contains("nesting")),
        "{errors:?}"
    );
}
