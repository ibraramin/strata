//! `vrun` — the operator CLI for the VL Stack machine (`docs/specs/ABI.md` §5).
//!
//! ```text
//! vrun asm <src.s> -o <out.vbin> [--base ADDR]
//! vrun disasm <in.vbin>
//! vrun run <in.vbin> [--headless] [--max-instr N] [--tick-instrs N]
//!                    [--trace FILE] [--transcript FILE] [--frame-out FILE.png]
//!                    [--keys "..."] [--disk FILE]
//! vrun lang build <main.vl> -o <out.vbin> [--base ADDR] [--rt0=halt|kernel]
//!                 [--emit=asm|ir|ast] [--target=cpu|spark]
//! vrun disk pack <dir> -o <disk.img>
//! vrun test
//! ```
//!
//! Exit codes (frozen): `0` success (machine halted with `a0 == 0`), `1` machine/run or tool
//! failure (trap, deadlock, budget, non-zero HALT, unreadable file, assembly error), `2` CLI usage
//! error (unknown command/flag, missing argument, or a frozen flag this session does not implement
//! yet). Diagnostics go to stderr; `--transcript` captures every UART TX byte, which is also
//! echoed to stdout. `--keys` preloads the keyboard queue; see [`keys`] for the escape syntax.
//! `--disk` backs the disk controller with a host image (VBFS for the OS); without it the machine
//! boots with an empty 0-sector disk, which the kernel treats as a missing disk.

mod corpus;
mod diskpack;
mod gpu_mem;
mod keys;
mod lang;
mod loader;
mod png;
mod resolver;
mod runner;

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use vasm::{Image, assemble_named, disassemble_image, format_disassembly};
use vgpu::{FB_HEIGHT, FB_WIDTH, Vram};

use crate::resolver::FsResolver;

const USAGE: &str = "\
usage:
  vrun asm <src.s> -o <out.vbin> [--base ADDR]
  vrun disasm <in.vbin>
  vrun run <in.vbin> [--headless] [--max-instr N] [--tick-instrs N]
                     [--trace FILE] [--transcript FILE] [--frame-out FILE.png]
                     [--keys \"...\"] [--disk FILE]
  vrun lang build <main.vl> -o <out.vbin> [--base ADDR] [--rt0=halt|kernel]
                  [--emit=asm|ir|ast] [--target=cpu|spark]
  vrun disk pack <dir> -o <disk.img>
  vrun test";

struct CliError {
    code: u8,
    message: String,
}

impl CliError {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            code: 2,
            message: message.into(),
        }
    }

    fn runtime(message: impl Into<String>) -> Self {
        Self {
            code: 1,
            message: message.into(),
        }
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vrun: {}", error.message);
            ExitCode::from(error.code)
        }
    }
}

fn dispatch(arguments: &[String]) -> Result<(), CliError> {
    let Some(command) = arguments.first() else {
        return Err(CliError::usage(USAGE));
    };
    let rest = &arguments[1..];
    match command.as_str() {
        "asm" => command_asm(rest),
        "disasm" => command_disasm(rest),
        "run" => command_run(rest),
        "test" => command_test(rest),
        "lang" => lang::command_lang(rest),
        "disk" => command_disk(rest),
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(CliError::usage(format!("unknown command `{other}`\n{USAGE}"))),
    }
}

/// Takes the value of `flag`, accepting both `--flag value` and `--flag=value`.
fn take_value(arguments: &[String], index: &mut usize, flag: &str) -> Result<String, CliError> {
    let current = arguments[*index].clone();
    let prefix = format!("{flag}=");
    if let Some(rest) = current.strip_prefix(&prefix) {
        *index += 1;
        return Ok(rest.to_string());
    }
    if *index + 1 >= arguments.len() {
        return Err(CliError::usage(format!("`{flag}` needs a value")));
    }
    let value = arguments[*index + 1].clone();
    *index += 2;
    Ok(value)
}

fn parse_u64(flag: &str, value: &str) -> Result<u64, CliError> {
    let text = value.trim();
    let parsed = if let Some(hex) = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
    {
        u64::from_str_radix(hex, 16)
    } else if let Some(binary) = text
        .strip_prefix("0b")
        .or_else(|| text.strip_prefix("0B"))
    {
        u64::from_str_radix(binary, 2)
    } else {
        text.parse::<u64>()
    };
    parsed.map_err(|_| {
        CliError::usage(format!(
            "`{flag}` needs a non-negative integer, got `{value}`"
        ))
    })
}

fn parse_u32(flag: &str, value: &str) -> Result<u32, CliError> {
    let parsed = parse_u64(flag, value)?;
    u32::try_from(parsed).map_err(|_| CliError::usage(format!("`{flag}` value {parsed} exceeds 32 bits")))
}

fn one_positional(arguments: &[String], command: &str) -> Result<String, CliError> {
    let mut positional: Option<String> = None;
    for argument in arguments {
        if argument.starts_with('-') {
            return Err(CliError::usage(format!(
                "unknown flag `{argument}` for `{command}`"
            )));
        }
        if positional.is_some() {
            return Err(CliError::usage(format!(
                "`{command}` takes exactly one file argument"
            )));
        }
        positional = Some(argument.clone());
    }
    positional.ok_or_else(|| CliError::usage(format!("`{command}` needs a file argument")))
}

fn command_asm(arguments: &[String]) -> Result<(), CliError> {
    let mut source: Option<String> = None;
    let mut output: Option<String> = None;
    let mut base: u32 = 0;
    let mut index = 0;
    while index < arguments.len() {
        let argument = arguments[index].clone();
        if argument == "-o" || argument == "--output" || argument.starts_with("-o=") || argument.starts_with("--output=") {
            let flag = if argument.starts_with("--output") {
                "--output"
            } else {
                "-o"
            };
            output = Some(take_value(arguments, &mut index, flag)?);
            continue;
        }
        if argument == "--base" || argument.starts_with("--base=") {
            let value = take_value(arguments, &mut index, "--base")?;
            base = parse_u32("--base", &value)?;
            continue;
        }
        if argument.starts_with('-') {
            return Err(CliError::usage(format!("unknown flag `{argument}` for `asm`")));
        }
        if source.is_some() {
            return Err(CliError::usage("`asm` takes exactly one source file"));
        }
        source = Some(argument);
        index += 1;
    }
    let source = source.ok_or_else(|| CliError::usage("`asm` needs a source file"))?;
    let output = output.ok_or_else(|| CliError::usage("`asm` needs `-o <out.vbin>`"))?;
    let text = fs::read_to_string(&source)
        .map_err(|error| CliError::runtime(format!("cannot read `{source}`: {error}")))?;
    let mut resolver = FsResolver;
    let image = match assemble_named(&source, &text, base, &mut resolver) {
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

fn command_disasm(arguments: &[String]) -> Result<(), CliError> {
    let path = one_positional(arguments, "disasm")?;
    let bytes = fs::read(&path)
        .map_err(|error| CliError::runtime(format!("cannot read `{path}`: {error}")))?;
    let image = Image::from_bytes(&bytes)
        .map_err(|error| CliError::runtime(format!("`{path}`: {error}")))?;
    let lines = disassemble_image(&image);
    print!("{}", format_disassembly(&lines));
    std::io::stdout()
        .flush()
        .map_err(|error| CliError::runtime(format!("cannot write stdout: {error}")))?;
    Ok(())
}

fn command_run(arguments: &[String]) -> Result<(), CliError> {
    let mut image_path: Option<String> = None;
    let mut max_steps = runner::DEFAULT_MAX_STEPS;
    let mut tick_instrs = vdev::TICK_INSTRS_DEFAULT;
    let mut trace: Option<PathBuf> = None;
    let mut transcript: Option<PathBuf> = None;
    let mut frame_out: Option<PathBuf> = None;
    let mut keys: Vec<u8> = Vec::new();
    let mut disk: Option<PathBuf> = None;
    let mut index = 0;
    while index < arguments.len() {
        let argument = arguments[index].clone();
        if argument == "--headless" {
            index += 1;
            continue;
        }
        if argument == "--window" || argument.starts_with("--window=") {
            return Err(CliError::usage(
                "`--window` is not implemented yet (S8); `--headless` is the default",
            ));
        }
        if argument == "--max-instr" || argument.starts_with("--max-instr=") {
            let value = take_value(arguments, &mut index, "--max-instr")?;
            max_steps = parse_u64("--max-instr", &value)?;
            if max_steps == 0 {
                return Err(CliError::usage("`--max-instr` must be at least 1"));
            }
            continue;
        }
        if argument == "--tick-instrs" || argument.starts_with("--tick-instrs=") {
            let value = take_value(arguments, &mut index, "--tick-instrs")?;
            tick_instrs = parse_u64("--tick-instrs", &value)?;
            if tick_instrs == 0 {
                return Err(CliError::usage("`--tick-instrs` must be at least 1"));
            }
            continue;
        }
        if argument == "--trace" || argument.starts_with("--trace=") {
            trace = Some(PathBuf::from(take_value(arguments, &mut index, "--trace")?));
            continue;
        }
        if argument == "--transcript" || argument.starts_with("--transcript=") {
            transcript = Some(PathBuf::from(take_value(
                arguments,
                &mut index,
                "--transcript",
            )?));
            continue;
        }
        if argument == "--frame-out" || argument.starts_with("--frame-out=") {
            frame_out = Some(PathBuf::from(take_value(
                arguments,
                &mut index,
                "--frame-out",
            )?));
            continue;
        }
        if argument == "--keys" || argument.starts_with("--keys=") {
            let value = take_value(arguments, &mut index, "--keys")?;
            keys = keys::parse(&value).map_err(CliError::usage)?;
            continue;
        }
        if argument == "--disk" || argument.starts_with("--disk=") {
            disk = Some(PathBuf::from(take_value(arguments, &mut index, "--disk")?));
            continue;
        }
        if argument.starts_with('-') {
            return Err(CliError::usage(format!("unknown flag `{argument}` for `run`")));
        }
        if image_path.is_some() {
            return Err(CliError::usage("`run` takes exactly one image file"));
        }
        image_path = Some(argument);
        index += 1;
    }
    let path = image_path.ok_or_else(|| CliError::usage("`run` needs an image file"))?;
    let bytes = fs::read(&path)
        .map_err(|error| CliError::runtime(format!("cannot read `{path}`: {error}")))?;
    let image = Image::from_bytes(&bytes)
        .map_err(|error| CliError::runtime(format!("`{path}`: {error}")))?;
    let disk_bytes = match &disk {
        Some(disk_path) => fs::read(disk_path).map_err(|error| {
            CliError::runtime(format!("cannot read `{}`: {error}", disk_path.display()))
        })?,
        None => Vec::new(),
    };
    let mut machine =
        loader::boot(&image, tick_instrs, &keys, &disk_bytes).map_err(CliError::runtime)?;
    let config = runner::RunConfig {
        max_steps,
        trace,
    };
    let outcome = runner::run(&mut machine, &config).map_err(CliError::runtime)?;
    // ABI §5: `--frame-out` writes the final VRAM at run end (HALT, budget, or error).
    if let Some(frame_path) = frame_out {
        write_frame(&machine, &frame_path)?;
    }
    if let Some(transcript_path) = transcript {
        fs::write(&transcript_path, &outcome.transcript).map_err(|error| {
            CliError::runtime(format!(
                "cannot write `{}`: {error}",
                transcript_path.display()
            ))
        })?;
    }
    let mut stdout = std::io::stdout();
    stdout
        .write_all(&outcome.transcript)
        .map_err(|error| CliError::runtime(format!("cannot write stdout: {error}")))?;
    stdout
        .flush()
        .map_err(|error| CliError::runtime(format!("cannot flush stdout: {error}")))?;
    eprintln!(
        "vrun: steps={} fetched={} exit={}",
        outcome.steps, outcome.fetched, outcome.exit_code
    );
    if outcome.exit_code != 0 {
        return Err(CliError::runtime(
            outcome
                .diagnostic
                .unwrap_or_else(|| String::from("run failed")),
        ));
    }
    Ok(())
}

/// `vrun disk pack <dir> -o <disk.img>` — builds a deterministic VBFS image (OS §6).
fn command_disk(arguments: &[String]) -> Result<(), CliError> {
    let Some(subcommand) = arguments.first() else {
        return Err(CliError::usage("`disk` needs a subcommand (`pack`)\n"));
    };
    if subcommand != "pack" {
        return Err(CliError::usage(format!(
            "unknown `disk` subcommand `{subcommand}` (expected `pack`)\n"
        )));
    }
    let mut directory: Option<String> = None;
    let mut output: Option<String> = None;
    let mut index = 1;
    while index < arguments.len() {
        let argument = arguments[index].clone();
        if argument == "-o" || argument == "--output" || argument.starts_with("-o=") || argument.starts_with("--output=") {
            let flag = if argument.starts_with("--output") {
                "--output"
            } else {
                "-o"
            };
            output = Some(take_value(arguments, &mut index, flag)?);
            continue;
        }
        if argument.starts_with('-') {
            return Err(CliError::usage(format!("unknown flag `{argument}` for `disk pack`")));
        }
        if directory.is_some() {
            return Err(CliError::usage("`disk pack` takes exactly one directory"));
        }
        directory = Some(argument);
        index += 1;
    }
    let directory = directory.ok_or_else(|| CliError::usage("`disk pack` needs a directory"))?;
    let output = output.ok_or_else(|| CliError::usage("`disk pack` needs `-o <disk.img>`"))?;
    let report = diskpack::pack(std::path::Path::new(&directory), std::path::Path::new(&output))
        .map_err(CliError::runtime)?;
    eprintln!(
        "vrun: wrote {output} ({} files, {} sectors, {} bytes)",
        report.files,
        report.sectors,
        u64::from(report.sectors) * 512
    );
    Ok(())
}

/// Writes the final framebuffer as a deterministic PNG (S5, ABI §5).
///
/// The file bytes depend only on the pixels (see [`crate::png`]), and the VRAM FNV-1a is printed
/// to stderr so a run's frame can be pinned by a golden test without decoding the PNG.
fn write_frame(machine: &vcpu::Machine, path: &std::path::Path) -> Result<(), CliError> {
    let vram = machine
        .bus()
        .device_as::<Vram>(vgpu::FB_BASE)
        .ok_or_else(|| CliError::runtime("the machine has no framebuffer device mapped"))?;
    let pixels = vram.pixels();
    let png_bytes = png::encode(FB_WIDTH, FB_HEIGHT, pixels)
        .map_err(|error| CliError::runtime(format!("cannot encode the frame: {error}")))?;
    fs::write(path, &png_bytes).map_err(|error| {
        CliError::runtime(format!("cannot write `{}`: {error}", path.display()))
    })?;
    eprintln!(
        "vrun: wrote {} ({FB_WIDTH}x{FB_HEIGHT} RGBA, {} bytes, fnv={:#018x})",
        path.display(),
        png_bytes.len(),
        fnv1a(pixels)
    );
    Ok(())
}

/// FNV-1a (64-bit) over the framebuffer bytes — the frame-hash evidence of ABI §6.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn command_test(arguments: &[String]) -> Result<(), CliError> {
    if let Some(argument) = arguments.first() {
        return Err(CliError::usage(format!(
            "`test` takes no arguments (got `{argument}`)"
        )));
    }
    let directory = corpus::locate().ok_or_else(|| {
        CliError::runtime(
            "cannot find tests/conformance from the current directory or its ancestors",
        )
    })?;
    let (_, failed) = corpus::run(&directory).map_err(CliError::runtime)?;
    if failed > 0 {
        return Err(CliError::runtime(format!(
            "{failed} conformance case(s) failed"
        )));
    }
    Ok(())
}
