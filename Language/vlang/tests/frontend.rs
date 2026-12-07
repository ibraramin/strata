//! Golden tests for the V-lang frontend.
//!
//! - `tests/frontend/ok/**/*.vl` must check clean (imports resolve through an in-memory provider).
//! - `tests/frontend/err/<name>.vl` + `<name>.expected` assert diagnostics. Expected lines are
//!   PREFIXES of the rendered `path:line:col: error: message` lines (and of `  note:` lines), so
//!   prose may be extended but the stable prefix may not change. Files without a `.expected`
//!   sibling are import helpers and are not analyzed as roots.
//! - `tests/frontend/ast/minimal.ast` pins the `emit-ast` format; two fresh runs must hash equal.
//! - The CLI integration runs the real binary (`CARGO_BIN_EXE_vlang`) for `check` and `emit-ast`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use vlang::sema::{ConstValue, Options, Rt0};
use vlang::{analyze, dump, FrontendOutput, SourceProvider, SourceText};

const FIXTURES: &str = "tests/frontend";

fn repo_root() -> PathBuf {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    loop {
        if dir.join(FIXTURES).is_dir() {
            return dir;
        }
        if !dir.pop() {
            panic!("cannot find `{FIXTURES}` above {}", env!("CARGO_MANIFEST_DIR"));
        }
    }
}

fn fixtures_root(family: &str) -> PathBuf {
    repo_root().join(FIXTURES).join(family)
}

/// In-memory fixture tree: relative path (`ok/minimal.vl` style) → text.
struct Fixture {
    files: BTreeMap<String, String>,
}

impl Fixture {
    fn load(root: &Path) -> Self {
        let mut files = BTreeMap::new();
        collect_vl_files(root, root, &mut files);
        Self { files }
    }

    fn expect(&self, path: &str) -> &str {
        self.files
            .get(path)
            .unwrap_or_else(|| panic!("fixture `{path}` is missing"))
    }
}

fn collect_vl_files(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|error| panic!("read {}: {error}", dir.display()));
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_vl_files(root, &path, out);
        } else if path.extension().is_some_and(|extension| extension == "vl") {
            let relative = path
                .strip_prefix(root)
                .expect("inside root")
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(relative, std::fs::read_to_string(&path).expect("read fixture"));
        }
    }
}

/// Virtual filesystem: imports are resolved by joining names against the importing file's
/// directory. No disk access after discovery, so diagnostics and dumps are CWD-independent.
struct VirtualFs {
    files: BTreeMap<String, String>,
}

impl SourceProvider for VirtualFs {
    fn load(&mut self, from_path: &str, import: &str) -> Result<SourceText, String> {
        let base = match from_path.rsplit_once('/') {
            Some((dir, _)) => dir,
            None => "",
        };
        let path = join_import(base, import)?;
        let text = self
            .files
            .get(&path)
            .cloned()
            .ok_or_else(|| format!("no such fixture `{path}`"))?;
        Ok(SourceText::new(path, text))
    }
}

fn join_import(base: &str, import: &str) -> Result<String, String> {
    if import.starts_with('/') {
        return Err("absolute fixture imports are not supported".to_string());
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in base.split('/').filter(|part| !part.is_empty()).chain(import.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("import escapes the fixture root".to_string());
                }
            }
            other => parts.push(other),
        }
    }
    Ok(parts.join("/"))
}

fn analyze_fixture(fixture: &Fixture, root: &str, options: &Options) -> FrontendOutput {
    let mut provider = VirtualFs { files: fixture.files.clone() };
    let source = SourceText::new(root, fixture.expect(root));
    analyze(vec![source], &mut provider, options)
}

fn rendered(output: &FrontendOutput) -> String {
    output
        .diagnostics
        .iter()
        .map(|diagnostic| output.sources.render(diagnostic))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn ok_fixtures_parse_without_diagnostics() {
    let fixture = Fixture::load(&fixtures_root("ok"));
    for (name, text) in &fixture.files {
        let (tokens, lex_diagnostics) = vlang::lexer::lex(0, text);
        assert!(lex_diagnostics.is_empty(), "`{name}` lex errors: {lex_diagnostics:?}");
        let (_, parse_diagnostics) = vlang::parser::parse(0, &tokens);
        assert!(parse_diagnostics.is_empty(), "`{name}` parse errors: {parse_diagnostics:?}");
    }
}

#[test]
fn ok_fixtures_check_clean() {
    let fixture = Fixture::load(&fixtures_root("ok"));
    assert!(fixture.files.contains_key("minimal.vl"), "canonical gate fixture missing");
    assert_eq!(fixture.files.len(), 10, "the `ok` family is pinned by this count");
    for root in fixture.files.keys() {
        let output = analyze_fixture(&fixture, root, &Options::default());
        assert!(
            output.diagnostics.is_empty(),
            "`{root}` must check clean, got:\n{}",
            rendered(&output)
        );
    }
}

#[test]
fn err_fixtures_match_goldens() {
    let root_dir = fixtures_root("err");
    let fixture = Fixture::load(&root_dir);
    let mut golden_count = 0;
    for entry in std::fs::read_dir(&root_dir).expect("read err dir") {
        let path = entry.expect("dir entry").path();
        if path.extension().is_none_or(|extension| extension != "expected") {
            continue;
        }
        golden_count += 1;
        let expected_path = path.to_string_lossy().into_owned();
        let expected_text = std::fs::read_to_string(&path).expect("read golden");
        let source_name = path
            .file_stem()
            .expect("stem")
            .to_string_lossy()
            .into_owned()
            + ".vl";
        let output = analyze_fixture(&fixture, &source_name, &Options::default());
        let actual: Vec<String> = output
            .diagnostics
            .iter()
            .flat_map(|diagnostic| {
                output
                    .sources
                    .render(diagnostic)
                    .lines()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect();
        let expected: Vec<String> = expected_text
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_string)
            .collect();
        assert_eq!(
            actual.len(),
            expected.len(),
            "`{expected_path}`: expected {} diagnostic line(s), got {}: {actual:#?}",
            expected.len(),
            actual.len()
        );
        for (index, (expected_line, actual_line)) in expected.iter().zip(actual.iter()).enumerate() {
            assert!(
                actual_line.starts_with(expected_line.as_str()),
                "`{expected_path}` line {}: expected prefix `{expected_line}`, got `{actual_line}`",
                index + 1
            );
        }
    }
    assert_eq!(golden_count, 37, "the `err` golden family is pinned by this count");
}

#[test]
fn emit_ast_is_deterministic_and_matches_the_golden() {
    let fixture = Fixture::load(&fixtures_root("ok"));
    let first = analyze_fixture(&fixture, "minimal.vl", &Options::default());
    let second = analyze_fixture(&fixture, "minimal.vl", &Options::default());
    assert!(first.diagnostics.is_empty(), "{}", rendered(&first));
    let dump_a = dump::dump(&first.unit, &first.sources);
    let dump_b = dump::dump(&second.unit, &second.sources);
    assert_eq!(dump_a, dump_b, "emit-ast must be byte-identical across runs");
    assert_eq!(fnv1a(dump_a.as_bytes()), fnv1a(dump_b.as_bytes()));

    let golden_path = fixtures_root("ast").join("minimal.ast");
    let golden = std::fs::read_to_string(&golden_path).expect("read ast golden");
    assert_eq!(dump_a, golden, "emit-ast output drifted from `tests/frontend/ast/minimal.ast`");
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[test]
fn struct_layout_is_exact() {
    let fixture = Fixture::load(&fixtures_root("ok"));
    let output = analyze_fixture(&fixture, "structs.vl", &Options::default());
    assert!(output.diagnostics.is_empty(), "{}", rendered(&output));

    let inner = output.checked.layouts.get("Inner").expect("Inner layout");
    assert_eq!((inner.size, inner.align), (4, 2));
    assert_eq!(inner.offset_of("byte"), Some(0));
    assert_eq!(inner.offset_of("wide"), Some(2));

    let outer = output.checked.layouts.get("Outer").expect("Outer layout");
    assert_eq!((outer.size, outer.align), (16, 4));
    assert_eq!(outer.offset_of("flag"), Some(0));
    assert_eq!(outer.offset_of("inner"), Some(2));
    assert_eq!(outer.offset_of("ptr"), Some(8));
    assert_eq!(outer.offset_of("pair"), Some(12));
}

#[test]
fn constants_are_folded() {
    let fixture = Fixture::load(&fixtures_root("ok"));
    let minimal = analyze_fixture(&fixture, "minimal.vl", &Options::default());
    assert!(minimal.diagnostics.is_empty(), "{}", rendered(&minimal));
    assert_eq!(minimal.checked.constants["N"], ConstValue::Int(4));
    assert_eq!(minimal.checked.constants["MASK"], ConstValue::Int(0x00FF_00FF));
    assert_eq!(minimal.checked.entry.as_deref(), Some("main"));

    let types = analyze_fixture(&fixture, "types.vl", &Options::default());
    assert!(types.diagnostics.is_empty(), "{}", rendered(&types));
    assert_eq!(types.checked.constants["PAIR_SIZE"], ConstValue::Int(8));
    assert_eq!(types.checked.constants["PAIR_ALIGN"], ConstValue::Int(4));
    assert_eq!(types.checked.constants["PTR_ARRAY"], ConstValue::Int(16));
    assert_eq!(types.checked.statics["SIGNED"], ConstValue::Int(-7));
    assert_eq!(types.checked.statics["WIDE"], ConstValue::Int(0xFFFF));
}

#[test]
fn imports_are_deduplicated_and_resolved_depth_first() {
    let fixture = Fixture::load(&fixtures_root("ok"));
    let output = analyze_fixture(&fixture, "imports/main.vl", &Options::default());
    assert!(output.diagnostics.is_empty(), "{}", rendered(&output));
    let paths: Vec<&str> = output
        .sources
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(
        paths,
        vec!["imports/main.vl", "imports/a.vl", "imports/b.vl", "imports/c.vl"],
        "depth-first order"
    );
    assert_eq!(output.sources.len(), 4, "the diamond must load `a.vl` exactly once");
}

#[test]
fn import_depth_is_capped() {
    struct Chain;
    impl SourceProvider for Chain {
        fn load(&mut self, from_path: &str, _import: &str) -> Result<SourceText, String> {
            let level: usize = from_path
                .strip_prefix('f')
                .and_then(|rest| rest.strip_suffix(".vl"))
                .and_then(|digits| digits.parse().ok())
                .unwrap_or(0);
            let next = level + 1;
            Ok(SourceText::new(
                format!("f{next}.vl"),
                format!("import \"f{next}.vl\";\n"),
            ))
        }
    }
    let mut provider = Chain;
    let root = SourceText::new("f0.vl", "import \"f1.vl\";\n");
    let output = analyze(vec![root], &mut provider, &Options::default());
    assert!(
        output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic
                .message
                .starts_with("import nesting exceeds the depth limit")),
        "unexpected diagnostics: {}",
        rendered(&output)
    );
}

#[test]
fn multi_file_ast_dump_is_stable() {
    let fixture = Fixture::load(&fixtures_root("ok"));
    let output = analyze_fixture(&fixture, "imports/main.vl", &Options::default());
    assert!(output.diagnostics.is_empty(), "{}", rendered(&output));
    let text = dump::dump(&output.unit, &output.sources);
    let golden = std::fs::read_to_string(fixtures_root("ast").join("imports.ast"))
        .expect("read multi-file ast golden");
    assert_eq!(text, golden, "multi-file emit-ast drifted from the golden");
}

/// Kernel-mode entry validation is a distinct rule set; keep it in one focused test.
#[test]
fn kernel_entry_rules_are_enforced() {
    struct NoImports;
    impl SourceProvider for NoImports {
        fn load(&mut self, _from: &str, import: &str) -> Result<SourceText, String> {
            Err(format!("no such fixture `{import}`"))
        }
    }

    let source = SourceText::new("kernel.vl", "#[entry]\nfn kmain() -> void {\n    return;\n}\n");
    let mut provider = NoImports;
    let kernel = analyze(vec![source.clone()], &mut provider, &Options { rt0: Rt0::Kernel });
    assert!(kernel.diagnostics.is_empty(), "{}", rendered(&kernel));
    assert_eq!(kernel.checked.entry.as_deref(), Some("kmain"));

    let mut provider = NoImports;
    let halt = analyze(vec![source], &mut provider, &Options::default());
    assert!(
        halt.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("must be named `main`")),
        "halt mode must reject kmain as the entry: {}",
        rendered(&halt)
    );

    // The CLI flag must select the same contract.
    let binary = env!("CARGO_BIN_EXE_vlang");
    let fixture = fixtures_root("ok-kernel").join("kmain.vl");
    let kernel = Command::new(binary)
        .args(["check", "--rt0=kernel"])
        .arg(&fixture)
        .output()
        .expect("run kernel check");
    assert!(
        kernel.status.success(),
        "`--rt0=kernel` must accept kmain: {}",
        String::from_utf8_lossy(&kernel.stderr)
    );
    let rejected = Command::new(binary).arg("check").arg(&fixture).output().expect("run check");
    assert_eq!(rejected.status.code(), Some(1), "halt mode must reject kmain");
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("must be named `main`"));
}

#[test]
fn repeated_analysis_is_byte_identical() {
    let fixture = Fixture::load(&fixtures_root("err"));
    let first = analyze_fixture(&fixture, "type_mismatch.vl", &Options::default());
    let second = analyze_fixture(&fixture, "type_mismatch.vl", &Options::default());
    assert_eq!(rendered(&first), rendered(&second));
}

#[test]
fn missing_import_is_reported() {
    struct MissingImport;
    impl SourceProvider for MissingImport {
        fn load(&mut self, _from: &str, _import: &str) -> Result<SourceText, String> {
            Err("not found".to_string())
        }
    }
    let source = SourceText::new("main.vl", "import \"lib.vl\";\nfn main() -> i32 { return 0; }\n");
    let mut provider = MissingImport;
    let output = analyze(vec![source], &mut provider, &Options::default());
    let rendered = rendered(&output);
    assert!(
        rendered.contains("main.vl:1:1: error: cannot resolve import \"lib.vl\":"),
        "unexpected diagnostics: {rendered}"
    );
}

#[test]
fn cli_check_and_emit_ast_work() {
    let minimal = fixtures_root("ok").join("minimal.vl");
    let binary = env!("CARGO_BIN_EXE_vlang");

    let check = Command::new(binary).arg("check").arg(&minimal).output().expect("run check");
    assert!(
        check.status.success(),
        "`vlang check` failed: {}",
        String::from_utf8_lossy(&check.stderr)
    );

    let first = Command::new(binary).arg("emit-ast").arg(&minimal).output().expect("run emit-ast");
    let second = Command::new(binary).arg("emit-ast").arg(&minimal).output().expect("run emit-ast");
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    assert!(second.status.success(), "{}", String::from_utf8_lossy(&second.stderr));
    assert_eq!(first.stdout, second.stdout, "emit-ast must be stable across processes");
    let text = String::from_utf8(first.stdout).expect("utf-8 dump");
    assert!(text.starts_with("vlang ast v1\n"));
    assert!(text.contains("fn main() -> i32 {"));

    let bad = fixtures_root("err").join("type_mismatch.vl");
    let rejected = Command::new(binary).arg("check").arg(&bad).output().expect("run check");
    assert_eq!(rejected.status.code(), Some(1), "a type error must exit 1");
    assert!(String::from_utf8_lossy(&rejected.stderr).contains(": error: "));

    let usage = Command::new(binary).arg("frobnicate").output().expect("run usage");
    assert_eq!(usage.status.code(), Some(2), "unknown command must exit 2");

    // The real filesystem provider: relative import resolution and a cycle through real paths.
    let imports = fixtures_root("ok").join("imports").join("main.vl");
    let via_fs = Command::new(binary).arg("check").arg(&imports).output().expect("run fs check");
    assert!(
        via_fs.status.success(),
        "`vlang check` over the real import graph failed: {}",
        String::from_utf8_lossy(&via_fs.stderr)
    );
    let cycle = fixtures_root("err").join("cycle_a.vl");
    let cycle_out = Command::new(binary).arg("check").arg(&cycle).output().expect("run cycle");
    assert_eq!(cycle_out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&cycle_out.stderr).contains("import cycle"));

    // Usage branches all exit 2 (or 0 for --help).
    let help = Command::new(binary).arg("--help").output().expect("run help");
    assert_eq!(help.status.code(), Some(0));
    for args in [
        vec!["check"],
        vec!["check", "--rt0=spark", "x.vl"],
        vec!["emit-ast", "a.vl", "b.vl"],
    ] {
        let out = Command::new(binary).args(&args).output().expect("run usage branch");
        assert_eq!(out.status.code(), Some(2), "`{args:?}` must be a usage error");
    }
}
