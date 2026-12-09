# Handoff — Post-v0.1.0 — Follow-ups burst (FS + poll/regalloc tests + adjacent)

> Regenerated at the END of the follow-ups-burst session from `state/handoff/TEMPLATE.md`. It
> supersedes the burst-2 handoff as the current entry point; earlier records are preserved in
> `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `9e91d44`
> poll_key, `fd57b25` regalloc s0–s5, then this burst: `50c9075`, `668af09`, `a1f2fe3`,
> `4f8cd4c`, `ab9d12c`, plus this EOL commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Session-start founder pick-one, answered **"picking all"**: work every remaining territory item
sequentially — FS follow-ups, recorded poll/regalloc test-strength follow-ups, demo/portfolio
close-out — plus the cheap adjacent tests/docs-only follow-ups named at the approval gate.
Approved plan T1–T6 (commit + parallel panel per task, fetched/transcript drift presented to the
founder before any re-pin, ADR/behaviour-change/founder-owned items excluded). Founder approved
the plan ("go"), then Option A at the single T2 drift gate. Contracts: **none touched** (T2 is
additive inside frozen OS §6 per panel R2 determination; ABI/OS remain v1.1 from ADR-0003);
`MEMORY-MAP`, `docs/NORTH-STAR.md` untouched; tag unmoved throughout.

## Phase / status

- Phase: Post-v0.1.0 follow-ups burst (T1–T6) — **GREEN**. All five tasks committed and
  panel-approved; final S9 DoD gate 7/7 on the burst tree (workspace 563/0/2); fresh screenshots
  inspected (boot PASS with known smear, plasma PASS, snake guest frame PASS).
- Commits: `50c9075` Drivers: Disk instance-base offset + packer-cap layout pin ·
  `668af09` OS: FS reserved-name rejection + spawn copy before PCB ·
  `a1f2fe3` Tests: close poll_key test-strength gaps ·
  `4f8cd4c` Tests: pin regalloc s-pool spill, overflow, shared epilogue ·
  `ab9d12c` Tests/docs: memcpy sentinels, MMIO caveat, step_once + waitgen pins ·
  this EOL commit (state/handoff/activeContext/CHANGELOG only).
- Contracts touched: **none** — no ADR, no version bump, no spec edits. T2's kernel changes are
  additive inside frozen OS §6/§11 (same precedent as FS hardening `c1b815f`). `Cargo.toml/lock`
  diffs empty; no dependencies added; `Showcase/dist/` remains gitignored/untracked. Wasm module
  now 308,353 B sha256 `6b553806ea5a3494d94105813c3abb0ef6c48d54dc591b43121abc029cf550b2`.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **① FS host-side (`50c9075`).** `Disk::offset` subtracts `self.base` (was const `DISK_BASE`;
  latent — the loader always maps at `DISK_BASE`, `Vm/src/lib.rs:136`), pinned by a custom-base
  test with 32-bit accesses only. The pre-existing `write8`/`write16` relative-word wart is
  untouched (identical before/after; same offset pattern in keyboard/timer/uart). Diskpack layout
  extracted to pure `image_layout(lengths)` (cap error string preserved, check still before
  allocation) with fabricated-length boundary tests at `MAX_SECTORS`/`+1` — no 512 MiB fixture.
- **② FS kernel (`668af09`).** (a) `fs_init` panics `fs: reserved name` on `.`/`..` entries
  (packer parity; defence-in-depth, unreachable from a packed disk). (b) Spawn copies the payload
  into the slot **before** `sched_spawn`; a copy failure returns `-EINVAL` instead of panicking
  after a READY PCB + gen bumps leaked. Slot-busy still precedes the copy; boot `shell_spawn`
  still panics via its wrapper. The failure arm is defensive — `fs_init` bounds already exclude
  it — and is honestly disclosed in code, not faked with a test. **Drift (founder Option A):**
  fetched +336 = 48/entry × 7 files, re-pinned both runners + current-value docs before commit;
  transcript/FB byte-identical, disk still 220 sectors.
- **③ Poll test-strength (`a1f2fe3`, tests only).** `ad` run (rejected first `a`, then accepted
  `d` walks to the wall); accepted-`a` run pinned by guest-frame FNV (`0x5ae1552bc5abbee0`) with
  an in-test up-only control (`0xbe395327331b9800`) + `assert_ne` — junkifying the `a` branch
  collapses the frame onto the control (mutant FAIL logged, `snake.vl` restored diff-quiet);
  probe fixture (never shipped) pinning queued NUL `0`, empty `-8` EAGAIN, syscall 21 `-4`.
  Probe ending deviation disclosed: budget termination + shell `exit 0` line, because `--keys`
  preload makes trailing shell-exit bytes poll1's input (would read `e`=101, not empty).
- **④ Regalloc pins (`4f8cd4c`, tests only).** Crossing temps spill at `-44(fp)` when `s0`–`s5`
  are exhausted (7 live across the last call; s saves shift to -48…-68); non-crossing overflow
  into `s0`/`s1` with `n_spilled=0` (overflow-branch mutant killed, restored diff-quiet);
  two-`Ret` function restores each `s` register once via the single shared epilogue. The
  starvation quality issue (non-crossing `s` overflow starving a later crossing interval) is
  **deliberately not pinned and not fixed** — crossing-only tuning remains a separate
  drift-gated founder pick.
- **⑤ Adjacent tests/docs (`ab9d12c`).** `runtime_mem_word` gains a 16 B leading-guard sentinel
  (closes the vacuous `dst_off==0` under-write loop; trailing sentinel kept; `.out`/`.exit`
  unchanged); a read-only src over-read remains documented as unobservable in the exec harness
  (no cheap fault placement). MMIO `__memcpy` access-width caveat in `mem.s` header + runtime
  README (comment/doc only, no enforcement, no in-tree MMIO caller). `vmachine` gains
  mtval/pc-discrimination (pre-ebreak at pc 4), loop-top timer-sync (deletion mutant killed,
  restored), masked-`mie` no-fast-forward tests + one assert-message nitpick — shipped
  `step_once` net-zero (diff hunks confined to `mod tests`). Waitgen now prints/asserts the
  reused `pid=2`, making `wait3=-7` non-vacuous.
- **North-star alignment:** counter 9, last audit 2026-12-09 — audit due at ≥10 (within ~1–2
  sessions); run it at that session start before executing picked work. Burst serves metrics
  #2/#3/#5 (hardened FS path, host/device pins, honest toolchain — permanent fixes observable
  only through the emulated machine). `docs/NORTH-STAR.md` still says "Next phase: S1"
  (founder-owned; untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes per task)

- **① FS host-side:** R1/R2/Q1 APPROVED round 1; Q2 CHANGES_REQUESTED (evidence only: exact-LBA
  `disk_pack` pin was filtered out of the gate) → orchestrator ran `cargo test -p vrun --test cli
  disk_pack` (4 passed) → Q2 re-review + fresh confirmation APPROVED.
- **② FS kernel:** R1/R2/Q1 APPROVED round 1; Q2 CHANGES_REQUESTED (48×7 attribution not in a
  committed artifact + CHANGELOG wording conflation) → docs fixes folded (attribution, split
  clauses, wasm sha, Showcase parenthesis, kernel README ordering) → Q2 re-review + fresh
  APPROVED. R1/R2 non-blocking nits folded or recorded.
- **③ Poll tests:** R1/R2/Q1 APPROVED round 1; Q2 CHANGES_REQUESTED (evidence only:
  snake-restore git proof not persisted) → orchestrator persisted `all-t3-snake-restore.log`
  (diff 0 bytes, quiet exit 0) → Q2 re-review + fresh APPROVED.
- **④ Regalloc pins:** R1/R2/Q1/Q2 APPROVED round 1, zero blocking (mutant + restore logs
  persisted upfront).
- **⑤ Adjacent:** R1/R2/Q1/Q2 APPROVED round 1, zero blocking (src-over-read residual judged
  complete-as-feasible by Q1).
- **⑥ Close-out/EOL:** this handoff's panel rides the EOL commit (see git log); final gate +
  vision evidence below.

## Open risks / known debt

- **Still deferred (unchanged, founder pick + ADR/behaviour decision required):** bare-pid
  `wait(old_pid)` same-incarnation ambiguity (needs ADR); orphan zombies hold PCB slots
  (reparenting is a behaviour change); browser canvas double-struck glyph artifact (pre-existing,
  guest framebuffer hash-pinned — a fix changes kernel console + repin); regalloc starvation
  tuning (drop non-crossing `s` overflow — fetched/disk/transcript re-pin cycle, founder drift
  gate); `SLOT_COUNT` vs `MAX_PROCS` unification nitpick; `WAIT_TARGET_GEN` is un-mutation-
  testable defense-in-depth.
- **Residuals recorded this burst (non-blocking):** Disk `write8`/`write16` relative-word wart
  (pre-existing, latent at `DISK_BASE`; same offset pattern in keyboard/timer/uart);
  `disk.rs` module-doc wording; custom-base test reads no STATUS and uses 32-bit accesses only;
  diskpack `sector_count_for` 2^32-sectors error path untested; exec-harness src over-read blind
  spot (documented in `runtime_mem_word.vl` header); accepted-`a` frame pins are brittle by
  design to intentional visual changes (the control `assert_ne` is the robust discriminator);
  regalloc pin-1 comment premise is indirect (R1 suggestion noted).
- **Fetched trend:** canonical fetched 38,249,750 → **38,250,086** this burst (+336, founder
  Option A at the T2 gate; all other tasks zero-drift by construction). Steps 38,250,115.
- **Founder-owned nit:** `docs/NORTH-STAR.md` "Current stage" still says S1.

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **run the alignment audit at counter ≥10 before executing picked
   work** (counter is 9 after this EOL; audit due within ~1–2 sessions).
2. Code only on a new founder pick-one from the remaining excluded list (Open risks above —
   ADR/behaviour-change items, each behind its own decision/drift gate) or demo/portfolio only.
3. Demo use: `docs/DEMO.md`; build with `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — the five task commits (`50c9075`…`ab9d12c`) + this EOL commit contain the whole
burst; verified with `git status --porcelain` after committing.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| ① Disk instance-base + packer cap, packed bytes identical | `task-gate.sh "cargo test -p vdev disk" "cargo test -p vrun diskpack" "cargo test -p vrun --test smoke"` + `cargo test -p vrun --test cli disk_pack` | `GATE PASSED (3)` EXIT:0 (`all-t1-gate.log`, smoke 6/6); cli log EXIT:0 4 passed incl. exact-LBA `disk_pack_writes_a_sorted_vbfs_image` (`all-t1-cli-diskpack.log`) |
| ② Reserved-name panics + spawn cases, zero output drift | `task-gate.sh` FS-hardening + invalid-disks + parity + `bash Showcase/build.sh` + `node Showcase/test/smoke.mjs` | `GATE PASSED (5)` EXIT:0 (`all-t2-gate.log`); pre-re-pin parity FAIL retained (`all-t2-parity.log`: left 38250086 vs pinned 38249750, FNV asserts passed first); re-gate after docs `GATE PASSED (3)` (`all-t2-gate2.log`), wasm sha unchanged by comment fix |
| ③ Poll gaps (ad / accepted-a / probe), mutant discrimination | `task-gate.sh "cargo test -p vrun --test smoke"` | `GATE PASSED (1)` EXIT:0, 9/9 (`all-t3-gate.log`); mutant log FAIL at `smoke.rs:495` left=`0xbe395327331b9800` (control) vs pinned `0x5ae1552bc5abbee0` (`all-t3-mutant-a.log`); restore `DIFF_BYTES:0`, status = smoke.rs + pollprobe only (`all-t3-snake-restore.log`) |
| ④ Regalloc pins, overflow mutant, goldens untouched | `task-gate.sh "cargo test -p vlang"` | `GATE PASSED (1)` EXIT:0: backend_core 27 passed/1 ignored, lib 136, exec 3, frontend 13, spark 14 (`all-t4-gate.log`); mutant FAIL (`all-t4-mutant-overflow.log`), restore diff 0 bytes (`all-t4-restore.log`) |
| ⑤ Memcpy sentinel, vmachine a–c, waitgen pid, zero drift | `task-gate.sh "cargo test -p vlang --test exec" "cargo test -p vmachine" "cargo test -p vrun --test smoke wait_pid_reuse…" "cargo test -p vrun --test smoke parity_…"` | `GATE PASSED (4)` EXIT:0: exec 3, vmachine 12, waitgen 1, parity 1 (`all-t5-gate.log`); sync mutant FAIL MTIME 0 vs 1 (`all-t5-mutant-sync.log`); Vm hunks confined to `mod tests`, mem.s comment-only (`all-t5-vm-diff.log`) |
| Final S9 DoD gate (burst close) | `task-gate.sh` S9 exact 7 commands (all-boot/all-web PNG paths) | `GATE PASSED (7 command(s))` GATE_EXIT:0 (`all-final-gate.log`); workspace **563 passed / 0 failed / 2 ignored** |
| Boot screenshot (visual) | `screenshot.py --out /var/tmp/opencode/shots/all-boot.png --plasma-out …/all-web.png` + @vision | **PASS** — "full boot sequence … `v-os> help` … fresh `v-os> _` prompt … all boot/help text remains readable" despite known double-strike smear; sha256 `f59af27b27c69ab03847aaacfb80dade99f225e425cff115caddd366220e9cb4` |
| Plasma screenshot (visual) | same capture + @vision | **PASS** — "covered edge-to-edge by smooth green/purple/blue/pink plasma swirls; no black bars, tears, blank patches"; overlay legible; sha256 `8f9289feccad8761a95b50d2358a3c9147855571675d8a740fbc699ab82e8782` |
| Snake guest frame (visual) | `vrun run … --keys 'run snake\nwaqexit\n' --frame-out /var/tmp/opencode/shots/all-snake.png` + @vision | **PASS** — "coherent 3-cell snake … single red food pellet … `snake: quit, score 0` … no garbage blocks"; steps=27,571,893 exit 0; sha256 `7348ecd978f4239b0ed44670af01ee5ee88710ef0b84acacb1aeefab769c0edd` |
| Scope/tag/contract integrity | `git status --porcelain`; per-task diffs; `git rev-parse v0.1.0` | Per-task diffs confined to approved files (T1 2 files, T2 9, T3 2, T4 1, T5 6); specs/MEMORY-MAP/NORTH-STAR/Cargo diffs empty; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; `Showcase/dist/` untracked; wasm 308,353 B sha `6b553806…` |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Alignment audit due at counter ≥10** (now 9): run it at session start before executing
  picked work; compare active plans against `docs/NORTH-STAR.md`, propose retire/re-prioritise,
  reset counter + set `last_alignment_audit`.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls 0–20 —
  further change needs a new ADR + bump; MEMORY-MAP still v1), edit `docs/NORTH-STAR.md`
  (founder-owned), or pull deferred items forward (Open risks above) without a founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a build
  artifact, never commit it. Demo: `docs/DEMO.md`.
- Canonical values now: fetched **38,250,086** (steps 38,250,115); transcript sha256
  `eeaaa1ff…` / FNV `0x32b54c12d00acc71`; framebuffer FNV `0x86df10cbcd989335`. Disk 220
  sectors / 112,640 B. Wasm 308,353 B (`6b553806…`).
- Test counts now: workspace 563/0/2; smoke 9 tests (incl. the 3 poll pins); backend_core 27+1
  ignored; vmachine 12. New fixtures: `tests/pollprobe/probe.vl` (never shipped),
  `tests/exec/runtime_mem_word.vl` leading-guard layout.
