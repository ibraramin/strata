//! `vlang` command line: `check` and `emit-ast`.
//!
//! Exit codes follow the toolchain convention: `0` success, `1` compile diagnostics, `2` CLI usage.
//! This binary is the only place that touches the filesystem.

use std::path::Path;
use std::process::ExitCode;

use vlang::sema::{Options, Rt0};
use vlang::{analyze, dump, SourceProvider, SourceText};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") => run_check(&args[1..]),
        Some("emit-ast") => run_emit_ast(&args[1..]),
        Some("--help" | "-h") => {
            print_usage(false);
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("vlang: unknown command `{other}`");
            print_usage(true);
            ExitCode::from(2)
        }
        None => {
            print_usage(true);
            ExitCode::from(2)
        }
    }
}

fn print_usage(to_stderr: bool) {
    let text = "usage: vlang check [--rt0=halt|kernel] <file.vl>...\n       vlang emit-ast <file.vl>\n";
    if to_stderr {
        eprint!("{text}");
    } else {
        print!("{text}");
    }
}

fn run_check(args: &[String]) -> ExitCode {
    let mut rt0 = Rt0::Halt;
    let mut files: Vec<&str> = Vec::new();
    for arg in args {
        if let Some(value) = arg.strip_prefix("--rt0=") {
            match value {
                "halt" => rt0 = Rt0::Halt,
                "kernel" => rt0 = Rt0::Kernel,
                other => {
                    eprintln!("vlang: invalid value `{other}` for `--rt0` (expected halt|kernel)");
                    return ExitCode::from(2);
                }
            }
        } else if arg.starts_with('-') {
            eprintln!("vlang: unknown flag `{arg}`");
            return ExitCode::from(2);
        } else {
            files.push(arg);
        }
    }
    if files.is_empty() {
        eprintln!("vlang: `check` needs at least one file");
        return ExitCode::from(2);
    }

    let mut roots = Vec::new();
    for file in files {
        match read_root(file) {
            Ok(root) => roots.push(root),
            Err(message) => {
                eprintln!("vlang: {message}");
                return ExitCode::from(1);
            }
        }
    }

    let options = Options { rt0 };
    let mut provider = FsProvider;
    let output = analyze(roots, &mut provider, &options);
    report(&output.sources, &output.diagnostics)
}

fn run_emit_ast(args: &[String]) -> ExitCode {
    let mut files: Vec<&str> = Vec::new();
    for arg in args {
        if arg.starts_with('-') {
            eprintln!("vlang: unknown flag `{arg}`");
            return ExitCode::from(2);
        }
        files.push(arg);
    }
    if files.len() != 1 {
        eprintln!("vlang: `emit-ast` takes exactly one file");
        return ExitCode::from(2);
    }
    let root = match read_root(files[0]) {
        Ok(root) => root,
        Err(message) => {
            eprintln!("vlang: {message}");
            return ExitCode::from(1);
        }
    };
    let mut provider = FsProvider;
    let output = analyze(vec![root], &mut provider, &Options::default());
    if output.diagnostics.iter().any(|d| d.severity == vlang::Severity::Error) {
        return report(&output.sources, &output.diagnostics);
    }
    print!("{}", dump::dump(&output.unit, &output.sources));
    ExitCode::SUCCESS
}

fn report(sources: &vlang::Sources, diagnostics: &[vlang::Diagnostic]) -> ExitCode {
    let mut failed = false;
    for diagnostic in diagnostics {
        eprintln!("{}", sources.render(diagnostic));
        failed |= diagnostic.severity == vlang::Severity::Error;
    }
    if failed { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

fn read_root(path: &str) -> Result<SourceText, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("cannot read `{path}`: {error}"))?;
    let key = std::fs::canonicalize(path)
        .map(|canonical| canonical.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string());
    Ok(SourceText { key, path: path.to_string(), text })
}

/// Filesystem-backed import resolution: imports are relative to the importing file's directory
/// (absolute import paths are accepted too); identity is the canonical path.
struct FsProvider;

impl SourceProvider for FsProvider {
    fn load(&mut self, from_path: &str, import: &str) -> Result<SourceText, String> {
        let base = Path::new(from_path).parent().unwrap_or_else(|| Path::new(""));
        let joined = base.join(import);
        let canonical = std::fs::canonicalize(&joined)
            .map_err(|error| format!("`{}`: {error}", joined.display()))?;
        let text = std::fs::read_to_string(&joined)
            .map_err(|error| format!("`{}`: {error}", joined.display()))?;
        Ok(SourceText {
            key: canonical.to_string_lossy().into_owned(),
            path: joined.to_string_lossy().into_owned(),
            text,
        })
    }
}
