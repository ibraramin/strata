# Handoff — Post-v0.1.0 — Parity golden + shared `vmachine` runner core

> Regenerated at the END of the parity session from `state/handoff/TEMPLATE.md`. It
> supersedes the console-scroll handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `bc24638` =
> stale-OS check, `c00362b` = status-tests, `9130244` = GPU console scroll). The `v0.1.0` tag
> is unchanged.

## Objective (what this session was asked to deliver)

Founder pick-one for this burst (fresh session after the scroll close, tree clean at
`9130244`): **"native-vs-wasm parity golden / shared runner loop (Recommended)"**. Approved
plan: pin identical parity constants on both sides on the *unmodified duplicated* code first
(stop if they disagree), then extract validate/boot + `GpuMemory` + GPU drain + the step-loop
core into one shared host-I/O-free crate used by both `vrun` and `vshow`, wrappers keeping
their intentional policies; golden-only cut if extraction destabilises; constants unchanged
post-extraction; contracts frozen; `docs/NORTH-STAR.md` untouched; tag unmoved; close with
DoD gate → panel → handoff/state/CHANGELOG → commit → fresh session.

## Phase / status

- Phase: Post-v0.1.0 parity golden + shared-core extraction — **GREEN**. Stage-1 constants
  agreed exactly on the duplicated code and pass byte-identically after extraction;
  S9 DoD gate re-ran 7/7 (workspace 535/0/2); fresh screenshots @vision PASS/PASS.
- Commit: hash assigned at commit; subject `Parity: shared vmachine core + cross-runner golden`.
- Contracts touched: **none** — diff is the new `Vm/` crate + rewiring of `Tools/vrun`
  (`runner.rs`/`main.rs`/`corpus.rs`, `loader.rs`/`gpu_mem.rs` deleted) and `Showcase/vshow`
  (`lib.rs`, `machine.rs` deleted), the two golden harnesses (`Tools/vrun/tests/smoke.rs`,
  `Showcase/test/smoke.mjs`), root `Cargo.toml`/`Cargo.lock` (workspace member only), README
  prose (`README.md` crate map, `Showcase/README.md`, `Tools/vrun/README.md`, `Vm/README.md`),
  plus this EOL set (`state/session-state.json`, `state/handoff/latest.md`,
  `docs/activeContext.md`, `CHANGELOG.md`). `git diff -- docs/specs docs/NORTH-STAR.md
  OS/kernel OS/apps Language` empty; no dependencies added (internal workspace crates only);
  no tag move. `Showcase/dist/` remains gitignored/untracked. The wasm module changed with
  the shared core: now 296,658 B sha256
  `b1c80b94619484ac381ec1c590e8677181b3ceb1cd7dc69de605b350891cd38b` (was 296,500 B
  `00c11a4b…`); all machine outputs identical.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Founder pick-one = parity golden / shared loop.** No other deferred-hardening item
  (register allocator, word-wise `__memcpy`, `wait` pid generation, FS hardening,
  non-blocking key poll) was pulled forward.
- **Golden first (stage 1), extraction second (stage 2).** On the unmodified copies both
  sides derived identical constants: transcript FNV-1a64 `0x5577461a610535b2`, framebuffer
  FNV-1a64 `0xedd156c52ce3f205`, fetched/instr `37,880,076` (transcript sha256 `6217341e…`,
  raw framebuffer sha256 `03b7ea3b…`). Pinned natively
  (`parity_golden_canonical_script_matches_pinned_constants`, hand-rolled FNV over the
  `--transcript` bytes + parsed printed `fnv=`/`fetched=`) and in wasm (`smoke.mjs` BigInt
  FNV over transcript bytes + raw framebuffer bytes + exact instr_count) on the common
  script `help\nls\ncat /README\nexit\n` — the two smokes previously used *different*
  scripts and pinned no common hash, so no in-repo test compared native vs wasm before.
  Both passed pre-refactor; the golden-only cut point was not triggered.
- **Shared crate `vmachine` (`Vm/`, no_std+alloc, `forbid(unsafe_code)`, zero external
  deps):** owns image `validate`+`boot` (device order/reset), `GpuMemory`, `drain_gpu`,
  `step_tag`, and `step_once(machine, want_fetch, budget) -> StepOutcome` preserving the
  documented ordering (timer sync from `instr_count` → Halted/Unhandled/WFI incl.
  timer fast-forward with `TimerMissing` distinguished → caller budget decision →
  observational `fetch32` only if `want_fetch` → step → immediate GPU drain on SUBMIT),
  returning unformatted `StepRecord` trace data and typed `GpuDrainError` data.
  **Wrapper policies deliberately not unified:** vrun keeps CLI parsing, `--max-instr`
  budget, `--trace`-gated fetch, original diagnostic strings/exit codes, PNG frame-out,
  drain-error-aborts; vshow keeps the raw C ABI, cumulative `MAX_STEPS=400M` then slice
  budgets, status ints 0/1/2/3/4/5/−1, trace ring/formatting, transcript sync, embedded
  images, drain-error → transcript diagnostic + `STATUS_ERROR`. This asymmetry was the
  plan's weakest assumption (naive verbatim unification would silently change behaviour);
  the stage-1→stage-2 identical constants are the proof it held.
- **Evidence-typo note:** the fixer's `parity-derive.log` line 1 transcribes the framebuffer
  FNV with 17 hex digits (`0xeddd156c…`); that is a summary-log typo only — the authoritative
  binary stderr (`parity-native-stderr.log`) prints `fnv=0xedd156c52ce3f205`, which is the
  pinned/test-asserted constant on both sides.
- **North-star alignment:** counter 5, last audit 2026-12-09 — no audit due.
  `docs/NORTH-STAR.md` still says "Next phase: S1" (founder-owned; untouched).

## Panel outcome (parallel panel, ≥2 + ≥2 lanes)

- Dispatched in parallel in one message: R1 + R2 (`@reviewer`), Q1 + Q2
  (`@requirements-reviewer`), disjoint focuses.
- **R1 (correctness) — APPROVED**, zero blocking. Non-blocking suggestion recorded as
  follow-up: goldens pin end-to-end outputs but do not directly unit-pin `step_once`'s
  WFI fast-forward, budget-precedence, or GPU-drain-error outcomes — focused shared-core
  tests would localise regressions (see Open risks).
- **R2 (contract/determinism) — APPROVED**, zero blocking: deps internal-only, framebuffer
  FNV is over raw VRAM/FB bytes on both sides (not PNG bytes), status/exit mapping and
  wasm no-imports constraint preserved.
- **Q1 (verbatim scope) — APPROVED on re-verify.** Round 1 returned BLOCKED solely as
  "unverifiable" (its prompt carried no git evidence); the orchestrator supplied the
  re-run git evidence (tag `a648f817…` unmoved, specs/NORTH-STAR/OS/Language diff empty,
  `dist` untracked, diff limited to `Vm/` + vrun/vshow wiring) and the lane re-verified
  APPROVED with no scope finding.
- **Q2 (acceptance/evidence) — CHANGES_REQUESTED round 1, evidence only.** Gaps: panel/EOL
  rows (inherently post-panel), stage-1 ordering timestamps, wasm-sha256 prose-only,
  vision verdicts not in an artifact. Closed by the reconciliation bundle
  `/var/tmp/opencode/parity-vision-wasm.log` (both @vision verdicts verbatim, wasm
  sha256+size, tag, native stderr `fnv=`, log-mtime ordering 17:38 derive → 17:39
  stage-1 → 17:40+ stage-2 → 17:44 gate) plus this EOL regeneration; the affected Q2
  lane was re-run at reconciliation and returned **APPROVED** (all three round-1 gaps
  closed), and a fresh whole-tree confirmation lane also returned **APPROVED** with no
  blocking findings (its two non-blocking notes — `Tools/vrun/README.md` intro omitting
  `vmachine`, and this bullet's previous placeholder wording — are fixed in this commit).
  Zero unresolved blocking findings at close.

## Open risks / known debt

- **Remaining founder pick-one items (unchanged):** register allocator, word-wise
  `__memcpy`, `wait` pid generation, FS hardening, non-blocking key poll (needs ADR).
  The parked-S8 list is now empty: stale-OS, status-path tests, and parity golden/shared
  loop are all **done**.
- **R1 follow-up (non-blocking):** focused `vmachine` unit tests for `step_once`'s WFI,
  budget-precedence, and GPU-drain-error outcomes; today those paths are covered only
  end-to-end (golden + vshow status tests + corpus).
- **Accepted residual:** wrapper *policy* (budgets, trace formatting, status mapping,
  diagnostic strings) intentionally remains duplicated by design — only the machine-core
  mechanics are shared. A future change to either wrapper's policy is a behaviour change
  the golden may not catch if it does not affect the canonical script.

## Blockers

- None. Founder-owned nit only: `docs/NORTH-STAR.md` "Current stage" still says S1
  (agents must not edit it).

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; if code work is wanted, founder picks ONE item from the
   remaining deferred list above (non-blocking key poll needs an ADR first).
2. Demo use: `docs/DEMO.md`; build with `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — this commit contains the whole change; verified with
`git status --porcelain` after committing.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Stage-1 golden agreed pre-refactor (both sides, unmodified code) | native derivation run + `parity_golden…` test; Node derivation + `node Showcase/test/smoke.mjs` | transcript FNV `0x5577461a610535b2`, framebuffer FNV `0xedd156c52ce3f205`, fetched/instr `37880076` identical native vs wasm; stage-1 logs 17:39, before any stage-2 file (mtimes in `parity-vision-wasm.log`) |
| Golden unchanged post-extraction | `cargo test -p vrun --test smoke` (3 passed); `node Showcase/test/smoke.mjs` (both runs PASS incl. parity FNV/instr lines); orchestrator gate log | same constants; transcript sha256 `6217341e7a311a881fdcfac3af52e7d8256025464ede08f6371f6e7f1befdaaf`, framebuffer sha256 `03b7ea3b6ac0d57df2b9883623216f1f7735ad5a364aacff04034976fdd6b96b`, fetched `37880076` — all identical to baseline |
| Full S9 DoD gate green | `scripts/gates/task-gate.sh` with the exact 7 commands from `docs/sessions/S9-buffer.md` | `GATE PASSED (7 command(s))`, exit 0 (`/var/tmp/opencode/parity-gate.log`) |
| Workspace totals | gate log (`cargo test --workspace`) | 535 passed / 0 failed / 2 ignored (one new parity test vs the 534 baseline; the 2 ignored are pre-existing); `cargo test -p vshow` 9 passed / 1 ignored |
| Boot screenshot (visual) | `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/parity-check-boot.png` + @vision | **PASS** — "complete boot lines (uart, trap, heap, timer, kbd, gpu, disk, fs, syscalls, sched, spawn) followed by shell help and a clean `v-os>` prompt. No blank, garbled, cut-off, or striped regions."; sha256 `5c4603c5f8432bbe63fda4a4abd4a5bc8024846d0ffc5d870dd6bb321eaa5ca7` |
| Plasma screenshot (visual) | `screenshot.py --plasma-out /var/tmp/opencode/shots/parity-check-web.png` + @vision | **PASS** — "canvas is filled edge-to-edge with a bright multi-colour plasma swirl in green, purple, yellow and teal, with no blank or corrupted/striped regions"; sha256 `2f85ada0e19c329cf45c18636262d332b1cce0da8602bc8f9ca95208a6ae7a5e` |
| Scope/tag/contract integrity | `git status --porcelain`; `git diff --name-only -- docs/specs docs/NORTH-STAR.md OS/kernel OS/apps Language`; `git rev-parse v0.1.0`; `git ls-files Showcase/dist` | only `Vm/` + vrun/vshow wiring/tests/docs + EOL set; forbidden-path diff empty; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; dist untracked |
| Wasm identity | `sha256sum Showcase/dist/vshow.wasm` | 296,658 B, sha256 `b1c80b94619484ac381ec1c590e8677181b3ceb1cd7dc69de605b350891cd38b` (was 296,500 B `00c11a4b…`) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts, edit
  `docs/NORTH-STAR.md`, or pull the remaining deferred list forward without a
  founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a
  build artifact, never commit it. Demo: `docs/DEMO.md`. Wasm module is now 296,658 B
  (`b1c80b94…`) — update any doc that quotes the old size/hash.
- Runner changes now land in `Vm/src/lib.rs` (`step_once`); wrapper policy stays in
  `Tools/vrun/src/runner.rs` / `Showcase/vshow/src/lib.rs`. Edit only the shared core
  once — the parity golden will fail if the two runners ever diverge again.
