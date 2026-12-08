//! `vrun lang build` — compile V-lang to a `.vbin` (ABI §5, LANGUAGE §7).
//!
//! The toolchain surface is frozen by `docs/specs/ABI.md` §5:
//!
//! ```text
//! vrun lang build <main.vl> -o <out.vbin> [--base ADDR] [--rt0=halt|kernel]
//!                 [--emit=asm|ir|ast] [--target=cpu|spark]
//! ```
//!
//! `--target=spark` compiles the one `shade` function of a shader source to raw spark bytecode
//! (`LANGUAGE.md` §9): the output is a `.spark` file of little-endian instruction words — no image
//! header and no runtime preludes.
//!
//! `vlang` is host-I/O-free, so this module owns every file read and write: it loads the root
//! source, resolves imports relative to the importing file, runs the frontend and backend, prepends
//! the runtime assembly preludes, and assembles the combined unit with `vasm`. The preludes are
//! `rt0-halt.s` then `mem.s` for `--rt0=halt` (ABI §4), and `rt0-kernel.s`, `OS/boot/trap.s` then
//! `mem.s` for `--rt0=kernel` (OS.md §1–§2: the kernel image is built from those three files plus
//! the compiled program). All preludes are embedded at build time, so a kernel build does not
//! depend on the working directory.

use std::fs;
use std::io::Write;
use std::path::Path;

use vasm::assemble_named;
use vlang::sema::{Options, Rt0};
use vlang::{Severity, SourceProvider, SourceText, analyze};

use crate::CliError;
use crate::resolver::FsResolver;

/// The `halt` runtime prelude (`ABI.md` §4), embedded so the binary is self-contained.
const RUNTIME_HALT: &str = include_str!("../../../Language/runtime/rt0-halt.s");

/// The kernel runtime prelude (`OS.md` §2, `ABI.md` §4): `_start` → `kmain`; HALT(1) if it returns.
const RUNTIME_KERNEL: &str = include_str!("../../../Language/runtime/rt0-kernel.s");

/// The kernel trap stub and machine-register helpers (`OS.md` §2, §4): `OS/boot/trap.s`. Part of
/// every `--rt0=kernel` image, exactly as `OS.md` §1 lists it among the kernel's build inputs.
const KERNEL_TRAP_ASM: &str = include_str!("../../../OS/boot/trap.s");

/// The memory/string runtime primitives (`__memcpy`, `__memset`, `__strlen`, `__streq`), embedded
/// and prepended after the entry prelude.
const RUNTIME_MEM: &str = include_str!("../../../Language/runtime/mem.s");

/// The assembly preludes for one entry flavor, in composition order (`ABI.md` §4).
fn prelude(rt0: Rt0) -> String {
    match rt0 {
        Rt0::Halt => format!("{RUNTIME_HALT}\n{RUNTIME_MEM}\n"),
        Rt0::Kernel => format!("{RUNTIME_KERNEL}\n{KERNEL_TRAP_ASM}\n{RUNTIME_MEM}\n"),
    }
}

const LANG_USAGE: &str = "usage: vrun lang build <main.vl> -o <out.vbin> [--base ADDR] \
[--rt0=halt|kernel] [--emit=asm|ir|ast] [--target=cpu|spark]";

/// Which backend a `lang build` runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    /// The machine ISA (default): V-lang → IR → vasm → `.vbin`.
    Cpu,
    /// The GPU shader dialect: one `shade` function → spark bytecode (`LANGUAGE.md` §9).
    Spark,
}

/// Which artifact `--emit` prints instead of building an image.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Emit {
    Ast,
    Ir,
    Asm,
}

/// Entry point for `vrun lang ...`; `arguments` excludes the leading `lang`.
pub fn command_lang(arguments: &[String]) -> Result<(), CliError> {
    let Some(subcommand) = arguments.first() else {
        return Err(CliError::usage(format!(
            "`lang` needs a subcommand\n{LANG_USAGE}"
        )));
    };
    let rest = &arguments[1..];
    match subcommand.as_str() {
        "build" => command_build(rest),
        other => Err(CliError::usage(format!(
            "unknown `lang` subcommand `{other}`\n{LANG_USAGE}"
        ))),
    }
}

fn command_build(arguments: &[String]) -> Result<(), CliError> {
    let mut root: Option<String> = None;
    let mut output: Option<String> = None;
    let mut base: u32 = 0;
    let mut rt0 = Rt0::Halt;
    let mut base_seen = false;
    let mut target = Target::Cpu;
    let mut emit: Option<Emit> = None;
    let mut index = 0;
    while index < arguments.len() {
        let argument = arguments[index].clone();
        if argument == "-o"
            || argument == "--output"
            || argument.starts_with("-o=")
            || argument.starts_with("--output=")
        {
            let flag = if argument.starts_with("--output") {
                "--output"
            } else {
                "-o"
            };
            output = Some(crate::take_value(arguments, &mut index, flag)?);
            continue;
        }
        if argument == "--base" || argument.starts_with("--base=") {
            let value = crate::take_value(arguments, &mut index, "--base")?;
            base = crate::parse_u32("--base", &value)?;
            base_seen = true;
            continue;
        }
        if argument == "--rt0" || argument.starts_with("--rt0=") {
            let value = crate::take_value(arguments, &mut index, "--rt0")?;
            rt0 = match value.as_str() {
                "halt" => Rt0::Halt,
                "kernel" => Rt0::Kernel,
                other => {
                    return Err(CliError::usage(format!(
                        "`--rt0` must be `halt` or `kernel`, got `{other}`"
                    )));
                }
            };
            continue;
        }
        if argument == "--emit" || argument.starts_with("--emit=") {
            let value = crate::take_value(arguments, &mut index, "--emit")?;
            emit = Some(match value.as_str() {
                "ast" => Emit::Ast,
                "ir" => Emit::Ir,
                "asm" => Emit::Asm,
                other => {
                    return Err(CliError::usage(format!(
                        "`--emit` must be `asm`, `ir` or `ast`, got `{other}`"
                    )));
                }
            });
            continue;
        }
        if argument == "--target" || argument.starts_with("--target=") {
            let value = crate::take_value(arguments, &mut index, "--target")?;
            target = match value.as_str() {
                "cpu" => Target::Cpu,
                "spark" => Target::Spark,
                other => {
                    return Err(CliError::usage(format!(
                        "`--target` must be `cpu` or `spark`, got `{other}`"
                    )));
                }
            };
            continue;
        }
        if argument.starts_with('-') {
            return Err(CliError::usage(format!(
                "unknown flag `{argument}` for `lang build`"
            )));
        }
        if root.is_some() {
            return Err(CliError::usage(
                "`lang build` takes exactly one source file",
            ));
        }
        root = Some(argument);
        index += 1;
    }

    let root = root.ok_or_else(|| CliError::usage("`lang build` needs a source file"))?;
    if target == Target::Spark {
        if base_seen {
            return Err(CliError::usage(
                "`--base` does not apply to `--target=spark` (a shader has no image address)",
            ));
        }
        if rt0 == Rt0::Kernel {
            return Err(CliError::usage(
                "`--rt0` does not apply to `--target=spark` (a shader has no runtime)",
            ));
        }
        return build_spark(&root, output.as_deref(), emit);
    }
    if emit.is_none() && output.is_none() {
        return Err(CliError::usage(
            "`lang build` needs `-o <out.vbin>` (or pass `--emit=ast|ir|asm` to print instead)",
        ));
    }

    let root_source = read_root(&root)?;
    let mut provider = FsProvider;
    let frontend = analyze(vec![root_source], &mut provider, &Options { rt0 });

    let mut has_error = false;
    for diagnostic in &frontend.diagnostics {
        eprintln!("{}", frontend.sources.render(diagnostic));
        has_error |= diagnostic.severity == Severity::Error;
    }
    if has_error {
        return Err(CliError::runtime(format!(
            "compilation failed ({} diagnostic(s))",
            frontend.diagnostics.len()
        )));
    }

    // An AST dump is a frontend-only artifact; it never needs the backend or an entry point.
    if emit == Some(Emit::Ast) {
        let text = vlang::dump::dump(&frontend.unit, &frontend.sources);
        write_stdout(&text)?;
        return Ok(());
    }

    if frontend.checked.entry.is_none() {
        return Err(CliError::runtime("no #[entry] function"));
    }
    let compiled = match vlang::backend::compile(&frontend.unit, &frontend.checked) {
        Ok(compiled) => compiled,
        Err(diagnostics) => {
            for diagnostic in &diagnostics {
                eprintln!("{}", frontend.sources.render(diagnostic));
            }
            return Err(CliError::runtime(format!(
                "compilation failed ({} error(s))",
                diagnostics.len()
            )));
        }
    };

    if let Some(emit) = emit {
        let text = match emit {
            Emit::Ast => unreachable!("AST is dumped before the backend"),
            Emit::Ir => compiled.ir.clone(),
            Emit::Asm => format!("{}{}", prelude(rt0), compiled.asm),
        };
        write_stdout(&text)?;
        return Ok(());
    }

    let output = output.ok_or_else(|| CliError::usage("`lang build` needs `-o <out.vbin>`"))?;
    let text = format!("{}{}", prelude(rt0), compiled.asm);
    let mut resolver = FsResolver;
    let image = match assemble_named("<lang>", &text, base, &mut resolver) {
        Ok(image) => image,
        Err(errors) => {
            for error in &errors {
                eprintln!("vrun: {}", error.render());
            }
            return Err(CliError::runtime(format!(
                "assembly failed ({} error(s))",
                errors.len()
            )));
        }
    };
    fs::write(&output, image.to_bytes())
        .map_err(|error| CliError::runtime(format!("cannot write `{output}`: {error}")))?;
    eprintln!(
        "vrun: wrote {output} (entry={:#010x} load={:#010x} size={} stack_top={:#010x})",
        image.entry,
        image.load_addr,
        image.image_size(),
        image.stack_top
    );
    Ok(())
}

/// `--target=spark`: parse one file and lower its `shade` function to spark bytecode.
///
/// Only the parse/load stage of the frontend runs: the spark dialect has its own restricted
/// checker (`LANGUAGE.md` §9.1), so the CPU entry rules and type rules do not apply.
fn build_spark(root: &str, output: Option<&str>, emit: Option<Emit>) -> Result<(), CliError> {
    if output.is_none() && emit.is_none() {
        return Err(CliError::usage(
            "`lang build --target=spark` needs `-o <out.spark>` (or `--emit=ast|ir|asm`)",
        ));
    }
    let root_source = read_root(root)?;
    let mut provider = FsProvider;
    let mut loaded = vlang::load(vec![root_source], &mut provider);
    vlang::sort_diagnostics(&mut loaded.diagnostics);
    if render_diagnostics(&loaded.sources, &loaded.diagnostics) {
        return Err(CliError::runtime(format!(
            "compilation failed ({} diagnostic(s))",
            loaded.diagnostics.len()
        )));
    }

    if emit == Some(Emit::Ast) {
        let text = vlang::dump::dump(&loaded.unit, &loaded.sources);
        return write_stdout(&text);
    }

    let program = match vlang::spark::compile(&loaded.unit) {
        Ok(program) => program,
        Err(diagnostics) => {
            render_diagnostics(&loaded.sources, &diagnostics);
            return Err(CliError::runtime(format!(
                "spark compilation failed ({} error(s))",
                diagnostics.len()
            )));
        }
    };

    if let Some(emit) = emit {
        let text = match emit {
            Emit::Ast => unreachable!("the AST dump returns before lowering"),
            Emit::Asm => vlang::spark::disassemble(program.words()),
            Emit::Ir => {
                let mut text = String::new();
                for word in program.words() {
                    text.push_str(&format!("{word:08x}\n"));
                }
                text
            }
        };
        return write_stdout(&text);
    }

    let output = output.ok_or_else(|| {
        CliError::usage("`lang build --target=spark` needs `-o <out.spark>`")
    })?;
    fs::write(output, program.to_bytes())
        .map_err(|error| CliError::runtime(format!("cannot write `{output}`: {error}")))?;
    eprintln!(
        "vrun: wrote {output} (spark {} instructions, {} bytes)",
        program.words().len(),
        program.len_bytes()
    );
    Ok(())
}

/// Prints diagnostics to stderr; returns whether any of them is an error.
fn render_diagnostics(sources: &vlang::Sources, diagnostics: &[vlang::Diagnostic]) -> bool {
    let mut has_error = false;
    for diagnostic in diagnostics {
        eprintln!("{}", sources.render(diagnostic));
        has_error |= diagnostic.severity == Severity::Error;
    }
    has_error
}

fn write_stdout(text: &str) -> Result<(), CliError> {
    let mut stdout = std::io::stdout();
    stdout
        .write_all(text.as_bytes())
        .map_err(|error| CliError::runtime(format!("cannot write stdout: {error}")))?;
    stdout
        .flush()
        .map_err(|error| CliError::runtime(format!("cannot flush stdout: {error}")))?;
    Ok(())
}

fn read_root(path: &str) -> Result<SourceText, CliError> {
    let text = fs::read_to_string(path)
        .map_err(|error| CliError::runtime(format!("cannot read `{path}`: {error}")))?;
    let key = fs::canonicalize(path)
        .map(|canonical| canonical.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string());
    Ok(SourceText {
        key,
        path: path.to_string(),
        text,
    })
}

/// Filesystem-backed import resolution: imports are relative to the importing file's directory
/// (absolute import paths are accepted too); identity is the canonical path.
struct FsProvider;

impl SourceProvider for FsProvider {
    fn load(&mut self, from_path: &str, import: &str) -> Result<SourceText, String> {
        let base = Path::new(from_path)
            .parent()
            .unwrap_or_else(|| Path::new(""));
        let joined = base.join(import);
        let canonical = fs::canonicalize(&joined)
            .map_err(|error| format!("`{}`: {error}", joined.display()))?;
        let text = fs::read_to_string(&joined)
            .map_err(|error| format!("`{}`: {error}", joined.display()))?;
        Ok(SourceText {
            key: canonical.to_string_lossy().into_owned(),
            path: joined.to_string_lossy().into_owned(),
            text,
        })
    }
}
