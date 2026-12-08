//! `vrun test` — runs the `.s` conformance corpus.
//!
//! A case is `<name>.s` plus:
//! - `<name>.out` — the exact expected UART transcript (missing = empty),
//! - `<name>.exit` — the expected process exit code, 0 or 1 (missing = 0),
//! - `<name>.keys` — optional `--keys` preload, written with the same escapes as the CLI flag
//!   (missing = empty queue).
//!
//! The corpus directory is `tests/conformance` at the repository root; it is located by walking up
//! from the current working directory, so `cargo test -p vrun` and a manual `vrun test` from any
//! subdirectory both work.

use std::fs;
use std::path::{Path, PathBuf};

use vasm::assemble_named;

use crate::loader;
use crate::resolver::FsResolver;
use crate::runner::{self, RunConfig};

/// One conformance case.
struct Case {
    stem: String,
    source: PathBuf,
    expected_out: PathBuf,
    expected_exit: PathBuf,
    expected_keys: PathBuf,
}

/// Walks up from the current directory looking for `tests/conformance`.
pub fn locate() -> Option<PathBuf> {
    let mut directory = std::env::current_dir().ok()?;
    loop {
        let candidate = directory.join("tests").join("conformance");
        if candidate.is_dir() {
            return Some(candidate);
        }
        if !directory.pop() {
            return None;
        }
    }
}

fn escape(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &byte in bytes {
        match byte {
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7E => out.push(char::from(byte)),
            _ => out.push_str(&format!("\\x{byte:02x}")),
        }
    }
    out
}

fn load_cases(directory: &Path) -> Result<Vec<Case>, String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot read `{}`: {error}", directory.display()))?;
    let mut cases = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read `{}`: {error}", directory.display()))?;
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "s") {
            continue;
        }
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let with_extension = |name: &str, extension: &str| {
            let mut path = directory.join(name);
            path.set_extension(extension);
            path
        };
        cases.push(Case {
            source: path.clone(),
            expected_out: with_extension(&stem, "out"),
            expected_exit: with_extension(&stem, "exit"),
            expected_keys: with_extension(&stem, "keys"),
            stem,
        });
    }
    cases.sort_by(|left, right| left.stem.cmp(&right.stem));
    Ok(cases)
}

/// Reads the optional `<name>.keys` script (same escape syntax as the `--keys` CLI flag).
///
/// The file's trailing whitespace is dropped (editors add a newline); a scripted trailing newline or
/// space must be written as `\n`/`\x20`, the same escape convention as the CLI flag.
fn case_keys(case: &Case) -> Result<Vec<u8>, String> {
    match fs::read_to_string(&case.expected_keys) {
        Ok(text) => crate::keys::parse(text.trim_end())
            .map_err(|error| format!("`{}`: {error}", case.expected_keys.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!(
            "cannot read `{}`: {error}",
            case.expected_keys.display()
        )),
    }
}

fn run_case(case: &Case) -> Result<(u64, u64), String> {
    let source = fs::read_to_string(&case.source)
        .map_err(|error| format!("cannot read `{}`: {error}", case.source.display()))?;
    let mut resolver = FsResolver;
    let image = assemble_named(
        &case.source.display().to_string(),
        &source,
        0,
        &mut resolver,
    )
    .map_err(|errors| {
        let mut detail = String::from("assembly failed:");
        for error in &errors {
            detail.push_str("\n  ");
            detail.push_str(&error.render());
        }
        detail
    })?;
    let keys = case_keys(case)?;
    let mut machine = loader::boot(&image, vdev::TICK_INSTRS_DEFAULT, &keys, &[])
        .map_err(|error| format!("cannot boot: {error}"))?;
    let outcome = runner::run(&mut machine, &RunConfig::default())
        .map_err(|error| format!("run failed: {error}"))?;

    let expected_out = match fs::read(&case.expected_out) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            return Err(format!(
                "cannot read `{}`: {error}",
                case.expected_out.display()
            ));
        }
    };
    let expected_exit = match fs::read_to_string(&case.expected_exit) {
        Ok(text) => text.trim().parse::<u8>().map_err(|error| {
            format!(
                "`{}` must contain 0 or 1: {error}",
                case.expected_exit.display()
            )
        })?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
        Err(error) => {
            return Err(format!(
                "cannot read `{}`: {error}",
                case.expected_exit.display()
            ));
        }
    };
    if outcome.exit_code != expected_exit {
        return Err(format!(
            "expected exit {expected_exit}, got {} ({})",
            outcome.exit_code,
            outcome.diagnostic.as_deref().unwrap_or("no diagnostic")
        ));
    }
    if outcome.transcript != expected_out {
        return Err(format!(
            "transcript mismatch:\n  expected \"{}\"\n  actual   \"{}\"",
            escape(&expected_out),
            escape(&outcome.transcript)
        ));
    }
    Ok((outcome.steps, outcome.fetched))
}

/// Runs every case, printing one `PASS`/`FAIL` line per case. Returns `(passed, failed)`.
pub fn run(directory: &Path) -> Result<(usize, usize), String> {
    let cases = load_cases(directory)?;
    if cases.is_empty() {
        return Err(format!(
            "no `.s` conformance cases in `{}`",
            directory.display()
        ));
    }
    let mut passed = 0;
    let mut failed = 0;
    for case in &cases {
        match run_case(case) {
            Ok((steps, fetched)) => {
                passed += 1;
                println!("PASS {} ({steps} steps, {fetched} instructions)", case.stem);
            }
            Err(detail) => {
                failed += 1;
                println!("FAIL {}: {detail}", case.stem);
            }
        }
    }
    println!(
        "{passed} passed, {failed} failed ({} case(s))",
        passed + failed
    );
    Ok((passed, failed))
}
