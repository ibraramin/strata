# S7a — Disk, VBFS, GPU driver (`OS/`, `Drivers/`, `Tools/vrun`)

## Goal

Move the OS onto its real storage and GPU: keyboard/disk host models, VBFS packer + kernel FS,
shell loads apps from disk, GPU driver with `gpu_submit`/`gpu_upload_shader`, and a first GPU test
app. End state: boot with `--disk`, `ls`/`cat /README` work, and a GPU test frame is captured.

## Read first

1. `state/*`, `docs/activeContext.md`, the S6b handoff.
2. `docs/specs/OS.md` §6 (VBFS layout incl. `reserved u32`), §3 (paths, spawn validation), §7 (GPU
   driver boundary), §8 (ls/cat/hexdump), §11 (panic on missing disk).
3. `docs/specs/MEMORY-MAP.md` §8 (disk PIO), §3–4 (GPU regs, spark window), §9 (IRQs).
4. `docs/specs/ABI.md` §3 (`gpu_submit` flags, `gpu_upload_shader`), §5 (`disk pack`).
5. This brief.

## Inputs / contracts

OS.md v1. Embedded spawn table is removed this session; a missing/invalid disk must panic clearly.
The disk ships `/shell`, `/gputest`, `/README` now; slots 1–4 apps land in S7b.

## Tasks

1. `vdev`: disk model (PIO, 512-byte sectors, `--disk FILE`, error status, no IRQ) and keyboard
   polish (IRQ ack, COUNT) if not already complete; unit tests for both.
2. `vrun disk pack <dir> -o <disk.img>`: deterministic ordering, VBFS superblock + 64-entry table,
   sector-aligned data, validation errors (>64 files, >15-char names).
3. Kernel: disk driver, `fs_init` (panic on bad/missing disk), `open/read/close/readdir` by absolute
   `/name`, spawn from FS with header/slot validation; shell `ls`, `cat /file`, `hexdump /file`;
   demo/crash embedded images removed; `/shell` loads from disk at boot.
4. GPU driver: ring (128 entries in kernel heap), `gpu_submit` (records + optional PRESENT flag),
   `gpu_upload_shader` via the spark window, error handling; `libv` GPU helpers.
5. `gputest` app (slot 5): deterministic FILL/LINE/TRI scene via syscalls, PRESENT, exit 0; add to
   disk. This proves the driver end-to-end before the full apps land.
6. `README` file in the disk image (explains the stack from inside the machine).
7. Tests/evidence: boot with disk (`help\nls\ncat /README\nrun gputest\nexit\n`): transcript contains
   file listing, README text, gputest success; frame PNG shows the test scene. Missing-disk run must
   exit 1 with `PANIC:`. PIO error path unit test. Screenshots: boot console, gputest frame.
8. READMEs: `OS/README.md` (FS map, driver boundary), `Drivers/README.md`, `Tools/vrun/README.md`
   (disk pack), `Gpu/README.md` (upload flow).

## Out of scope

The four demo apps (S7b), wasm, FS writes/directories.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s7a && mkdir -p /var/tmp/opencode/s7a /var/tmp/opencode/shots" \
  "bash OS/build.sh" \
  "cargo test -p vdev -p vgpu" \
  "cargo run -p vrun -- run build/kernel.vbin --disk build/disk.img --headless --max-instr 400000000 --keys \"help\\nls\\ncat /README\\nrun gputest\\nexit\\n\" --transcript /var/tmp/opencode/s7a/boot.txt --frame-out /var/tmp/opencode/shots/s7a-gputest.png" \
  "grep -q 'v-os>' /var/tmp/opencode/s7a/boot.txt" \
  "grep -q 'README' /var/tmp/opencode/s7a/boot.txt" \
  "test -s /var/tmp/opencode/shots/s7a-gputest.png" \
  "bash -c 'cargo run -p vrun -- run build/kernel.vbin --headless --max-instr 50000000; test $? -eq 1'" \
  "cargo test --workspace"
```

Then inspect the gputest PNG (`@vision`) and record verdict + sha256.

## Evidence / handoff

- Rows: FS pack → file listing; cat → README text; disk error → panic; GPU driver → frame;
  spawn validation → negative test; screenshots → verdicts.
- Commit `S7a: disk, VBFS, GPU driver`. EOL ritual + panel (R1 FS/driver correctness,
  R2 format/panic/determinism, Q1 scope, Q2 DoD incl. inspection).

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md and the S6b handoff, then execute
> docs/sessions/S7a-disk-fs-gpu-driver.md. Implement disk+VBFS+packer+FS syscalls+spawn from disk,
> GPU driver + gputest app, missing-disk panic. Gate, inspect the PNG, panel, state/handoff, commit.
