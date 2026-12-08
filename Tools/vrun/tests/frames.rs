//! S5 end-to-end tests: the spark target, the demo frame, and `--frame-out` determinism.
//!
//! These drive the real CLI binary (`CARGO_BIN_EXE_vrun`), so they pin the whole chain the session
//! promises: `examples/gpu_shader.vl` → spark bytes → the words embedded in `examples/gpu_demo.vl`
//! → a vCPU run that submits a command ring → VRAM → a byte-stable PNG.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn vrun() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vrun"))
}

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sandbox(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("creates the sandbox");
    dir
}

fn run(command: &mut Command, what: &str) -> Output {
    let output = command.output().unwrap_or_else(|error| panic!("{what}: {error}"));
    assert!(
        output.status.success(),
        "{what} failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Reads the spark program words embedded in `examples/gpu_demo.vl`.
fn embedded_spark_words(demo: &str) -> Vec<u32> {
    demo.lines()
        .filter_map(|line| {
            let rest = line
                .trim()
                .strip_prefix("mmio_write32(SPARK_DATA, 0x")?;
            let hex = rest.strip_suffix(");")?;
            u32::from_str_radix(hex, 16).ok()
        })
        .collect()
}

fn read_spark_words(bytes: &[u8]) -> Vec<u32> {
    assert_eq!(bytes.len() % 4, 0, "spark programs are whole words");
    bytes
        .chunks_exact(4)
        .map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
        .collect()
}

/// Parses the `fnv=0x...` field `vrun` prints for `--frame-out`.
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

#[test]
fn the_shader_source_compiles_to_the_words_embedded_in_the_demo() {
    let dir = sandbox("s5-spark-sync");
    let spark = dir.join("gpu_shader.spark");
    run(
        vrun()
            .arg("lang")
            .arg("build")
            .arg(workspace().join("examples/gpu_shader.vl"))
            .arg("--target=spark")
            .arg("-o")
            .arg(&spark),
        "vrun lang build --target=spark",
    );

    let compiled = read_spark_words(&fs::read(&spark).expect("the .spark file exists"));
    assert!(compiled.len() >= 2, "a shader has at least a body and HALT");
    assert!(compiled.len() <= 1024, "the spark budget is 1024 instructions");
    assert_eq!(
        compiled.last().copied(),
        Some(0),
        "spark programs end with HALT (opcode 0)"
    );

    let demo = fs::read_to_string(workspace().join("examples/gpu_demo.vl")).expect("the demo exists");
    let embedded = embedded_spark_words(&demo);
    assert_eq!(
        embedded, compiled,
        "examples/gpu_demo.vl embeds stale spark words; recompile examples/gpu_shader.vl and \
         replace the `>>> spark words` block, then update the frame hash golden"
    );
    assert_eq!(
        embedded.len() * 4,
        fs::metadata(&spark).unwrap().len() as usize,
        "every compiled byte is embedded exactly once"
    );
}

#[test]
fn spark_emit_asm_is_a_stable_listing() {
    let output = run(
        vrun()
            .arg("lang")
            .arg("build")
            .arg(workspace().join("examples/gpu_shader.vl"))
            .arg("--target=spark")
            .arg("--emit=asm"),
        "vrun lang build --target=spark --emit=asm",
    );
    let listing = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(listing.lines().count() >= 2, "one line per instruction");
    let last = listing.lines().last().expect("non-empty listing");
    assert!(last.contains("halt"), "the final instruction is HALT: `{last}`");
    assert!(listing.contains("sin"), "the shader uses sin: `{listing}`");
    assert!(listing.contains("pack"), "the shader packs colour: `{listing}`");
}

#[test]
fn spark_target_usage_errors_exit_two() {
    let output = vrun()
        .arg("lang")
        .arg("build")
        .arg(workspace().join("examples/gpu_shader.vl"))
        .arg("--target=spark")
        .output()
        .expect("runs vrun");
    assert_eq!(output.status.code(), Some(2), "no -o and no --emit is a usage error");
    assert!(stderr(&output).contains("-o <out.spark>"), "{}", stderr(&output));

    let output = vrun()
        .arg("lang")
        .arg("build")
        .arg(workspace().join("examples/hello.vl"))
        .arg("--target=spark")
        .arg("-o")
        .arg(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nope.spark"))
        .output()
        .expect("runs vrun");
    assert_eq!(
        output.status.code(),
        Some(1),
        "hello.vl is not a shader; the spark checker must reject it"
    );

    // A shader has no runtime: `--rt0=kernel` stays a usage error for the spark target.
    let output = vrun()
        .arg("lang")
        .arg("build")
        .arg(workspace().join("examples/gpu_shader.vl"))
        .arg("--target=spark")
        .arg("--rt0=kernel")
        .arg("-o")
        .arg(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("kernel.spark"))
        .output()
        .expect("runs vrun");
    assert_eq!(output.status.code(), Some(2), "spark has no kernel runtime");
    assert!(
        stderr(&output).contains("does not apply to `--target=spark`"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_demo_submits_one_frame_and_the_png_is_deterministic() {
    let dir = sandbox("s5-demo");
    let image = dir.join("gpu_demo.vbin");
    run(
        vrun()
            .arg("lang")
            .arg("build")
            .arg(workspace().join("examples/gpu_demo.vl"))
            .arg("-o")
            .arg(&image),
        "vrun lang build examples/gpu_demo.vl",
    );

    let mut runs = Vec::new();
    for name in ["first.png", "second.png"] {
        let frame = dir.join(name);
        let transcript = dir.join(format!("{name}.txt"));
        let output = run(
            vrun()
                .arg("run")
                .arg(&image)
                .arg("--headless")
                .arg("--max-instr")
                .arg("5000000")
                .arg("--frame-out")
                .arg(&frame)
                .arg("--transcript")
                .arg(&transcript),
            "vrun run --frame-out",
        );
        assert!(stderr(&output).contains("exit=0"), "{}", stderr(&output));
        assert!(
            fs::read(&transcript).expect("transcript exists").is_empty(),
            "the demo prints nothing; the frame is the evidence"
        );
        let png = fs::read(&frame).expect("the frame PNG exists");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
        assert_eq!(
            u32::from_be_bytes(png[16..20].try_into().unwrap()),
            640,
            "IHDR width"
        );
        assert_eq!(
            u32::from_be_bytes(png[20..24].try_into().unwrap()),
            480,
            "IHDR height"
        );
        runs.push((scene_fnv(&png), frame_fnv(&output)));
    }

    assert_eq!(runs[0], runs[1], "two runs of the same image are identical");
    assert_eq!(
        runs[0].1, FRAME_FNV,
        "the demo frame changed; re-eyeball /var/tmp/opencode/shots/s5-gpu-demo.png and update \
         the golden deliberately"
    );
}

/// FNV-1a over the PNG bytes, so the file itself is pinned without decoding it.
fn scene_fnv(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Golden FNV-1a of the demo's VRAM (what `vrun --frame-out` prints), pinned by the S5 session.
const FRAME_FNV: u64 = 0x1f90_675b_7866_005b;
