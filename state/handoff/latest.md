# Handoff — S7a — disk, VBFS, GPU driver

> Regenerated at the END of the S7a session from `state/handoff/TEMPLATE.md`. It supersedes the S6b
> handoff; the next session starts at `docs/sessions/S7b-apps.md`.

## Objective (what this session was asked to deliver)

Move V-OS onto real storage and a real driver (brief: `docs/sessions/S7a-disk-fs-gpu-driver.md`):
a PIO disk model + `vrun disk pack` (VBFS), a kernel FS with `fs_init` (panic on a missing/invalid
disk), real `open`/`read`/`close`/`readdir`, spawn from disk (embedded images removed, `/shell`
loaded at boot), shell `ls`/`cat`/`hexdump`, a GPU driver ring with `gpu_submit` +
`gpu_upload_shader`, and a `gputest` app proving the driver end to end via a captured frame. The
periodic north-star alignment audit (counter 10) was due at session start and was run.

## Phase / status

- Phase: S7a — **GREEN**. DoD gate 9/9 with the brief's commands
  (`/var/tmp/opencode/s7a-gate.log`: `GATE PASSED (9 command(s))`, every step `PASS`, exit 0 — the
  only change is the documented `\$?` quoting fix in step 8, whose literal form fails exactly
  there, `/var/tmp/opencode/s7a-gate-literal-fails.log`). Workspace 525 passed, 0 failed, 1
  ignored (gate step 9; includes the 2-test smoke binary). Gate step 3 `cargo test -p vdev -p
  vgpu` = 86 passed. Clippy exit 0, six crates (`/var/tmp/opencode/s7a-clippy.log`). Corpus 11/11
  (`/var/tmp/opencode/s7a-corpus.log`). Boot run `steps=119944975 fetched=119944956 exit=0`;
  missing-disk run `steps=20960149 exit=1` with `PANIC: disk: missing or empty`; fresh clippy
  target; both frames byte-identical over three runs; @vision **PASS** on both PNGs.
- Commit: `S7a: disk, VBFS, GPU driver` (hash assigned at commit).
- Contracts touched: **none** — `git diff -- docs/specs` is empty; no ADR needed. `Cpu/`,
  `Gpu/src`, `Language/vasm`, `Language/vlang/src`, `Drivers/src/{uart,timer,keyboard}.rs` and
  every frozen golden are untouched; no new dependencies. Additive surfaces: `vdev::Disk`,
  `vrun --disk` + `vrun disk pack` (both frozen ABI §5 flags/commands, now implemented), and the
  S7a OS stage.
- North-star alignment audit (counter 10 → 0): S7a (disk + drivers + apps loaded from FS), S7b
  (the four demo apps) and S8 (browser exhibit) map 1:1 onto success metrics #2/#5 and #1/#4; no
  retire/re-prioritise proposed; the ROADMAP cut list already protects metrics 1/2. Drift notes:
  the founder-owned NORTH-STAR "Current stage" line still says S1 (not edited); the ROADMAP status
  header was stale and is refreshed in this session's commit (bookkeeping).

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S6b handoff, the S7a brief, OS §3/§6/
   §7/§8/§11, MEMORY-MAP §3–4/§8/§9, ABI §3/§5; ran the alignment audit (above).
2. Wrote the contract-dense core directly (one writer): `vdev::Disk` + unit tests; `vrun disk pack`
   + `--disk` + loader/corpus wiring + CLI tests; the kernel modules `disk.vl`, `fs.vl`, `gpu.vl`,
   `bytes.vl`, `errors.vl`; rewired `syscall.vl` (FS/GPU/spawn-from-disk) and `main.vl` (init
   order); the shell's `ls`/`cat`/`hexdump`; `libv` GPU/hex helpers; `gputest`; `OS/fs/README`;
   `OS/build.sh` (disk pipeline, embedded generator removed); docs.
3. Iterated on real runs: the first boot already reached the shell from disk; the S6b quoting trap
   was reproduced and fixed with `\$?`; gputest's first frame was correct but shifted up because
   the console scrolls the *whole* framebuffer after the app, so `gputest` now homes the console
   (syscall 17) before drawing — the final frame is unshifted and the gate run fell from 156.8 M to
   119.9 M steps.
4. Captured both screenshots, three-run determinism with a sha256/cmp log, @vision on each, the
   9-command gate, the workspace suite, clippy, the corpus, extra evidence (hexdump, ps, missing
   and bad-magic disks), then the panel and the closing commit.

## Decisions made (append-only; the full list is in `state/session-state.json`)

- **Disk device is a pure PIO model.** `Disk::with_image` pads a partial image to whole sectors
  (`sector_count = ceil(len/512)`); commands complete synchronously; an out-of-range LBA sets the
  error bit and leaves DATA unchanged; reserved CMD values are ignored; no IRQ in v1. The runner
  always maps it — no `--disk` means 0 sectors, which the kernel reports as a missing disk.
- **`--disk` is a plain host-file load.** `vrun run --disk FILE` reads the bytes and hands them to
  the device (host I/O stays in vrun). An unreadable path is a runtime error (exit 1), not usage.
- **The packer's format is exactly OS §6.** Superblock at sector 0 (16 B used), 64 × 32-byte
  entries at sectors 1–4, data from sector 5, files in byte order of their names, each on a sector
  boundary, zero-padded tail. `flags` bit0 marks a file executable when its first four bytes are
  the `.vbin` magic `VBIN` (informational: spawn validates the header itself). Rejects >64 files,
  names >15 bytes, `/` or NUL in a name, non-UTF-8 names and non-regular files.
- **`fs_init` mounts before anything can run.** It copies the table into kernel memory
  (`mem_alloc(64*32)`), validates every entry (non-empty NUL-terminated name, `base_lba ≥ 5`,
  `base ≤ sectors`, `byte_len ≤ (sectors - base) * 512`) and panics on: 0–4 sectors
  (`PANIC: disk: missing or empty`), a superblock that is not VBFS/version 1 (`PANIC: fs: bad
  magic` / `bad version`), a count >64, or any bad entry. `sectors > 1 MiB` is rejected to keep
  the byte-range arithmetic overflow-free.
- **One kernel-wide descriptor table (16 entries, fds 3–18).** Each entry records its owner pid;
  `read`/`close` validate ownership (a foreign or closed fd is `-EBADF`), a 17th open is
  `-ENOSPC`, `read` clamps to EOF and advances the offset, `readdir` copies up to the caller's
  length but returns the full name length (`0` = end). `sys_exit` calls `fs_close_all(current)`
  before zombifying the PCB, so an app cannot leak descriptors.
- **Spawn validates before it copies and copies last.** Lookup (`-ENOENT`), header read into a
  heap scratch, magic/version, slot-base alignment, the 48 KiB − 24 cap, entry aligned/inside,
  `stack_top == base + 64 KiB`, and the file really holds `24 + size` bytes (`-EINVAL`); slot busy
  (`-EBUSY`); then `sched_spawn` (a full table is `-ENOSPC` with no slot written) and finally the
  payload straight into the slot. Interrupts are off inside the trap handler, so the new process
  cannot run half-copied. The S6b "copy before -ENOSPC" risk is closed by this order.
- **`gpu_init` owns a 128-entry heap ring; HEAD is monotonic.** Ring index is `HEAD & 127`, so the
  published span is structurally ≤ the ring; a submit larger than the ring is `-EINVAL`.
  `gpu_submit` copies records with byte-safe loads (unaligned app buffers are legal), appends
  `{op = 6, 0…}` on `flags` bit0, writes CMD_HEAD then SUBMIT (`gpu_upload_shader` writes
  PROG_SEL → LEN → ADDR/DATA per byte). Apps never touch MMIO.
- **`gputest` = the end-to-end driver proof.** Slot 5; clears the console (syscall 17) so its frame
  is not scrolled away, uploads a 3-instruction hand-encoded spark program
  (`MOVI r28, 64` / `PACK r31` / `HALT` → opaque red) with an invalid-slot negative check,
  submits FILL/LINE/TRI/SHADE + PRESENT through syscall 13 and exits 0. The spark words are the
  frozen LANGUAGE §9.2 encoding; compiling shaders from sources is S7b's plasma pipeline.
- **The embedded app table is gone.** `OS/build.sh` builds `shell` (slot 0) and `gputest` (slot 5),
  checks their headers, copies the complete `.vbin` files plus `OS/fs/README` into `build/fs/`, and
  packs `build/disk.img`; the kernel spawns `/shell` from the disk at boot. `demo`, `crash`, the
  `OS/build/gen/embedded.vl` generator and the S6b boot demo are deleted (OS §3 removed them at
  S7a); slots 6–7 are free.
- **The committed smoke is the S7a stage script.** `tests/boot_smoke.keys` =
  `help\nls\ncat /README\nrun gputest\nexit\n`; `tests/boot_smoke.expect` asserts the prompt, help,
  the listing, README text, gputest's success line and `goodbye`; `Tools/vrun/tests/smoke.rs`
  builds through `OS/build.sh`, runs with `--disk`, and holds a static build lock so its two tests
  cannot race on `build/`.
- **Spawn/FS panics are now emulator-pinned.** The second smoke test boots four bad disks: a
  `/shell` with bad magic, a valid header with a non-slot `load_addr`, a disk without `/shell`
  (all → `PANIC: boot: shell spawn failed`, exit 1) and a foreign superblock (→ `PANIC: fs: bad
  magic`, exit 1).
- **Console scrolling still shifts everything.** The framebuffer has no text buffer, so a newline
  past row 29 shifts the whole 640×480 image up 16 rows. `gputest` homes the console first; the
  gate script still scrolls the README text, which is why `cat /README` is cheap (~22 M steps) but
  `hexdump /README` is ~311 M (34 lines, ~20 scrolls). Parked for S9 (GPU blit or text grid).
- **Doc bookkeeping.** Root README status and the ROADMAP status line were stale (S2); both now say
  S7a complete / next S7b. NORTH-STAR remains founder-owned and untouched.

## Open risks / known debt

- The FS is read-only and flat: `open` flags must be 0, no write/unlink/mkdir, no directories, no
  stat (sizes come from read-to-EOF), names ≤15 bytes. FS writes are explicitly out of S7a scope.
- `readdir` copies `min(name_len, buffer_len)` bytes but returns the full name length, so a caller
  must size its buffer for 15 bytes + NUL (the shell does).
- `fs_init` does not reject duplicate names, overlapping extents or non-zero `reserved` words; the
  packer cannot produce them, all reads are bounded, and only a hand-crafted image could — hardening
  for S9 if it matters.
- The console is still pixel-painted: a scroll is a 1.19 MB blit (~4–6 M instructions); `hexdump
  /README` is ~311 M steps vs the 400 M gate budget. This is the dominant S7b/S8 cost risk.
- `wait` authorises by parent pid only (no generation counter); no S7a app spawns children, and the
  shell waits only on pids it spawned — S9 hardening.
- `Disk::offset` subtracts the constant `DISK_BASE` rather than `self.base` (same pattern as the
  other device models); the loader always maps at `DISK_BASE`, so `Disk::at(other)` is latent
  test-only debt.
- `read_key` blocking is only exercised by a run whose queue empties *and* refills; a single
  scripted preload drains once. A no-keys run idles to its budget (exit 1).
- No preemption while the kernel runs (interrupts stay disabled in the handler); kernel code is
  expected to be bounded/panicking.
- Reviewer/requirements lanes have no shell (unchanged since S1): their verdicts are static, and
  the orchestrator's gate/clippy/corpus logs plus the committed regression tests are the execution
  evidence.

## Blockers

- None.
- **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
  founder-owned and must not be edited by agents.

## Next actions (ordered)

1. Start a **fresh** session with the S7b kickoff prompt from `docs/sessions/S7b-apps.md`; read this
   handoff first.
2. S7b: `paint` (slot 1), `snake` (slot 2), `plasma` (slot 3, build-time spark compile → upload),
   `vtext` (slot 4); extend `OS/build.sh` to the seven-file disk; shell aliases/help; four app
   transcripts + four inspected PNGs (release-mode runs).
3. Parked follow-ups: console scroll cost (GPU blit/text grid), `wait` pid generation, word-wise
   `__memcpy`, register allocator (S9), sema reserved rule for runtime symbols, constant-aggregate
   materialisation, CLI success-path tests for `--emit`/`-o`, FS hardening (duplicate/overlap/
   reserved validation), `Disk::offset` base.

## Uncommitted files

None at close — the closing commit contains the whole S7a change set (`git show --stat`).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 9/9 | the brief's exact `scripts/gates/task-gate.sh …` block (`/var/tmp/opencode/s7a-gate-cmd.sh`) | `GATE PASSED (9 command(s))`, every step `PASS`, exit 0 (`/var/tmp/opencode/s7a-gate.log`). **Quoting note:** step 8 is `bash -c '…; test $? -eq 1'` inside a double-quoted argument, so the outer shell expands `$?` to the previous status (`test 0 -eq 1`). The literal form was run and fails exactly there (`/var/tmp/opencode/s7a-gate-literal-fails.log`: `FAIL`, `test 0 -eq 1`, `GATE FAILED`); the run script carries `\$?`, after which step 8 passes on a real exit 1. |
| Kernel builds from disk inputs | gate step 2 (`bash OS/build.sh`) | `wrote build/kernel.vbin (entry=0x00000000 load=0x00000000 size=58617 stack_top=0x000f0000)`; shell payload 26,944 (+24 = 26,968 in the listing), gputest 12,286 (+24 = 12,310); `wrote build/disk.img (3 files, 85 sectors, 43520 bytes)` |
| VBFS listing | gate step 4 transcript (`/var/tmp/opencode/s7a/boot.txt`) | `v-os> ls` → `README 529` / `gputest 12310` / `shell 26968` (byte order, sizes = payload + 24) |
| `cat /README` | gate step 4 transcript | the full README text 25–35, incl. `V-OS README` and `Everything runs on the emulated CPU` |
| Scripted boot reaches the shell, runs gputest, exits 0 | gate step 4 | `steps=119944975 fetched=119944956 exit=0`; `gputest: 7 records + present, scene ok`, `exit 0`, `v-os> exit`, `goodbye` |
| Prompt + README in the gate transcript | gate steps 5–6 (`grep -q`) | both `PASS` |
| Frame written | gate step 7 (`test -s`) | `PASS`; 1,229,438 B, 640×480 RGBA |
| Missing disk panics and exits 1 | gate step 8 (no `--disk`) | `steps=20960149 exit=1`, `disk: 0 sectors`, `PANIC: disk: missing or empty` (`/var/tmp/opencode/s7a-evidence/missing.txt` + `.log`) |
| Foreign disk panics and exits 1 | `--disk /var/tmp/opencode/s7a-evidence/bad-magic.img` (5 sectors, `XXXX` superblock) | `steps=20851562 exit=1`, `PANIC: fs: bad magic` (`/var/tmp/opencode/s7a-evidence/bad-magic.txt` + `.log`) |
| Spawn validation (negative) | `Tools/vrun/tests/smoke.rs::the_boot_panics_on_invalid_disks_and_unvalidated_shell_images` (gate step 9) | 4 emulator cases: bad-magic `/shell`, non-slot `load_addr`, missing `/shell` → `PANIC: boot: shell spawn failed`; foreign superblock → `PANIC: fs: bad magic`; every case exit 1; smoke binary `2 passed` in the gate |
| GPU driver → frame (end to end) | gate step 4 `--frame-out` + the app's own `sys_gpu_upload`/`sys_gpu_submit` | sha256 `bbd668b219c773ea74f74bd47605818ac5051560812fa088ff7e68cdd05d7912`; **@vision PASS** (full text `/var/tmp/opencode/s7a-vision.txt`): "Overall: PASS — scene is unshifted … triangle apex … base y~420 … red square x~480..576 y~300..395", text rows 0–3 `gputest: …` / `exit 0` / `v-os> exit` / `goodbye`; defects only the known 1–3 px x=0 glyph clipping + cursor underline |
| Boot console screenshot | `--keys "help\nls\nexit\n"` → `/var/tmp/opencode/shots/s7a-boot.png` | sha256 `4dc61d9f01628412d3bc32f5f992ef66bc536b7e9216fc9be6ea71e822607947`; **@vision PASS**: "lines 1–15 are ALL visible, in the exact expected order … gpu: ring 128 entries, status 0x4 … between the kbd: and disk: lines"; full boot log + help + 3-line ls (529/12310/26968) + goodbye recorded verbatim in `/var/tmp/opencode/s7a-vision.txt` |
| Shell `hexdump` | `--keys "hexdump /README\nexit\n"` | `steps=311405280 exit=0`, 34 lines of `0xNNNN: 16 hex bytes | ASCII` (`/var/tmp/opencode/s7a-evidence/hexdump.txt` + `.log`) |
| `ps` after an app run | `--keys "run gputest\nps\nexit\n"` | `exit 0`, then `pid state slot exit name` / `1 running 0 0 shell` / `ps: layout ok` (the child was reaped) (`.../ps.txt` + `.log`) |
| Workspace | gate step 9 (`cargo test --workspace`) | 525 passed, 0 failed, 1 ignored (incl. the 2-test smoke binary) |
| vdev/vgpu unit tests | gate step 3 (`cargo test -p vdev -p vgpu`) | 40 + 46 = 86 passed; the disk suite covers read/window/error/write/reserved/bounds/empty/partial/no-IRQ/clone rules |
| Clippy (fresh, isolated target) | `CARGO_TARGET_DIR=/var/tmp/opencode/s7a/clippy-target cargo clippy --workspace --all-targets -- -D warnings` (echoed in the log) | exit 0, six crates `Checking`, no warnings (`/var/tmp/opencode/s7a-clippy.log`) |
| Corpus | `cargo run -q -p vrun -- test` | `11 passed, 0 failed` (`/var/tmp/opencode/s7a-corpus.log`) |
| Determinism | three runs of the final image, `cmp` on transcript and PNG | `BOOT: 3/3 byte-identical (transcript + png)`; transcript sha256 `2ba0515dbd68242d44fae9f6dd4e4d5dc24d6bf1dc21de348680b40f69e3c867`, PNG sha256 `bbd668b2…`; all three `steps=119944975` (`/var/tmp/opencode/s7a-determinism/sha256-cmp.log`) |
| Boot smoke committed (OS §10) | `cargo test -p vrun --test smoke` | `2 passed` — the canonical S7a script plus the four-case spawn/FS negative test |
| Contracts frozen | `git diff -- docs/specs`; `git diff -- Cpu Gpu/src Language/vasm Language/vlang/src Drivers/src/uart.rs Drivers/src/timer.rs Drivers/src/keyboard.rs` | both empty |
| No new dependencies | `git diff -- Cargo.toml Cargo.lock` | empty |
| Gate pinned to the final tree | the gate was re-run after the last source edit (`/var/tmp/opencode/s7a-gate.log`; the same kernel/disk sizes as the build log) | 9/9 PASS; no source file changed after it (only the two README cost lines, this handoff, state/activeContext and CHANGELOG) |

## Panel outcome (4 lanes + re-reviews, disjoint scopes)

**Round 1** (verdicts against the pre-fix tree):

- **R1 (kernel correctness: disk/FS/GPU/spawn) — CHANGES_REQUESTED, 1 BLOCKING (test infra).** The
  two smoke tests both call `bash OS/build.sh` without serialization while `OS/build.sh` rewrites
  `build/` in place — a race that the final-tree workspace run had not exercised. Everything else
  it checked (fs_init bounds, fd ownership/EOF/offset math, spawn order incl. PCB-before-copy,
  ring wrap/HEAD/TAIL, byte-wise records, device/kernel constants, driver boundary, unit tests)
  traced clean. Minors: duplicate/overlap/reserved FS validation, `Disk::offset` base, present-only
  submit (recorded as intentional), emulator coverage for the fs_init panic branches.
- **R2 (format/CLI/device/determinism) — APPROVED.** VBFS offsets/reserved fields/sort/zero-pad,
  validation exit codes, MEMORY-MAP §8 register behaviour, `--disk`/`--window`/usage/exit codes,
  panic order before syscall_init/sched_init, determinism (3/3 + shas), boot smoke, evidence
  honesty. Minors: `Disk::offset` base, reserved/duplicate validation, byte-vs-char name limit.
- **Q1 (verbatim scope) — APPROVED.** All 8 brief tasks present with citations; the hand-encoded
  spark constant-colour program judged *inside* S7a's driver proof, not S7b's shader pipeline; no
  contract/ADR changes; NORTH-STAR untouched; out-of-scope items absent. Pending-EOL notes only.
- **Q2 (DoD/evidence) — CHANGES_REQUESTED, evidence only.** The gate, boot, missing-disk panic,
  GPU frame, hexdump, ps, workspace/determinism/clippy/corpus and the PIO error tests were all
  confirmed; the open items were the **missing bad-magic transcript** and the **missing
  emulator-level spawn-validation negative test** (the brief's evidence row).

**Round 2** (re-review of the fixes + one fresh whole-tree lane):

- **R1 — CHANGES_REQUESTED on one residual:** the build lock was released before the tests read
  `build/kernel.vbin`/`build/disk.img`, so a rival rebuild could still tear a run. **Fixed** by
  returning the guard from `build_os` and holding it for the whole test body (both tests serialized;
  smoke `2 passed`, 35.4 s).
- **Q2 — APPROVED.** Both evidence gaps are closed with readable artifacts (bad-magic transcript
  `PANIC: fs: bad magic` exit 1; four-case smoke negative test green in the gate), and every prior
  claim is un-stale (sizes, transcripts, shas, 3/3 determinism, 525/0/1, clippy exit 0, corpus
  11/11, vision shas unchanged).
- **Fresh whole-tree lane — APPROVED.** It confirmed the tree/cleanup (no `SPAWN_IMAGE`, no
  `OS/build/gen`, demo/crash gone), frozen specs, no new dependencies, final gate consistency
  (525/0/1, smoke 2 tests, boot/missing-disk steps), screenshots/vision shas, determinism, clippy,
  corpus, the OS §2 init order, the ABI §3 syscall table, no app MMIO, the disk pipeline, and doc
  honesty; its only notes were the (then-fixed) lock scope and a stale ~157 M cost figure in two
  READMEs (now ~120 M).

**Round 3** (final confirmation of the guard-scope fix):

- **R1 — APPROVED.** The guard is acquired before `OS/build.sh`, returned, bound as a named
  `let _build` in both tests and never dropped early; every artifact read and every `vrun run` is
  inside its span; no other test reads `build/` without it; panic/poison recovery is sound. The
  re-run gate shows the same markers (9/9, workspace 525, smoke 2 tests, identical step counts).

Zero unresolved blocking findings across the four families; every round-1 blocking item was fixed
and mutation/artefact-verified, and the final gate + clippy + determinism were re-run on the
committed tree.

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S7b-apps.md` → `docs/specs/{OS.md §9/§3/§10, LANGUAGE.md §9, MEMORY-MAP.md §3–4}`.
- The S7a surfaces are pinned: `OS/kernel/{disk,fs,gpu}.vl` (device/FS/driver rules),
  `OS/kernel/syscall.vl` (spawn-from-disk order), `OS/apps/libv.vl` (GPU record builders),
  `OS/build.sh` (the disk pipeline), `Drivers/src/disk.rs` (frozen registers),
  `Tools/vrun/src/diskpack.rs` (VBFS bytes) and `tests/boot_smoke.*` (S7a stage script).
- `--disk build/disk.img` is mandatory for any kernel run; a no-disk run panics by design.
- `gputest` homes the console before drawing — if S7b apps paint full-screen scenes, do the same
  or the shell's next lines will scroll the artwork.
- Do not: edit `docs/specs/*` without an ADR, add FS writes/directories (out of scope), pull S8
  work forward, or claim a GPU/screenshot result without an @vision verdict + sha256.
