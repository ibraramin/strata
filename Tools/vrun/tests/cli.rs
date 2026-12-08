//! CLI contract tests for `vrun` (`docs/specs/ABI.md` §5): exit codes, transcripts, corpus.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn vrun() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vrun"))
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn workspace() -> PathBuf {
    manifest_dir().join("../..")
}

fn sandbox(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("creates the sandbox");
    dir
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_success(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        stdout(output),
        stderr(output)
    );
}

/// Assembles `source` into `dir/name.vbin` and returns the image path.
fn assemble(dir: &Path, name: &str, source: &str) -> PathBuf {
    let source_path = dir.join(format!("{name}.s"));
    fs::write(&source_path, source).expect("writes the source");
    let image = dir.join(format!("{name}.vbin"));
    let output = vrun()
        .arg("asm")
        .arg(&source_path)
        .arg("-o")
        .arg(&image)
        .output()
        .expect("runs vrun asm");
    assert_success(&output, "vrun asm");
    image
}

fn write_raw_image(path: &Path, entry: u32, load: u32, stack: u32, payload: &[u8]) {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0x4E49_4256u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&entry.to_le_bytes());
    bytes.extend_from_slice(&load.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&stack.to_le_bytes());
    bytes.extend_from_slice(payload);
    fs::write(path, bytes).expect("writes the raw image");
}

#[test]
fn asm_run_hello_produces_the_expected_transcript() {
    let dir = sandbox("hello");
    let source = workspace().join("tests/asm/hello.s");
    let image = dir.join("hello.vbin");
    let transcript = dir.join("hello.txt");
    let output = vrun()
        .arg("asm")
        .arg(&source)
        .arg("-o")
        .arg(&image)
        .output()
        .expect("runs vrun asm");
    assert_success(&output, "vrun asm");
    assert_eq!(&fs::read(&image).expect("image exists")[0..4], b"VBIN");

    let output = vrun()
        .arg("run")
        .arg(&image)
        .args(["--max-instr", "100000"])
        .arg("--transcript")
        .arg(&transcript)
        .output()
        .expect("runs vrun run");
    assert_success(&output, "vrun run");
    assert!(stdout(&output).contains("hello, vcpu"));
    assert_eq!(fs::read(&transcript).expect("transcript exists"), b"hello, vcpu\n");
}

#[test]
fn disasm_prints_the_header_based_addresses() {
    let dir = sandbox("disasm");
    let image = assemble(&dir, "hello", "    li a0, 0\n    halt\n");
    let output = vrun()
        .arg("disasm")
        .arg(&image)
        .output()
        .expect("runs vrun disasm");
    assert_success(&output, "vrun disasm");
    let text = stdout(&output);
    assert!(text.contains("0x00000000"), "{text}");
    assert!(text.contains("halt"), "{text}");
}

#[test]
fn non_zero_halt_exits_one() {
    let dir = sandbox("halt");
    let image = assemble(&dir, "halt3", "    li a0, 3\n    halt\n");
    let output = vrun().arg("run").arg(&image).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("status 3"), "{}", stderr(&output));
}

#[test]
fn an_unhandled_trap_exits_one() {
    let dir = sandbox("trap");
    let image = assemble(&dir, "trap", "_start:\n    ebreak\n");
    let output = vrun().arg("run").arg(&image).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    let errors = stderr(&output);
    assert!(errors.contains("unhandled trap"), "{errors}");
    assert!(errors.contains("cause 3"), "{errors}");
}

#[test]
fn a_suspended_wfi_with_no_wake_source_is_a_deadlock() {
    let dir = sandbox("deadlock");
    let image = assemble(&dir, "deadlock", "_start:\n    wfi\n");
    let output = vrun().arg("run").arg(&image).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("deadlock"), "{}", stderr(&output));
}

#[test]
fn the_step_budget_stops_a_runaway_program() {
    let dir = sandbox("budget");
    let image = assemble(&dir, "loop", "_start:\n    j _start\n");
    let output = vrun()
        .arg("run")
        .arg(&image)
        .args(["--max-instr", "100"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("budget"), "{}", stderr(&output));
}

#[test]
fn keys_are_parsed_and_preloaded_into_the_keyboard_queue() {
    let dir = sandbox("keys");
    // Pops one key and echoes it: the byte can only come from --keys.
    let image = assemble(
        &dir,
        "echo_key",
        "    li a0, 0x00702000\n    lw t1, 4(a0)\n    li a1, 0x00701000\n    sb t1, 0(a1)\n    li a0, 0\n    halt\n",
    );
    let output = vrun()
        .args(["run"])
        .arg(&image)
        .args(["--keys", "z\\n"])
        .output()
        .expect("runs");
    assert_success(&output, "vrun run --keys");
    assert_eq!(stdout(&output), "z");

    let output = vrun()
        .arg("run")
        .arg(&image)
        .arg("--keys=\\x41")
        .output()
        .expect("runs");
    assert_success(&output, "vrun run --keys=hex");
    assert_eq!(stdout(&output), "A");

    let output = vrun()
        .arg("run")
        .arg(&image)
        .arg("--keys")
        .arg("\\q")
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("unknown escape"), "{}", stderr(&output));
}

#[test]
fn usage_errors_exit_two() {
    let output = vrun().arg("frobnicate").output().expect("runs");
    assert_eq!(output.status.code(), Some(2));

    let output = vrun().args(["run", "--nope"]).output().expect("runs");
    assert_eq!(output.status.code(), Some(2));

    let dir = sandbox("window");
    let image = assemble(&dir, "hello", "    halt\n");
    let output = vrun()
        .arg("run")
        .arg(&image)
        .arg("--window")
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("not implemented"), "{}", stderr(&output));
}

#[test]
fn a_bad_image_header_is_a_run_failure() {
    let dir = sandbox("badimage");
    let image = dir.join("bad.vbin");
    fs::write(&image, [0u8; 24]).expect("writes");
    let output = vrun().arg("run").arg(&image).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("magic"), "{}", stderr(&output));
}

#[test]
fn loader_class_caps_are_enforced() {
    let dir = sandbox("caps");
    let app = dir.join("app.vbin");
    let oversized = 48 * 1024 - 24 + 1;
    write_raw_image(&app, 0x0010_0000, 0x0010_0000, 0x0011_0000, &vec![0u8; oversized]);
    let output = vrun().arg("run").arg(&app).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("app cap"), "{}", stderr(&output));

    let overlapping = dir.join("overlap.vbin");
    write_raw_image(&overlapping, 0x100, 0x100, 0x1000, &[0u8; 4]);
    let output = vrun().arg("run").arg(&overlapping).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("overlaps"), "{}", stderr(&output));
}

#[test]
fn assembly_diagnostics_cite_file_line_and_column() {
    let dir = sandbox("diag");
    let source = dir.join("bad.s");
    fs::write(&source, "bogus\n").expect("writes");
    let output = vrun()
        .arg("asm")
        .arg(&source)
        .arg("-o")
        .arg(dir.join("bad.vbin"))
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(1));
    let errors = stderr(&output);
    assert!(errors.contains("unknown instruction"), "{errors}");
    assert!(errors.contains(":1:1:"), "{errors}");
}

#[test]
fn the_transcript_captures_bytes_emitted_before_a_failure() {
    let dir = sandbox("partial");
    let image = assemble(
        &dir,
        "partial",
        "_start:\n    li a0, 0x00701000\n    li t0, 'x'\n    sb t0, 0(a0)\n    ebreak\n",
    );
    let transcript = dir.join("partial.txt");
    let output = vrun()
        .arg("run")
        .arg(&image)
        .arg("--transcript")
        .arg(&transcript)
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "x");
    assert_eq!(fs::read(&transcript).expect("transcript"), b"x");
}

#[test]
fn the_test_subcommand_runs_the_whole_conformance_corpus() {
    let output = vrun()
        .current_dir(manifest_dir())
        .arg("test")
        .output()
        .expect("runs vrun test");
    assert_success(&output, "vrun test");
    let text = stdout(&output);
    assert!(text.contains("PASS hello"), "{text}");
    assert!(text.contains("0 failed"), "{text}");
}

#[test]
fn tool_failures_exit_one() {
    let dir = sandbox("tool-failures");
    let output = vrun()
        .arg("asm")
        .arg(dir.join("missing.s"))
        .arg("-o")
        .arg(dir.join("none.vbin"))
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("cannot read"), "{}", stderr(&output));

    let output = vrun()
        .args(["run", "/nonexistent/image.vbin"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("cannot read"), "{}", stderr(&output));

    let dir = sandbox("version");
    let image = dir.join("version.vbin");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0x4E49_4256u32.to_le_bytes());
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 16]);
    fs::write(&image, bytes).expect("writes");
    let output = vrun().arg("run").arg(&image).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("version"), "{}", stderr(&output));
}

#[test]
fn kernel_cap_and_ram_end_are_enforced() {
    let dir = sandbox("bounds");

    let kernel = dir.join("kernel.vbin");
    write_raw_image(&kernel, 0, 0, 0x000F_0000, &vec![0u8; 512 * 1024 + 1]);
    let output = vrun().arg("run").arg(&kernel).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("kernel cap"), "{}", stderr(&output));

    let end = dir.join("end.vbin");
    write_raw_image(&end, 0x003F_FFFE, 0x003F_FFFE, 0x003F_FFFE, &[0u8; 4]);
    let output = vrun().arg("run").arg(&end).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("past the end of RAM"), "{}", stderr(&output));
}

#[test]
fn numeric_flags_are_range_checked_and_tick_instrs_is_wired() {
    let dir = sandbox("tick");
    let image = assemble(&dir, "plain", "    li a0, 0\n    halt\n");

    let ticking = assemble(
        &dir,
        "ticking",
        "_start:\n    li t0, 0x00700000\n    li t1, 10\nloop:\n    addi t1, t1, -1\n    bnez t1, loop\n    lw t2, 0(t0)\n    beqz t2, fail\n    li a0, 0\n    halt\nfail:\n    li a0, 1\n    halt\n",
    );
    // With a one-instruction tick the loop has advanced MTIME; with the default 50k tick it has not.
    let output = vrun()
        .arg("run")
        .arg(&ticking)
        .args(["--tick-instrs", "1"])
        .output()
        .expect("runs");
    assert_success(&output, "run --tick-instrs 1");
    let output = vrun().arg("run").arg(&ticking).output().expect("runs");
    assert_eq!(
        output.status.code(),
        Some(1),
        "--tick-instrs default must not advance MTIME in a short loop\n{}",
        stderr(&output)
    );

    let output = vrun()
        .arg("run")
        .arg(&image)
        .args(["--tick-instrs", "0"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));

    let output = vrun()
        .arg("run")
        .arg(&image)
        .args(["--max-instr", "0"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn lang_argument_errors_exit_two() {
    // No subcommand.
    let output = vrun().arg("lang").output().expect("runs");
    assert_eq!(output.status.code(), Some(2));

    // Unknown subcommand.
    let output = vrun().args(["lang", "frobnicate"]).output().expect("runs");
    assert_eq!(output.status.code(), Some(2));

    // No source file.
    let output = vrun().args(["lang", "build"]).output().expect("runs");
    assert_eq!(output.status.code(), Some(2));

    // No `-o` and no `--emit`.
    let output = vrun()
        .args(["lang", "build", "main.vl"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("-o"), "{}", stderr(&output));

    // Invalid `--emit` value.
    let output = vrun()
        .args(["lang", "build", "main.vl", "-o", "out.vbin", "--emit=bogus"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));

    // Unknown flag.
    let output = vrun()
        .args(["lang", "build", "main.vl", "-o", "out.vbin", "--nope"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));

    // More than one root file.
    let output = vrun()
        .args(["lang", "build", "a.vl", "b.vl", "-o", "out.vbin"])
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn lang_build_kernel_runtime_builds_the_entry_and_trap_preludes() {
    let dir = sandbox("lang-kernel");
    let source = dir.join("kernel.vl");
    fs::write(
        &source,
        "#[entry]\nfn kmain() -> void {\n    HALT(0);\n}\n\n\
         fn trap_handler(frame: *u32) -> *u32 {\n    return frame;\n}\n",
    )
    .expect("writes the source");

    // `--emit=asm` prints the composed unit: kernel entry shim + trap stub + program (ABI §4).
    let listing = vrun()
        .args(["lang", "build"])
        .arg(&source)
        .args(["--rt0=kernel", "--emit=asm"])
        .output()
        .expect("runs");
    assert_success(&listing, "vrun lang build --rt0=kernel --emit=asm");
    let text = stdout(&listing);
    for symbol in [
        "_start",
        "trap_entry",
        "__set_mscratch",
        "__get_mcause",
        "__enter_frame",
        "__enter_idle",
        "kmain",
    ] {
        // Labels, not comment mentions: the listing prints `trap_entry:` etc. at line start.
        let label = format!("\n{symbol}:");
        assert!(text.contains(&label), "kernel listing is missing label `{symbol}`");
    }

    // The image is kernel-class: loaded at 0 with the kernel stack top (ABI §1, MEMORY-MAP §1).
    let image = dir.join("kernel.vbin");
    let output = vrun()
        .args(["lang", "build"])
        .arg(&source)
        .arg("-o")
        .arg(&image)
        .args(["--rt0=kernel", "--base", "0"])
        .output()
        .expect("runs");
    assert_success(&output, "vrun lang build --rt0=kernel");
    let bytes = fs::read(&image).expect("reads the image");
    assert_eq!(&bytes[0..4], &0x4E49_4256u32.to_le_bytes(), "magic");
    assert_eq!(&bytes[4..8], &1u32.to_le_bytes(), "version");
    assert_eq!(&bytes[8..12], &0u32.to_le_bytes(), "entry");
    assert_eq!(&bytes[12..16], &0u32.to_le_bytes(), "load_addr");
    let size = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    assert_eq!(size as usize, bytes.len() - 24, "image_size covers the payload");
    assert_eq!(&bytes[20..24], &0x000F_0000u32.to_le_bytes(), "stack_top");
    assert!(bytes.len() > 24, "payload present");
}

/// Reads a little-endian u32 at `offset` of `bytes`.
fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[test]
fn disk_pack_writes_a_sorted_vbfs_image() {
    let dir = sandbox("disk-pack");
    let root = dir.join("fs");
    fs::create_dir_all(&root).expect("creates the input tree");
    // 600 bytes whose first four bytes are the .vbin magic: VBFS marks it executable.
    let mut app = vec![0u8; 600];
    app[0..4].copy_from_slice(b"VBIN");
    fs::write(root.join("zeta"), &app).expect("writes zeta");
    fs::write(root.join("alpha"), b"hello readme").expect("writes alpha");
    let image_path = dir.join("disk.img");
    let output = vrun()
        .args(["disk", "pack"])
        .arg(&root)
        .arg("-o")
        .arg(&image_path)
        .output()
        .expect("runs vrun disk pack");
    assert_success(&output, "vrun disk pack");
    assert!(stderr(&output).contains("2 files"), "{}", stderr(&output));

    let bytes = fs::read(&image_path).expect("reads the image");
    assert_eq!(&bytes[0..4], b"VBFS", "superblock magic");
    assert_eq!(word(&bytes, 4), 1, "VBFS version");
    assert_eq!(word(&bytes, 8), 2, "file count");
    assert_eq!(word(&bytes, 12), 0, "superblock reserved word");
    assert_eq!(bytes.len() % 512, 0, "the image is sector-aligned");

    // Table entry 0 = "alpha" (byte order), 16 bytes, not executable, data at LBA 5.
    let first = 512;
    assert_eq!(&bytes[first..first + 5], b"alpha");
    assert_eq!(&bytes[first + 5..first + 16], &[0u8; 11], "name NUL-padded");
    assert_eq!(word(&bytes, first + 16), 0, "alpha flags");
    assert_eq!(word(&bytes, first + 20), 5, "alpha base_lba");
    assert_eq!(word(&bytes, first + 24), 12, "alpha byte_len");
    assert_eq!(word(&bytes, first + 28), 0, "entry reserved word");
    assert_eq!(&bytes[512 * 5..512 * 5 + 12], b"hello readme");

    // Entry 1 = "zeta" (600 bytes -> 2 sectors), executable, after alpha's single sector.
    let second = 512 + 32;
    assert_eq!(&bytes[second..second + 4], b"zeta");
    assert_eq!(word(&bytes, second + 16), 1, "zeta executable flag");
    assert_eq!(word(&bytes, second + 20), 6, "zeta base_lba");
    assert_eq!(word(&bytes, second + 24), 600, "zeta byte_len");
    assert_eq!(&bytes[512 * 6..512 * 6 + 4], b"VBIN");
    // The last sector is zero-padded past the file's 600 bytes.
    let tail = 512 * 6 + 600;
    assert!(bytes[tail..].iter().all(|&byte| byte == 0), "zero pad");
}

#[test]
fn disk_pack_rejects_long_names() {
    let dir = sandbox("disk-long-name");
    let root = dir.join("fs");
    fs::create_dir_all(&root).expect("creates the input tree");
    fs::write(root.join("0123456789abcdef"), b"x").expect("writes the long name");
    let output = vrun()
        .args(["disk", "pack"])
        .arg(&root)
        .arg("-o")
        .arg(dir.join("disk.img"))
        .output()
        .expect("runs vrun disk pack");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("at most 15 bytes"), "{}", stderr(&output));
}

#[test]
fn disk_pack_rejects_more_than_64_files() {
    let dir = sandbox("disk-too-many");
    let root = dir.join("fs");
    fs::create_dir_all(&root).expect("creates the input tree");
    for index in 0..65 {
        fs::write(root.join(format!("f{index:02}")), b"x").expect("writes a file");
    }
    let output = vrun()
        .args(["disk", "pack"])
        .arg(&root)
        .arg("-o")
        .arg(dir.join("disk.img"))
        .output()
        .expect("runs vrun disk pack");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("at most 64"), "{}", stderr(&output));
}

#[test]
fn disk_pack_rejects_a_subdirectory() {
    let dir = sandbox("disk-subdir");
    let root = dir.join("fs");
    fs::create_dir_all(root.join("nested")).expect("creates the nested directory");
    let output = vrun()
        .args(["disk", "pack"])
        .arg(&root)
        .arg("-o")
        .arg(dir.join("disk.img"))
        .output()
        .expect("runs vrun disk pack");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("not a regular file"), "{}", stderr(&output));
}

#[test]
fn run_with_an_unreadable_disk_image_is_a_runtime_error() {
    let dir = sandbox("disk-missing-file");
    let image = assemble(&dir, "halt", "    li a0, 0\n    halt\n");
    let output = vrun()
        .arg("run")
        .arg(&image)
        .arg("--disk")
        .arg(dir.join("nope.img"))
        .output()
        .expect("runs vrun run");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("cannot read"), "{}", stderr(&output));
}
