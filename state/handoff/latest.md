# Handoff — Post-v0.1.0 — Burst 2 (poll_key + regalloc s0–s5)

> Regenerated at the END of the burst-2 session from `state/handoff/TEMPLATE.md`. It
> supersedes the hardening-burst-1–3 handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `4b8a2d9` wait generation, `dbb71ac`/`c1b815f`/`159d51f` hardening burst, then this burst:
> `9e91d44` poll_key, `fd57b25` regalloc s0–s5, plus this EOL commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Session-start founder pick-one, answered **"1 and 2"**: implement the two remaining picks —
non-blocking key poll (needs an ADR first) and the register-allocator `s0–s5` slice — as one
burst, sequence poll → regalloc, commit + parallel panel per task, fetched/transcript drift
presented to the founder before any golden re-pin. Founder chose the recommended options at
both gates: snake self-advances on empty polls; drift Option A accepted twice (mechanical
re-pin after presentation). Contracts: ABI/OS amended only via ADR-0003 (v1.0 → v1.1,
additive); MEMORY-MAP untouched; `docs/NORTH-STAR.md` untouched; tag unmoved throughout.

## Phase / status

- Phase: Post-v0.1.0 burst 2 (poll_key + regalloc s0–s5) — **GREEN**. Both tasks committed
  and panel-approved; final S9 DoD gate 7/7 on the burst tree (workspace 551/0/2); fresh
  screenshots inspected (snake guest frame PASS; regalloc2 boot/plasma PASS/PASS).
- Commits: `9e91d44` OS: poll_key syscall 20 + snake self-advance (ADR-0003) ·
  `fd57b25` Compiler: two-class regalloc with s0-s5 callee-saved allocation · this EOL
  commit (state/handoff/activeContext only; CHANGELOG entries landed per task).
- Contracts touched: **ADR-0003 only** — `docs/specs/ABI.md` + `docs/specs/OS.md` header
  v1.0 → v1.1 with additive syscall-20 / −8 EAGAIN rows and snake policy text (task ①);
  task ② needed none (ABI §2 already designates `s0–s5` callee-saved). `MEMORY-MAP.md`,
  `docs/NORTH-STAR.md`, `Cargo.toml/Cargo.lock` diffs empty at every gate. No dependencies
  added; no tag move. `Showcase/dist/` remains gitignored/untracked. Wasm module now
  307,836 B sha256 `ddb4b8368edfa0d4628cd77af6b14884e8d4edaeb33e5c21210f6abbf45d6e9f`.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **① poll_key (ADR-0003, `9e91d44`).** Append-only syscall 20 `poll_key`: queued byte
  0–255 or new −8 `EAGAIN`, never blocks. Empty path reuses `kbd_pop()` (COUNT guard; never
  touches DATA, so no spurious IRQ clear) and completes eagerly like `sleep` (a0 set,
  mepc+4); dispatch appended after the frozen 0–19 chain; boot log now `syscalls: 0-20`.
  Wrapper/constants in `OS/apps/libv.vl` + `ERR_EAGAIN` in kernel `errors.vl`. Rejected
  alternatives recorded in the ADR: flag on `read_key` (branch on every shell keypress →
  fetched drift) and reusing −1 (ENOENT collision; 0 is a legal queued byte).
- **① Snake policy (founder picked recommended).** Sleep then poll once per turn: a
  non-reversal direction establishes the heading and advances; empty/junk/reversal keys keep
  the heading and self-advance once established; with no heading, polls neither establish
  one nor advance. Shell/paint/plasma/vtext stay blocking.
- **① R1 blocking fix.** First panel caught the first-key reversal bypass
  (`!has_heading ||` let a first `a` into `body[1]`, contradicting ADR §4). Fixed
  unconditional against initial `DIR_RIGHT`, `has_heading` set only on accepted keys
  (`snake.vl:253-255`). Smoke Runs A/B/C pin it: empty-poll wall walk (score 0, budget
  exit), clean `q` quit, and a no-heading `axx` run that must show neither death line
  (R1 verified both mutants die on the forbidden fragments by code read; no mutant rerun
  was executed — recorded honestly, not claimed).
- **① Drift (founder Option A, pre-pin presentation).** `libv.vl` is wholesale-included
  (no DCE in v1), so the wrapper grew every app +148 B (snake +232 B net after the R1 fix,
  −108 B second move), disk 214→218 sectors. Intermediate pins transcript `9ecc1704…` /
  fetched 38,032,017 were founder-accepted and re-pinned, then superseded by task ②.
- **② Two-class regalloc (`fd57b25`).** Pools `t3–t13` and `s0–s5`: barrier-crossing
  (Call/Syscall/MemCopy) single-def temps take `s` only, then spill (never a caller-saved
  reg the barrier clobbers — the soundness adaptation); non-crossing prefer `t`, overflow
  into `s`. Multi-def/undef/`AddrSlot` pins unchanged. Emitter saves exactly the assigned
  `s` set (`RegAlloc::used_s`) into slots below the spill slots; frame =
  `40 + 4·n_spilled + 4·n_saved_s + aggregates`; `ra`/`fp`/arg/spill offsets unmoved;
  single return-label epilogue restores. Halt/Unreachable bypass unchanged. No
  `trap.s`/`mem.s` change (trap frame is per-process full save/restore; `mem.s` touches
  only caller-saved regs). Spark untouched.
- **② Evidence posture.** `core.ir` byte-identical; `core.asm` byte-identical to the
  committed golden (updater ×2 sha `6cf96ffd…` both runs, post-comment-fix capture in
  `regalloc2-final-coreasm.log`); `struct_copy` FNV re-pinned two-process
  (`0xdfb0_ebb6_8398_9b6d`); MMIO large-frame premise genuinely unchanged (30 live bindings
  exceed the 17-register pool; emit-order swap mutation fails it). Drift (founder Option A):
  fetched +217,733 — save/restore overhead beats spill savings on the canonical script;
  transcript diff sizes-only (disk line + six `ls` sizes), disk 220 sectors.
- **North-star alignment:** counter 8, last audit 2026-12-09 — no audit due (due at ≥10,
  i.e. within ~2 sessions). Burst serves metrics #2/#3/#5 (in-machine demo now self-advances;
  honest toolchain — permanent poll syscall + real callee-saved allocation, observable only
  through the emulated machine). `docs/NORTH-STAR.md` still says "Next phase: S1"
  (founder-owned; untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes per task)

- **① poll_key:** round 1 R2/Q1 APPROVED, vision PASS; R1 CHANGES_REQUESTED (reversal
  major) → fixed → R1 re-review APPROVED; Q2 CHANGES_REQUESTED (evidence only) → pinned
  reruns → Q2 re-review APPROVED; fresh confirmation APPROVED. Orchestrator task-gate
  (3 cmds) PASSED pre-commit (`keypoll-task-gate.log`).
- **② regalloc:** R1/R2/Q1 APPROVED round 1; Q2 CHANGES_REQUESTED (citation defects only:
  updater sha not in cited logs, OS-build log no EXIT tail) → orchestrator pinned reruns
  (`regalloc2-final-*.log`) + fresh confirmation APPROVE → Q2 re-review APPROVED. Vision
  PASS/PASS on regalloc2 boot/plasma.

## Open risks / known debt

- **poll_key test-strength follow-ups (R1, non-blocking):** `a` never exercised as an
  accepted turn; no `ad` run (valid direction after a rejected first `a`); queued NUL-byte
  poll return untested at syscall level; syscall 21 → EINVAL untested directly.
- **Regalloc quality follow-ups:** non-crossing `s` overflow can starve a later crossing
  interval into a spill (correct, suboptimal); no pin for crossing-spills-when-`s`-exhausted
  or overflow-into-`s`; restore pinned single-`Ret` only. Halt/Unreachable liveness
  over-approximation unchanged (spills only, never miscompiles).
- **Fetched trend:** canonical fetched 37,933,892 → 38,249,750 across this burst
  (+98,125 poll, +217,733 regalloc), both founder-accepted Option A. Crossing-only tuning
  (drop non-crossing `s` overflow) is the recorded alternative if fetched ever matters.
- **Still deferred (unchanged, founder pick required):** FS follow-ups — spawn-copy panic
  after PCB (`OS/kernel/syscall.vl`), `Disk::offset` instance base (`Drivers`), kernel
  `.`/`..` name rejection, packer-cap committed unit test; memcpy fixture sentinel
  strengthening; MMIO aligned `__memcpy` caveat.
- **Residual (unchanged):** bare-pid `wait(old_pid)` same-incarnation ambiguity (needs ADR);
  orphan zombies hold PCB slots; browser canvas double-struck glyph presentation artifact
  (pre-existing, guest framebuffer hash-pinned).
- **Founder-owned nit:** `docs/NORTH-STAR.md` "Current stage" still says S1.

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; code only on a new founder pick-one. Remaining territory: FS
   follow-ups, recorded poll/regalloc test-strength follow-ups, or demo/portfolio only.
2. Alignment audit is due within ~2 sessions (counter 8, threshold ≥10): run the audit at
   counter ≥10 before executing new picked work.
3. Demo use: `docs/DEMO.md`; build with `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — `9e91d44` + `fd57b25` + this EOL commit contain the whole burst; verified
with `git status --porcelain` after committing.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| ① poll semantics + snake Runs A/B/C | `cargo test -p vrun --test smoke` | PASS 6/6 EXIT:0 (`keypoll-final-cargo-test-smoke.log`): `snake_poll_key_self_advances_on_empty_polls_and_quits_clean` (A empty-poll wall walk score 0; B clean q-quit HALT 0; C no-heading `axx` budget exit, neither death line) + `parity_golden…` |
| ① reversal guard (R1 major) closed | code read `OS/apps/snake.vl:253-255` + Run C forbidden fragments (`smoke.rs:367-371`) | R1 re-review APPROVE: bypass gone; old mutant → "hit the body", deleted-continue mutant → "hit the wall", both forbidden. No mutant rerun executed (stated, not claimed) |
| ① orchestrator task gate | `task-gate.sh "cargo test -p vrun --test smoke" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs"` | `GATE PASSED (3 command(s))` GATE_EXIT:0 (`keypoll-task-gate.log`), pins then-current transcript `9ecc1704…` / fetched 38,032,017 |
| ② vlang suite + new allocator pins | `cargo test -p vlang` | EXIT:0 (`regalloc2-vlang-final.log`): lib 136, backend_core 24 passed/1 ignored (new: crossing→s runs 42, short→t3 no-s, exact save/restore `s0@fp-44/s1@fp-48`, multi-def/AddrSlot spill pins, MMIO premise), exec 3 |
| ② mutations load-bearing | s-ineligible / drop saves / MmioWrite swap, each run + restore | FAIL EXIT:101 each (`regalloc2-mutation1.log`, `regalloc2-mutation2.log`, `regalloc2-mutation-mmio.log`); restored `regalloc2-vlang-restored.log` EXIT:0 |
| ② goldens identity | updater ×2 + `sha256sum` core.asm/core.ir + `golden_asm_and_ir` | sha `6cf96ffd8294…` identical both runs, `GOLDEN_DIFF_EXIT:0`, identity test EXIT:0 (`regalloc2-final-coreasm.log`, `regalloc2-final-goldenident.log`, updater logs EXIT:0) |
| ② drift confined (sizes-only) | canonical run + diff vs stash baseline | `regalloc2-transcript.diff`: disk 218→220 + six `ls` sizes only; fetched 38,032,017→38,249,750 (steps 38,249,779), transcript `eeaaa1ff91c417ac…` |
| Parity both runners (final values) | `cargo test -p vrun --test smoke` + `bash Showcase/build.sh` + `node Showcase/test/smoke.mjs` | EXIT:0 all (`regalloc2-repin-*.log`): transcript FNV `0x32b54c12d00acc71`, FB FNV `0x86df10cbcd989335`, fetched 38,249,750 both instances, determinism identical |
| Final S9 DoD gate (burst close) | `scripts/gates/task-gate.sh` S9 exact 7 commands (regalloc2 PNG paths substituted) | `GATE PASSED (7 command(s))` GATE_EXIT:0 (`burst2-gate.log`); workspace 551 passed / 0 failed / 2 ignored |
| Snake visual (guest frame) | `vrun --frame-out` snake script → `/var/tmp/opencode/shots/keypoll-snake.png` + @vision | **PASS** — "snake coherently positioned against the right wall… start area vacated, food intact, hit-the-wall/exit text confirms clean terminated run"; sha256 `ca033f7d9388774a1518e39cd42c09e28a469caec774e999a04ce939108a5c99`, frame FNV `319933f376b172b4` |
| Boot screenshot (visual) | `screenshot.py --out /var/tmp/opencode/shots/regalloc2-boot.png` + @vision | **PASS** — boot lines + prompt/help legible matching UART transcript despite known double-strike smearing; sha256 `2efa01d94753c858222a2c4b5ea728a131ab8365e6e602b9eee0ce8c7a529224` |
| Plasma screenshot (visual) | `screenshot.py --plasma-out /var/tmp/opencode/shots/regalloc2-web.png` + @vision | **PASS** — "canvas fully covered edge-to-edge by smooth plasma… no black bars, tears, blank patches"; overlay legible; sha256 `1360eab9c6174ba6e5aa7c8230da2064fc0135060cc23e9418ca83aabd652f29` |
| Scope/tag/contract integrity | `git status --porcelain`; per-task git-artifact logs (`keypoll-git-artifact.log`, `regalloc2-git-artifact.log`); `git rev-parse v0.1.0` | Task ① diff = ADR-0003 + additive ABI/OS v1.1 + kernel/libv/snake/tests/docs; task ② specs/NORTH-STAR/Cargo/MEMORY-MAP diff empty; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; `Showcase/dist/` untracked; wasm 307,836 B sha `ddb4b836…` |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS now **v1.1**; syscalls are
  0–20 — further change needs a new ADR + bump; MEMORY-MAP still v1), edit
  `docs/NORTH-STAR.md`, or pull deferred items forward (FS follow-ups, test-strength
  follow-ups above) without a founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a build
  artifact, never commit it. Demo: `docs/DEMO.md` (snake now self-advances in the browser;
  `docs/DEMO.md` narration still accurate — snake responds to first direction key).
- Canonical values now: fetched **38,249,750** (steps 38,249,779); transcript sha256
  `eeaaa1ff…` / FNV `0x32b54c12d00acc71`; framebuffer FNV `0x86df10cbcd989335`. Disk 220
  sectors / 112,640 B. Wasm 307,836 B (`ddb4b836…`).
- Compiler frame layout is now `40 + 4·n_spilled + 4·n_saved_s + aggregates` (saved-`s`
  slots below spill slots; fixed offsets unmoved). Scheduler parallel heap arrays in
  `OS/kernel/sched.vl` remain the pattern (never edit the frozen PCB).
- Alignment counter is 8: audit due at ≥10 (next ~2 sessions) before executing picked work.
