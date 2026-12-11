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
//! contract is (prompt, help list, the eight-file disk listing, README text, vtext's page/exit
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
    const TRANSCRIPT_FNV: u64 = 0x423f_3b22_6c18_f379;
    const FRAMEBUFFER_FNV: u64 = 0xba87_3e6c_b925_b2e5;
    const FETCHED: u64 = 41_159_421;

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

/// ADR-0003 `poll_key` (syscall 20): snake self-advance on empty polls.
///
/// Run A (`run snake\nd`, then nothing): `d` establishes the right heading and advances once;
/// with the preloaded queue exhausted every further turn is a `sleep` + empty poll (−8 EAGAIN)
/// that keeps the heading and advances, so the snake walks itself into the right wall and dies
/// with score 0 (the deterministic apple at (9,11) is off the y=7 row, so no growth). The
/// shell then blocks on `read_key` with an empty queue — no queued byte can both be consumed
/// by snake's empty polls and remain for the shell's `exit`, and a `q` queued behind empty
/// polls is impossible for the same FIFO reason — so the runner ends on the instruction
/// budget (exit 1); the wall-death + shell "exit 0" fragments are the proof of self-advance.
/// Run B (`run snake\ndxxxxqexit\n`): heading via `d`, then non-direction `x` polls, then `q`
/// quits 0 and the trailing `exit\n` reaches the shell for a clean HALT 0. What Run B asserts
/// is only that clean path (quit line, shell `exit 0`, `goodbye`); the transcript cannot by
/// itself prove the `x` turns advanced (score stays 0 either way) — Run A is the advancing
/// proof, via empty polls reaching the wall.
/// Run C (`run snake\naxx`, then empty): `a` is a reversal of the initial RIGHT heading and is
/// rejected without establishing a heading; junk and empty polls likewise never advance, so
/// the snake neither dies nor moves and the runner ends on the budget — this kills both the
/// accepted-`a` mutant (immediate body death) and a deleted no-heading continue (rightward
/// wall death under the default heading).
#[test]
fn snake_poll_key_self_advances_on_empty_polls_and_quits_clean() {
    let root = workspace();
    // Held for the whole test body: the runs must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let sandbox = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("snake-poll-key");
    let _ = fs::remove_dir_all(&sandbox);
    fs::create_dir_all(&sandbox).expect("creates the snake poll sandbox");

    // Run A: heading from `d`, then empty-poll self-advance into the wall (score 0).
    let transcript_a = sandbox.join("snake-empty-poll.txt");
    let output_a = vrun()
        .arg("run")
        .arg(root.join("build/kernel.vbin"))
        .args(["--headless", "--max-instr", "60000000", "--keys"])
        .arg("run snake\\nd")
        .arg("--disk")
        .arg(root.join("build/disk.img"))
        .arg("--transcript")
        .arg(&transcript_a)
        .output()
        .expect("runs vrun run (snake empty-poll)");
    let transcript_a_text =
        String::from_utf8_lossy(&fs::read(&transcript_a).expect("snake transcript A exists"))
            .into_owned();
    assert_eq!(
        output_a.status.code(),
        Some(1),
        "empty-poll run must end on the instruction budget (shell starved of keys)\nstderr:\n{}\ntranscript:\n{transcript_a_text}",
        stderr(&output_a)
    );
    assert!(
        stderr(&output_a).contains("instruction budget exhausted"),
        "empty-poll run must end on the budget, not a trap:\n{}",
        stderr(&output_a)
    );
    for fragment in [
        "snake: 20x15, w/a/s/d move, q quits",
        "snake: hit the wall, score 0",
        "exit 0",
    ] {
        assert!(
            transcript_a_text.contains(fragment),
            "empty-poll transcript is missing `{fragment}`\ntranscript:\n{transcript_a_text}"
        );
    }

    // Run B: heading from `d`, junk polls, `q` quits, shell exits clean (see doc comment for
    // exactly what this run does and does not prove).
    let transcript_b = sandbox.join("snake-quit.txt");
    let output_b = vrun()
        .arg("run")
        .arg(root.join("build/kernel.vbin"))
        .args(["--headless", "--max-instr", "400000000", "--keys"])
        .arg("run snake\\ndxxxxqexit\\n")
        .arg("--disk")
        .arg(root.join("build/disk.img"))
        .arg("--transcript")
        .arg(&transcript_b)
        .output()
        .expect("runs vrun run (snake quit)");
    let transcript_b_text =
        String::from_utf8_lossy(&fs::read(&transcript_b).expect("snake transcript B exists"))
            .into_owned();
    assert!(
        output_b.status.success(),
        "snake quit run must halt 0\nstderr:\n{}\ntranscript:\n{transcript_b_text}",
        stderr(&output_b)
    );
    for fragment in ["snake: quit, score 0", "exit 0", "goodbye"] {
        assert!(
            transcript_b_text.contains(fragment),
            "snake quit transcript is missing `{fragment}`\ntranscript:\n{transcript_b_text}"
        );
    }

    // Run C: no accepted direction ever (`a` reverses the initial RIGHT heading, then junk,
    // then empty polls) — the snake must never advance, so no death fragment may appear and
    // the run ends only on the instruction budget, exactly as Run A.
    let transcript_c = sandbox.join("snake-no-heading.txt");
    let output_c = vrun()
        .arg("run")
        .arg(root.join("build/kernel.vbin"))
        .args(["--headless", "--max-instr", "60000000", "--keys"])
        .arg("run snake\\naxx")
        .arg("--disk")
        .arg(root.join("build/disk.img"))
        .arg("--transcript")
        .arg(&transcript_c)
        .output()
        .expect("runs vrun run (snake no-heading)");
    let transcript_c_text =
        String::from_utf8_lossy(&fs::read(&transcript_c).expect("snake transcript C exists"))
            .into_owned();
    assert_eq!(
        output_c.status.code(),
        Some(1),
        "no-heading run must end on the instruction budget (snake never advances, never dies)\nstderr:\n{}\ntranscript:\n{transcript_c_text}",
        stderr(&output_c)
    );
    assert!(
        stderr(&output_c).contains("instruction budget exhausted"),
        "no-heading run must end on the budget, not a trap:\n{}",
        stderr(&output_c)
    );
    assert!(
        transcript_c_text.contains("snake: 20x15, w/a/s/d move, q quits"),
        "no-heading transcript is missing the snake banner\ntranscript:\n{transcript_c_text}"
    );
    for forbidden in ["hit the wall", "hit the body"] {
        assert!(
            !transcript_c_text.contains(forbidden),
            "no-heading transcript must not contain `{forbidden}` (a rejected `a` or a deleted\nno-heading continue would advance and die)\ntranscript:\n{transcript_c_text}"
        );
    }
}

/// Poll-key gap (`ad` run): clone of Run A above with keys `run snake\nad`. The first `a`
/// reverses the initial RIGHT heading and is rejected without establishing a heading; the
/// following `d` is then accepted, establishes RIGHT, and empty-poll self-advance walks the
/// snake into the right wall (score 0), exactly as Run A. This kills the mutant that assigns
/// `dir` on a rejected key (Run C alone cannot see it: there the wrongly-assigned LEFT heading
/// is never turned valid, whereas here the `d` turn exposes the state the `a` left behind via
/// the subsequent walk to the wall).
#[test]
fn snake_poll_key_ad_rejected_then_accepted_advances_to_wall() {
    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let sandbox = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("snake-poll-key-ad");
    let _ = fs::remove_dir_all(&sandbox);
    fs::create_dir_all(&sandbox).expect("creates the snake poll-ad sandbox");

    let transcript = sandbox.join("snake-ad.txt");
    let output = vrun()
        .arg("run")
        .arg(root.join("build/kernel.vbin"))
        .args(["--headless", "--max-instr", "60000000", "--keys"])
        .arg("run snake\\nad")
        .arg("--disk")
        .arg(root.join("build/disk.img"))
        .arg("--transcript")
        .arg(&transcript)
        .output()
        .expect("runs vrun run (snake ad)");
    let transcript_text =
        String::from_utf8_lossy(&fs::read(&transcript).expect("snake transcript ad exists"))
            .into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "ad run must end on the instruction budget (shell starved of keys)\nstderr:\n{}\ntranscript:\n{transcript_text}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("instruction budget exhausted"),
        "ad run must end on the budget, not a trap:\n{}",
        stderr(&output)
    );
    for fragment in [
        "snake: 20x15, w/a/s/d move, q quits",
        "snake: hit the wall, score 0",
        "exit 0",
    ] {
        assert!(
            transcript_text.contains(fragment),
            "ad transcript is missing `{fragment}`\ntranscript:\n{transcript_text}"
        );
    }
}

/// Poll-key gap (accepted `a`): `w` establishes UP, then `a` is accepted as the LEFT turn
/// (LEFT is not the reversal of UP), `q` quits and the trailing `exit\n` reaches the shell
/// for a clean HALT 0 — Run B's shape with the direction sequence `wa`. The transcript cannot
/// discriminate an accepted `a` (no direction is printed and score stays 0 either way), so
/// this pins the guest frame FNV captured via `--frame-out`/`frame_fnv`, derived empirically
/// from a first run of this exact script. The up-only control `wx` (junk `x` keeps the UP
/// heading and advances) has the same shape and transcript but must produce a different
/// frame; asserting inequality against the in-test control run means a mutant that junkifies
/// `a` (frame collapses onto the control) fails even beyond the pinned constant.
#[test]
fn snake_poll_key_accepted_a_after_up_turns_left_frame_pinned() {
    // Derived empirically (first manual run of each script against the shipped build):
    // waqexit frame fnv=0x5ae1552bc5abbee0; wxqexit (up-only control) fnv=0xbe395327331b9800.
    const ACCEPTED_A_FRAME_FNV: u64 = 0x5ae1_552b_c5ab_bee0;
    const UP_ONLY_CONTROL_FRAME_FNV: u64 = 0xbe39_5327_331b_9800;

    let root = workspace();
    // Held for the whole test body: the runs must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let sandbox = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("snake-poll-key-accepted-a");
    let _ = fs::remove_dir_all(&sandbox);
    fs::create_dir_all(&sandbox).expect("creates the snake accepted-a sandbox");

    let run_snake = |label: &str, keys: &str, transcript_name: &str, frame_name: &str| {
        let transcript_path = sandbox.join(transcript_name);
        let frame_path = sandbox.join(frame_name);
        let output = vrun()
            .arg("run")
            .arg(root.join("build/kernel.vbin"))
            .args(["--headless", "--max-instr", "400000000", "--keys"])
            .arg(keys)
            .arg("--disk")
            .arg(root.join("build/disk.img"))
            .arg("--transcript")
            .arg(&transcript_path)
            .arg("--frame-out")
            .arg(&frame_path)
            .output()
            .unwrap_or_else(|_| panic!("runs vrun run (snake {label})"));
        let transcript_text = String::from_utf8_lossy(
            &fs::read(&transcript_path)
                .unwrap_or_else(|_| panic!("snake transcript {label} exists")),
        )
        .into_owned();
        assert!(
            output.status.success(),
            "snake {label} run must halt 0\nstderr:\n{}\ntranscript:\n{transcript_text}",
            stderr(&output)
        );
        for fragment in ["snake: quit, score 0", "exit 0", "goodbye"] {
            assert!(
                transcript_text.contains(fragment),
                "snake {label} transcript is missing `{fragment}`\ntranscript:\n{transcript_text}"
            );
        }
        frame_fnv(&output)
    };

    let accepted_a_frame = run_snake(
        "accepted-a",
        "run snake\\nwaqexit\\n",
        "snake-accepted-a.txt",
        "snake-accepted-a.png",
    );
    assert_eq!(
        accepted_a_frame, ACCEPTED_A_FRAME_FNV,
        "accepted-a frame FNV drifted from the pinned empirical constant (a junkified `a` \
         mutant collapses this frame onto the up-only control)"
    );

    // Up-only control, same shape: `w` up, junk `x` (advances up), `q` quits, shell exits.
    // Computed in-test (the harness supports the second frame run cheaply) and pinned too.
    let control_frame = run_snake(
        "up-only control",
        "run snake\\nwxqexit\\n",
        "snake-up-only.txt",
        "snake-up-only.png",
    );
    assert_eq!(
        control_frame, UP_ONLY_CONTROL_FRAME_FNV,
        "up-only control frame FNV drifted from the pinned empirical constant"
    );
    assert_ne!(
        accepted_a_frame, control_frame,
        "accepted-a frame must differ from the up-only control frame (proof the `a` turn \
         actually changed the heading to LEFT)"
    );
}

/// Poll-key syscall-level probe (gaps 3+4): one boot on a custom temp disk (waitgen pattern —
/// shell image from the OS build plus the probe fixture packed in, never the shipped disk).
/// The probe polls twice, then issues raw syscall 23, then `sys_exit(0)`. Keys are exactly
/// `run probe\n\0`: the queued NUL is poll0's byte (0, not EAGAIN), and the drained queue
/// makes poll1 return -8. A trailing shell `exit\n` cannot be queued here — `--keys` preloads
/// the whole queue at boot, so those bytes would be consumed by poll1 as `e` (101) instead of
/// proving the empty case; the probe's clean `sys_exit(0)` is therefore evidenced by the
/// shell's `exit 0` line and the run then ends on the budget (shell starved), as in Run A.
/// `put_i32` (libv) renders -8/-4 as `-8`/`-4`, pinned by the fragments below.
#[test]
fn poll_key_probe_reports_nul_empty_and_unknown_syscall_23() {
    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let tmp = PathBuf::from(format!(
        "/var/tmp/opencode/pollprobe-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("fs")).expect("creates the pollprobe temp fs tree");

    // Probe at slot 6 (0x00160000), a free slot base; built with the waitgen idiom.
    let build = vrun()
        .args(["lang", "build"])
        .arg(root.join("tests/pollprobe/probe.vl"))
        .arg("-o")
        .arg(tmp.join("probe.vbin"))
        .arg("--base")
        .arg("0x00160000")
        .output()
        .expect("runs vrun lang build (probe)");
    assert!(
        build.status.success(),
        "building probe failed\nstderr:\n{}",
        stderr(&build)
    );

    fs::copy(root.join("build/apps/shell.vbin"), tmp.join("fs/shell"))
        .expect("copies shell.vbin into the temp fs tree");
    fs::copy(tmp.join("probe.vbin"), tmp.join("fs/probe"))
        .expect("copies the probe into the temp fs tree");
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
        .args(["--headless", "--max-instr", "60000000", "--keys"])
        .arg("run probe\\n\\0")
        .arg("--disk")
        .arg(&disk)
        .output()
        .expect("runs vrun run (probe)");
    let transcript = stdout(&output);
    let err = stderr(&output);
    let code = output.status.code();
    let _ = fs::remove_dir_all(&tmp);

    assert_eq!(
        code,
        Some(1),
        "probe run must end on the instruction budget (shell starved of keys after the \
         probe's clean exit, as in Run A)\nstderr:\n{err}\ntranscript:\n{transcript}"
    );
    assert!(
        err.contains("instruction budget exhausted"),
        "probe run must end on the budget, not a trap:\n{err}"
    );
    for fragment in ["poll0=0", "poll1=-8", "sys23=-4", "exit 0"] {
        assert!(
            transcript.contains(fragment),
            "probe transcript is missing `{fragment}`\ntranscript:\n{transcript}"
        );
    }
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

fn get_u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().expect("four bytes"))
}

fn put_u32_le(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

/// Byte offset of the named file's table entry (sector 1, 32-byte entries).
fn entry_offset(bytes: &[u8], name: &str) -> usize {
    let count = get_u32_le(bytes, 8) as usize;
    for index in 0..count {
        let record = 512 + index * 32;
        let stored = &bytes[record..record + 16];
        let end = stored.iter().position(|&byte| byte == 0).unwrap_or(16);
        if &stored[..end] == name.as_bytes() {
            return record;
        }
    }
    panic!("no entry named `{name}` in the packed image");
}

/// Reads a packed image, applies `mutate`, and writes the result to a fresh sandbox disk.
fn mutated_disk(base: &Path, sandbox: &str, mutate: impl Fn(&mut Vec<u8>)) -> PathBuf {
    let mut bytes = fs::read(base).expect("reads the packed image");
    mutate(&mut bytes);
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(sandbox);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("creates the mutation sandbox");
    let image = root.join("disk.img");
    fs::write(&image, &bytes).expect("writes the mutated image");
    image
}

/// Boots `disk`, requiring exit 1 and the specific `PANIC: fs: …` string for `case`.
fn assert_fs_panic(disk: &Path, case: &str, panic_text: &str) {
    let output = boot_with_disk(disk);
    let transcript = stdout(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{case}: boot must exit 1\nstdout:\n{transcript}\nstderr:\n{}",
        stderr(&output)
    );
    assert!(
        transcript.contains(panic_text),
        "{case}: transcript must contain `{panic_text}`\ntranscript:\n{transcript}"
    );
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

/// FS hardening: hand-mutated packed images must panic in `fs_init` with the specific
/// `PANIC: fs: …` string per case, before any spawn. Each case starts from a disk packed with
/// the real packer carrying a valid `/shell` (the freshly built app), so disabling the one
/// check a case targets lets the boot proceed and the case's assertion fail.
#[test]
fn the_boot_panics_on_fs_hardening_corruptions() {
    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let shell = fs::read(root.join("build/apps/shell.vbin")).expect("reads the built shell app");
    // Sorted byte order puts README before shell; `zebra` sorts after shell.
    let shell_readme = pack_disk(
        "fs-harden-base",
        &[("shell", shell.clone()), ("README", b"x".to_vec())],
    );

    // Case: duplicate file names — rename README's entry to `shell`.
    let disk = mutated_disk(&shell_readme, "fs-harden-duplicate", |bytes| {
        let record = entry_offset(bytes, "README");
        bytes[record..record + 16].fill(0);
        bytes[record..record + 5].copy_from_slice(b"shell");
    });
    assert_fs_panic(
        &disk,
        "duplicate shell name",
        "PANIC: fs: duplicate name",
    );

    // Case: reserved name `.` — rename README's entry to `.`.
    let disk = mutated_disk(&shell_readme, "fs-harden-reserved-dot", |bytes| {
        let record = entry_offset(bytes, "README");
        bytes[record..record + 16].fill(0);
        bytes[record..record + 1].copy_from_slice(b".");
    });
    assert_fs_panic(&disk, "reserved name '.'", "PANIC: fs: reserved name");

    // Case: reserved name `..` — rename README's entry to `..`.
    let disk = mutated_disk(&shell_readme, "fs-harden-reserved-dotdot", |bytes| {
        let record = entry_offset(bytes, "README");
        bytes[record..record + 16].fill(0);
        bytes[record..record + 2].copy_from_slice(b"..");
    });
    assert_fs_panic(&disk, "reserved name '..'", "PANIC: fs: reserved name");

    // Case: overlapping extents — point shell's base at README's first sector.
    let disk = mutated_disk(&shell_readme, "fs-harden-overlap", |bytes| {
        let readme_base = get_u32_le(bytes, entry_offset(bytes, "README") + 20);
        let shell_record = entry_offset(bytes, "shell");
        put_u32_le(bytes, shell_record + 20, readme_base);
    });
    assert_fs_panic(
        &disk,
        "overlapping shell/README extents",
        "PANIC: fs: overlapping extents",
    );

    // Case: non-zero superblock reserved word (offset 12).
    let disk = mutated_disk(&shell_readme, "fs-harden-superblock-reserved", |bytes| {
        put_u32_le(bytes, 12, 1);
    });
    assert_fs_panic(
        &disk,
        "non-zero superblock reserved word",
        "PANIC: fs: reserved superblock word",
    );

    // Case: non-zero entry reserved word (offset 28) on /shell.
    let disk = mutated_disk(&shell_readme, "fs-harden-entry-reserved", |bytes| {
        let shell_record = entry_offset(bytes, "shell");
        put_u32_le(bytes, shell_record + 28, 1);
    });
    assert_fs_panic(
        &disk,
        "non-zero entry reserved word on shell",
        "PANIC: fs: reserved entry word",
    );

    // Case: unknown flag bits beyond bit0 (flags at offset 16).
    let disk = mutated_disk(&shell_readme, "fs-harden-unknown-flags", |bytes| {
        let shell_record = entry_offset(bytes, "shell");
        put_u32_le(bytes, shell_record + 16, 2);
    });
    assert_fs_panic(
        &disk,
        "unknown flag bits on shell",
        "PANIC: fs: unknown flags",
    );

    // Case: '/' in the entry name.
    let disk = mutated_disk(&shell_readme, "fs-harden-slash-name", |bytes| {
        let shell_record = entry_offset(bytes, "shell");
        bytes[shell_record + 3] = b'/';
    });
    assert_fs_panic(&disk, "'/' in shell name", "PANIC: fs: slash in name");

    // Case: non-zero bytes after the first NUL in the 16-byte name field.
    let disk = mutated_disk(&shell_readme, "fs-harden-post-nul-garbage", |bytes| {
        let shell_record = entry_offset(bytes, "shell");
        bytes[shell_record + 10] = b'X';
    });
    assert_fs_panic(
        &disk,
        "post-NUL garbage in shell name",
        "PANIC: fs: garbage after name terminator",
    );

    // Case: corrupt the NON-shell second entry (`zebra`, after `shell` in byte order) —
    // validation must cover every entry, not just /shell.
    let shell_zebra = pack_disk(
        "fs-harden-nonshell-base",
        &[("shell", shell), ("zebra", b"z".to_vec())],
    );
    let disk = mutated_disk(
        &shell_zebra,
        "fs-harden-nonshell-second-entry",
        |bytes| {
            let zebra_record = entry_offset(bytes, "zebra");
            assert_eq!(
                zebra_record,
                512 + 32,
                "zebra must be the second entry in this fixture"
            );
            put_u32_le(bytes, zebra_record + 28, 1);
        },
    );
    assert_fs_panic(
        &disk,
        "non-zero entry reserved word on non-shell second entry (zebra)",
        "PANIC: fs: reserved entry word",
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
        transcript.contains("pid=2"),
        "genwaiter must report the reused pid 2 via sys_getpid\ntranscript:\n{transcript}"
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

/// Same-parent stale generation (ADR-0004): sameparent spawns genchild7 (sleeps, then exit 7),
/// snapshots its generation via `pid_gen`, and reaps it via `wait_gen` with that exact
/// generation (blocking while the child sleeps). It then spawns genchild9 (sleeps 40 ticks,
/// then exit 9) into the reused pid (asserted `same=1`) and snapshots the new generation: a
/// `wait_gen` with the *stale* generation — and one with generation 0 — must return -ECHILD
/// (-7) immediately while the child is still alive (transcript ordering against the child's
/// post-sleep marker proves it never blocked, never reaped 9), while `wait_gen` with the
/// current generation blocks and reaps 9, and `pid_gen` on the reaped pid returns -7.
/// Temp-disk harness cloned from `wait_pid_reuse_cannot_collect_stale_child` (ad-hoc disk;
/// shipped goldens untouched by fixture).
#[test]
fn wait_same_parent_stale_generation_cannot_reap() {
    let root = workspace();
    // Held for the whole test body: the run must not overlap a rival rebuild of build/.
    let _build = build_os(&root);

    let tmp = PathBuf::from(format!("/var/tmp/opencode/waitgen-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("fs")).expect("creates the sameparent temp fs tree");

    // sameparent sits at slot 5 (0x00150000); genchild7/genchild9 share slot 6 (run sequentially).
    for (name, base) in [
        ("sameparent", "0x00150000"),
        ("genchild7", "0x00160000"),
        ("genchild9", "0x00160000"),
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
    for name in ["sameparent", "genchild7", "genchild9"] {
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
        .arg("run sameparent\\nexit\\n")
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
        "sameparent run exited {:?}\nstderr:\n{err}\ntranscript:\n{transcript}",
        status.code()
    );
    assert!(
        transcript.contains("first=7"),
        "exact-generation wait_gen must reap genchild7's status 7\ntranscript:\n{transcript}"
    );
    assert!(
        transcript.contains("same=1"),
        "genchild9 must reuse genchild7's pid (the stale check is a same-pid ABA)\ntranscript:\n{transcript}"
    );
    assert!(
        transcript.contains("stale=-7"),
        "stale-generation wait_gen must return -ECHILD\ntranscript:\n{transcript}"
    );
    assert!(
        transcript.contains("badgen=-7"),
        "generation 0 wait_gen must return -ECHILD\ntranscript:\n{transcript}"
    );
    assert!(
        transcript.contains("current=9"),
        "current-generation wait_gen must reap genchild9's status 9\ntranscript:\n{transcript}"
    );
    assert!(
        transcript.contains("free=-7"),
        "pid_gen on the reaped (free) pid must return -ECHILD\ntranscript:\n{transcript}"
    );
    let stale_at = transcript.find("stale=-7").expect("stale line present");
    let marker_at = transcript
        .find("genchild9 running")
        .expect("genchild9 marker present");
    let current_at = transcript.find("current=9").expect("current line present");
    assert!(
        stale_at < marker_at && marker_at < current_at,
        "stale=-7 must print before the sleeping child's marker and current=9 after it \
         (stale returned immediately; current blocked and reaped)\ntranscript:\n{transcript}"
    );
    assert!(
        !transcript.contains("stale=9") && !transcript.contains("badgen=9") && !transcript.contains("same=0"),
        "a stale/bad-generation wait_gen collected the reused pid's status, or the pid was not reused\ntranscript:\n{transcript}"
    );
}
