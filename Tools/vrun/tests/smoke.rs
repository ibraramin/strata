//! The committed canonical boot smoke (`docs/specs/OS.md` §10) plus the S7a spawn-validation
//! negative test.
//!
//! `tests/boot_smoke.keys` is the S7b script (`help\nls\ncat /README\nrun vtext\nq\nexit\n`: the
//! S7b stage script plus one app run, vtext, the cheapest app) and
//! `tests/boot_smoke.expect` lists the transcript fragments the run must contain. The test builds
//! the kernel and the VBFS disk through `OS/build.sh` (the same pipeline as the session gate) and
//! drives the machine with `--keys` + `--disk`, so the smoke is a repeatable in-tree regression,
//! not just a gate one-liner.
//!
//! The second test feeds the boot four bad disks: a `/shell` that fails spawn validation (bad
//! magic, then a good header with a non-slot load address), a disk without `/shell` (the spawn
//! lookup's -ENOENT path), and a hand-crafted 5-sector image with a foreign superblock. The
//! kernel must panic at boot (`PANIC: boot: shell spawn failed` / `PANIC: fs: bad magic`) and the
//! runner must exit 1 (OS §3/§11), never start a process from an unvalidated image.
//!
//! The fragments are deliberately loose where the transcript is timing-shaped and exact where the
//! contract is (prompt, help list, the seven-file disk listing, README text, vtext's page/exit
//! lines, the clean exit).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, MutexGuard};

/// Both tests run `OS/build.sh`, which rewrites `build/` in place, and both then read those
/// artifacts; cargo runs tests in one binary on threads, so a rival rebuild must not overlap either
/// the build **or** the run. `build_os` returns the guard and the test keeps it for its whole body.
static BUILD_LOCK: Mutex<()> = Mutex::new(());

fn vrun() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vrun"))
}

fn workspace() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn read_trimmed(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read `{}`: {error}", path.display()))
        .trim_end()
        .to_string()
}

fn fragments(path: &Path) -> Vec<String> {
    read_trimmed(path)
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// Runs `OS/build.sh` under the build lock and hands the guard back: the caller must hold it until
/// it has finished reading `build/kernel.vbin` and `build/disk.img`, because a rival test's rebuild
/// would otherwise rewrite them underneath the run.
fn build_os(root: &Path) -> MutexGuard<'static, ()> {
    let guard = BUILD_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let build = Command::new("bash")
        .arg("OS/build.sh")
        .current_dir(root)
        .output()
        .expect("runs OS/build.sh");
    assert!(
        build.status.success(),
        "OS/build.sh failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        build.status.code(),
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    guard
}

/// Packs `files` (name → bytes) into a VBFS image with the real `vrun disk pack` CLI.
fn pack_disk(sandbox: &str, files: &[(&str, Vec<u8>)]) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(sandbox);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("fs")).expect("creates the input tree");
    for (name, bytes) in files {
        fs::write(root.join("fs").join(name), bytes).expect("writes a disk file");
    }
    let image = root.join("disk.img");
    let output = vrun()
        .args(["disk", "pack"])
        .arg(root.join("fs"))
        .arg("-o")
        .arg(&image)
        .output()
        .expect("runs vrun disk pack");
    assert!(
        output.status.success(),
        "vrun disk pack failed\nstderr:\n{}",
        stderr(&output)
    );
    image
}

#[test]
fn the_canonical_boot_smoke_reaches_the_shell_and_exits_clean() {
    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let keys = read_trimmed(&root.join("tests/boot_smoke.keys"));
    let kernel = root.join("build/kernel.vbin");
    let disk = root.join("build/disk.img");
    assert!(kernel.is_file(), "`{}` is missing", kernel.display());
    assert!(disk.is_file(), "`{}` is missing", disk.display());

    let output = vrun()
        .arg("run")
        .arg(&kernel)
        .args(["--headless", "--max-instr", "400000000", "--keys"])
        .arg(&keys)
        .arg("--disk")
        .arg(&disk)
        .output()
        .expect("runs vrun run");
    let transcript = stdout(&output);
    assert!(
        output.status.success(),
        "boot smoke exited {:?}\nstderr:\n{}\ntranscript:\n{transcript}",
        output.status.code(),
        stderr(&output)
    );

    for fragment in fragments(&root.join("tests/boot_smoke.expect")) {
        assert!(
            transcript.contains(&fragment),
            "boot smoke transcript is missing the fragment `{fragment}`\ntranscript:\n{transcript}"
        );
    }
}

/// FNV-1a (64-bit), hand-rolled identically to `vrun`'s frame hash (`src/main.rs`)
/// and to the JS side in `Showcase/test/smoke.mjs` — no external dependency.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Parses the `fnv=0x...` field `vrun` prints for `--frame-out` (as in `tests/frames.rs`).
fn frame_fnv(output: &Output) -> u64 {
    let text = stderr(output);
    for field in text.split([' ', '\n']) {
        if let Some(hex) = field.strip_prefix("fnv=0x") {
            let hex = hex.trim_end_matches(')');
            return u64::from_str_radix(hex, 16).expect("fnv is hex");
        }
    }
    panic!("no `fnv=` field in `{text}`");
}

/// Parses the `fetched=N` field from `vrun`'s final stderr line.
fn fetched_count(output: &Output) -> u64 {
    let text = stderr(output);
    for field in text.split([' ', '\n']) {
        if let Some(value) = field.strip_prefix("fetched=") {
            return value.parse().expect("fetched is a number");
        }
    }
    panic!("no `fetched=` field in `{text}`");
}

/// Native-vs-wasm parity golden on the canonical script (`help\nls\ncat /README\nexit\n`,
/// the same script `Showcase/test/smoke.mjs` drives through the wasm ABI). The constants were
/// derived empirically from BOTH sides on the pre-refactor duplicated code and agreed exactly;
/// they must survive the shared-`vmachine` extraction unchanged.
#[test]
fn parity_golden_canonical_script_matches_pinned_constants() {
    const TRANSCRIPT_FNV: u64 = 0x5577_461a_6105_35b2;
    const FRAMEBUFFER_FNV: u64 = 0xedd1_56c5_2ce3_f205;
    const FETCHED: u64 = 37_882_924;

    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let sandbox = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("parity-golden");
    let _ = fs::remove_dir_all(&sandbox);
    fs::create_dir_all(&sandbox).expect("creates the parity sandbox");
    let transcript_path = sandbox.join("transcript.bin");
    let frame_path = sandbox.join("frame.png");

    let output = vrun()
        .arg("run")
        .arg(root.join("build/kernel.vbin"))
        .args(["--headless", "--max-instr", "400000000", "--keys"])
        .arg("help\\nls\\ncat /README\\nexit\\n")
        .arg("--disk")
        .arg(root.join("build/disk.img"))
        .arg("--transcript")
        .arg(&transcript_path)
        .arg("--frame-out")
        .arg(&frame_path)
        .output()
        .expect("runs vrun run");
    assert!(
        output.status.success(),
        "parity golden run exited {:?}\nstderr:\n{}",
        output.status.code(),
        stderr(&output)
    );
    let transcript = fs::read(&transcript_path).expect("transcript file exists");
    assert_eq!(
        fnv1a(&transcript),
        TRANSCRIPT_FNV,
        "native transcript FNV-1a drifted from the pinned parity golden"
    );
    assert_eq!(
        frame_fnv(&output),
        FRAMEBUFFER_FNV,
        "native framebuffer FNV-1a drifted from the pinned parity golden"
    );
    assert_eq!(
        fetched_count(&output),
        FETCHED,
        "native fetched count drifted from the pinned parity golden"
    );
}

/// A 24-byte `.vbin` header plus `payload` bytes; the caller decides what is valid.
fn image_bytes(magic: &[u8; 4], entry: u32, load: u32, size: u32, stack_top: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(magic);
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&entry.to_le_bytes());
    bytes.extend_from_slice(&load.to_le_bytes());
    bytes.extend_from_slice(&size.to_le_bytes());
    bytes.extend_from_slice(&stack_top.to_le_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

fn boot_with_disk(disk: &Path) -> Output {
    let kernel = workspace().join("build/kernel.vbin");
    vrun()
        .arg("run")
        .arg(&kernel)
        .args(["--headless", "--max-instr", "50000000", "--disk"])
        .arg(disk)
        .output()
        .expect("runs vrun run")
}

#[test]
fn the_boot_panics_on_invalid_disks_and_unvalidated_shell_images() {
    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    // Case 1: the /shell file is not a .vbin at all (bad magic).
    let not_an_image = vec![0x5Au8; 64];
    let disk = pack_disk(
        "spawn-bad-magic",
        &[("shell", not_an_image), ("README", b"x".to_vec())],
    );
    let output = boot_with_disk(&disk);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a bad shell image must fail the boot\nstdout:\n{}",
        stdout(&output)
    );
    let transcript = stdout(&output);
    assert!(
        transcript.contains("PANIC: boot: shell spawn failed"),
        "{transcript}"
    );

    // Case 2: a well-formed header whose load address is not a slot base.
    let payload = vec![0u8; 64];
    let image = image_bytes(b"VBIN", 0x0020_0000, 0x0020_0000, 64, 0x0021_0000, &payload);
    let disk = pack_disk(
        "spawn-bad-load",
        &[("shell", image), ("README", b"x".to_vec())],
    );
    let output = boot_with_disk(&disk);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a shell whose load_addr is not a slot base must fail the boot\nstdout:\n{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("PANIC: boot: shell spawn failed"),
        "{}",
        stdout(&output)
    );

    // Case 3: no /shell on the disk at all (the spawn lookup returns -ENOENT).
    let disk = pack_disk("spawn-no-shell", &[("README", b"x".to_vec())]);
    let output = boot_with_disk(&disk);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a disk without /shell must fail the boot\nstdout:\n{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("PANIC: boot: shell spawn failed"),
        "{}",
        stdout(&output)
    );

    // Case 4: a 5-sector image whose superblock is not VBFS (fs_init's bad-magic panic).
    let sandbox = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fs-bad-magic");
    let _ = fs::remove_dir_all(&sandbox);
    fs::create_dir_all(&sandbox).expect("creates the sandbox");
    let mut bytes = vec![0u8; 5 * 512];
    bytes[0..4].copy_from_slice(b"XXXX");
    let image = sandbox.join("disk.img");
    fs::write(&image, &bytes).expect("writes the bad image");
    let output = boot_with_disk(&image);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a foreign superblock must fail the boot\nstdout:\n{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("PANIC: fs: bad magic"),
        "{}",
        stdout(&output)
    );
}

/// Pid-reuse authorisation: genparent (pid 2) spawns genchild (pid 3) and exits without waiting,
/// leaving genchild a zombie. genwaiter then reuses pid 2 and calls wait(3); generation checks in
/// sys_wait must return -ECHILD (-7), never genchild's stale exit status 7.
#[test]
fn wait_pid_reuse_cannot_collect_stale_child() {
    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let tmp = PathBuf::from(format!("/var/tmp/opencode/waitgen-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("fs")).expect("creates the waitgen temp fs tree");

    // genparent/genwaiter share slot 5 (run sequentially); genchild sits at slot 6.
    for (name, base) in [
        ("genparent", "0x00150000"),
        ("genwaiter", "0x00150000"),
        ("genchild", "0x00160000"),
    ] {
        let output = vrun()
            .args(["lang", "build"])
            .arg(root.join("tests/waitgen").join(format!("{name}.vl")))
            .arg("-o")
            .arg(tmp.join(format!("{name}.vbin")))
            .arg("--base")
            .arg(base)
            .output()
            .expect("runs vrun lang build");
        assert!(
            output.status.success(),
            "building {name} failed\nstderr:\n{}",
            stderr(&output)
        );
    }

    fs::copy(root.join("build/apps/shell.vbin"), tmp.join("fs/shell"))
        .expect("copies shell.vbin into the temp fs tree");
    for name in ["genparent", "genwaiter", "genchild"] {
        fs::copy(tmp.join(format!("{name}.vbin")), tmp.join("fs").join(name))
            .expect("copies a test app into the temp fs tree");
    }
    let disk = tmp.join("disk.img");
    let pack = vrun()
        .args(["disk", "pack"])
        .arg(tmp.join("fs"))
        .arg("-o")
        .arg(&disk)
        .output()
        .expect("runs vrun disk pack");
    assert!(
        pack.status.success(),
        "vrun disk pack failed\nstderr:\n{}",
        stderr(&pack)
    );

    let output = vrun()
        .arg("run")
        .arg(root.join("build/kernel.vbin"))
        .args(["--headless", "--max-instr", "400000000", "--keys"])
        .arg("run genparent\\nrun genwaiter\\nexit\\n")
        .arg("--disk")
        .arg(&disk)
        .output()
        .expect("runs vrun run");
    let transcript = stdout(&output);
    let status = output.status;
    let err = stderr(&output);
    let _ = fs::remove_dir_all(&tmp);

    assert!(
        status.success(),
        "waitgen run exited {:?}\nstderr:\n{err}\ntranscript:\n{transcript}",
        status.code()
    );
    assert!(
        transcript.contains("genparent child=3"),
        "transcript is missing the parent-spawned pid marker\ntranscript:\n{transcript}"
    );
    assert!(
        transcript.contains("wait3=-7"),
        "waiter reusing a dead parent's pid must get -ECHILD\ntranscript:\n{transcript}"
    );
    assert!(
        !transcript.contains("wait3=7"),
        "waiter collected the stale child's status\ntranscript:\n{transcript}"
    );
}
