//! The committed canonical boot smoke (`docs/specs/OS.md` §10).
//!
//! `tests/boot_smoke.keys` is the S6b script (`help\nps\nrun demo\nexit\n`) and
//! `tests/boot_smoke.expect` lists the transcript fragments the run must contain. The test builds
//! the kernel through `OS/build.sh` (the same pipeline as the session gate) and drives it with the
//! `--keys` preload, so the smoke is a repeatable in-tree regression, not just a gate one-liner.
//!
//! The fragments are deliberately loose where the transcript is timing-shaped (the demo's
//! scheduler interleaving and its `ps` state) and exact where the contract is (prompt, help list,
//! ps table header, the shell's record, the clean exit).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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

#[test]
fn the_canonical_boot_smoke_reaches_the_shell_and_exits_clean() {
    let root = workspace();
    let build = Command::new("bash")
        .arg("OS/build.sh")
        .current_dir(&root)
        .output()
        .expect("runs OS/build.sh");
    assert!(
        build.status.success(),
        "OS/build.sh failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        build.status.code(),
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let keys = read_trimmed(&root.join("tests/boot_smoke.keys"));
    let kernel = root.join("build/kernel.vbin");
    assert!(kernel.is_file(), "`{}` is missing", kernel.display());

    let output = vrun()
        .arg("run")
        .arg(&kernel)
        .args(["--headless", "--max-instr", "200000000", "--keys"])
        .arg(&keys)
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
