# Handoff — Post-v0.1.0 — `wait` pid generation

> Regenerated at the END of the waitgen session from `state/handoff/TEMPLATE.md`. It
> supersedes the step-tests handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `bc24638` =
> stale-OS check, `c00362b` = status-tests, `9130244` = GPU console scroll, `ce99fc4` =
> parity golden + shared `vmachine` core, `2084477` = `step_once` unit tests). The `v0.1.0`
> tag is unchanged.

## Objective (what this session was asked to deliver)

Founder pick-one for this burst (continued in-session after the step-tests close at
`2084477`, tree clean): **"wait pid generation (Recommended)"**. Approved plan: internal-only
generation following the `WAIT_KIND` parallel-array precedent (`PID_GEN`/`PARENT_GEN`/
`WAIT_TARGET_GEN` heap arrays in `OS/kernel/sched.vl`, authorisation in `sys_wait`), frozen
PCB layout and pid=index+1 numbering unchanged, regression test via
genparent/genchild/genwaiter apps on an ad-hoc disk (shipped apps cannot reach the hazard);
canonical transcript/framebuffer identical. During execution the parity fetched count drifted
+2,848 (new kernel paths on the boot path); the founder explicitly accepted the drift
("Accept drift, update goldens") with output hashes unchanged, so the pinned constants and
current-value docs were updated. Contracts frozen; `docs/NORTH-STAR.md` untouched; tag
unmoved; close with DoD gate → panel → handoff/state/CHANGELOG → commit → fresh session.

## Phase / status

- Phase: Post-v0.1.0 wait pid generation — **GREEN**. Regression test passes, mutation
  killed, S9 DoD gate re-ran 7/7 on the updated goldens (workspace 545/0/2); fresh
  screenshots @vision PASS/PASS.
- Commit: hash assigned at commit; subject `Kernel: pid generation for wait authorisation`.
- Contracts touched: **none** — diff is `OS/kernel/sched.vl` (+70, incl. a post-panel
  comment-only wording fix verified binary-identical: `kernel.vbin` sha256 `04df7711…`
  unchanged across rebuild), `OS/kernel/syscall.vl` (+14), `tests/waitgen/*.vl` (new),
  `Tools/vrun/tests/smoke.rs` (new test + parity `FETCHED` constant), `Showcase/test/smoke.mjs`
  (parity constant), current-value count docs (`README.md`, `Showcase/README.md`,
  `docs/DEMO.md`), plus this EOL set (`state/session-state.json`, `state/handoff/latest.md`,
  `docs/activeContext.md`, `CHANGELOG.md`). `git diff --name-only -- docs/specs
  docs/NORTH-STAR.md Cargo.toml Cargo.lock OS/build.sh OS/apps` empty; no dependencies added;
  no tag move. `Showcase/dist/` remains gitignored/untracked. Wasm module changed with the
  kernel: now 300,442 B sha256
  `937f769dc0c9308faf6979abe772ad2fc7f2eabfc71ff1d7f4937c875ba033db` (was 296,658 B
  `b1c80b94…`); all machine outputs identical.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Founder pick-one = wait pid generation, internal-only design.** `PID_GEN` is incremented
  at spawn allocation (first occupant → 1), `PARENT_GEN` is stamped with the spawner's
  generation (0 for the kernel-boot shell), `WAIT_TARGET_GEN` records the target generation
  when a wait blocks. `sys_wait` now returns `-ECHILD` on parent-generation mismatch or
  recorded-target-generation mismatch *before* any reap, and clears the record on reap/ECHILD
  paths. Frozen PCB, pid=index+1, ps records, shell=pid 1, and `sched_exit` wake-all are
  unchanged. The monotonic-pid alternative was rejected (canonical transcript churn,
  `pcb_at` indexing surgery, observable pid semantics) — see Open risks for the residual
  bare-pid case it would have closed.
- **Regression test on an ad-hoc disk** (`tests/waitgen/{genparent,genchild,genwaiter}.vl` +
  `wait_pid_reuse_cannot_collect_stale_child` in `Tools/vrun/tests/smoke.rs`): shell pid 1;
  genparent (pid 2) spawns genchild (pid 3), prints `genparent child=3`, exits without
  waiting; shell reaps it; genwaiter reuses pid 2 and `wait(3)` must print `wait3=-7`
  (`-ECHILD`), not the stale child's status 7. The shipped disk (7 files/213 sectors) and
  canonical goldens are untouched — the test packs shell + the 3 apps onto a temp disk.
  Mutation (parent-gen check deleted) → test FAILS with `wait3=7`; undone → PASS.
- **Fetched-count drift accepted by founder:** gate run 1 failed *only* on parity fetched
  (37,882,924 vs pinned 37,880,076; transcript/framebuffer FNV+sha PASS on both runners).
  Constants updated in `smoke.rs` + `smoke.mjs`; docs updated to fetched 37,882,924 /
  steps 37,882,952 (verified by canonical rerun, diff-to-fetched still 28). Precedent: the
  console-scroll session's count change with identical output hashes.
- **North-star alignment:** counter 7, last audit 2026-12-09 — no audit due. This pick
  serves metrics #2/#5 (apps inside the machine; nothing faked — the kernel genuinely
  distinguishes process incarnations). `docs/NORTH-STAR.md` still says "Next phase: S1"
  (founder-owned; untouched).

## Panel outcome (parallel panel, ≥2 + ≥2 lanes)

- Dispatched in parallel in one message: R1 + R2 (`@reviewer`), Q1 + Q2
  (`@requirements-reviewer`), disjoint focuses, evidence bundle at
  `/var/tmp/opencode/waitgen-evidence.log`.
- **R1 (correctness) — APPROVED**, zero blocking: no path found where a stale zombie can be
  reaped by the wrong generation (check precedes reap; generations stamped once at spawn;
  only FREE slots re-spawn). Non-blocking notes recorded below (test does not assert the
  waiter's pid reuse; orphan zombies now permanently hold a PCB slot; target-gen check is
  un-mutation-tested defense-in-depth; `SLOT_COUNT` vs `MAX_PROCS` nitpick).
- **R2 (contract/determinism) — APPROVED**, zero blocking: PCB byte-identical to frozen
  `OS.md:59-62`, pid numbering/ps layout unchanged, `-ECHILD` is the existing ABI meaning,
  goldens consistent at 37,882,924 on both runners, shipped disk dimensions unchanged.
- **Q1 (verbatim scope) — APPROVED**, zero blocking: pick + plan mapped; the only extras are
  the founder-accepted drift updates; monotonic-pid alternative verifiably not taken; holds
  intact.
- **Q2 (acceptance/evidence) — CHANGES_REQUESTED round 1, evidence only** (clippy exit not
  pinned in its log). Closed by the orchestrator's pinned rerun (`CLIPPY_EXIT:0`,
  `/var/tmp/opencode/waitgen-clippy2.log`) and an affected-lane re-review returning
  **APPROVED**. (Orchestrator note: the first re-review follow-up was misaddressed to the R1
  session; caught via `task_status`, corrected, and both lanes then returned their proper
  verdicts — R1 original APPROVED, Q2 re-review APPROVED.)
- Zero unresolved blocking findings; no lane disagreement on substance.

## Open risks / known debt

- **Remaining founder pick-one items (unchanged):** register allocator, word-wise
  `__memcpy`, FS hardening, non-blocking key poll (needs ADR). Parked-S8 list remains empty;
  the S6b/S7a wait-generation risks are **resolved** for parent-incarnation/blocked paths.
- **Residual by API design:** a bare-pid `wait(old_pid)` from the *same* parent incarnation
  still names whoever currently holds that pid — generation cannot cross the ABI without an
  ADR (append-only syscall or monotonic pids are the routes if founder wants full closure).
- **R1 notes (non-blocking):** (a) the regression test asserts `wait3=-7` but not that
  genwaiter actually reused pid 2 — print/assert the waiter's pid to close a vacuity path;
  (b) a zombie whose parent incarnation is gone is now permanently unreapable (no
  reparenting) and holds its PCB slot forever — correct (never a wrong reap) but repeated
  orphan spawning can exhaust the 8-entry table; the waitgen test itself leaves genchild in
  this state; (c) `WAIT_TARGET_GEN` is defense-in-depth (a blocked parent is the only
  process that can reap its child, so it cannot change under it) and is un-mutation-tested;
  (d) `sys_wait` range-checks with `SLOT_COUNT` while the gen arrays use `MAX_PROCS` (both 8
  today).
- **Wrapper-policy residual (unchanged):** budgets/trace/status mapping intentionally remain
  duplicated in vrun/vshow; the parity golden (now fetched 37,882,924) catches divergence on
  the canonical script only.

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
| Regression test: reused parent pid cannot collect stale child | `cargo test -p vrun --test smoke wait_pid_reuse_cannot_collect_stale_child` | PASS (1 passed; `waitgen-orchestrator.log` direct rerun); asserts `genparent child=3` + `wait3=-7`, rejects `wait3=7` |
| Mutation sensitivity | delete parent-gen check in `sys_wait`, rerun test, undo | FAILED with `wait3=7` (stale reap), exit 101; PASS after undo (`/var/tmp/opencode/waitgen-mutations.log`) |
| Canonical outputs unchanged; count drift only | canonical rerun `vrun run --headless --max-instr 400000000 --keys help\nls\ncat /README\nexit\n` | `steps=37882952 fetched=37882924 exit=0`; transcript sha256 `6217341e7a311a881fdcfac3af52e7d8256025464ede08f6371f6e7f1befdaaf` identical (`waitgen-canonical.err`, `waitgen-transcript.bin`) |
| Full S9 DoD gate green (run 2, updated goldens) | `scripts/gates/task-gate.sh` with the exact 7 commands from `docs/sessions/S9-buffer.md` | `GATE PASSED (7 command(s))`, exit 0 (`/var/tmp/opencode/waitgen-gate2.log`); run 1 failed only on the fetched pin (`waitgen-gate.log`) |
| Workspace totals | gate2 log (`cargo test --workspace`) | 545 passed / 0 failed / 2 ignored (544 baseline + 1 new test) |
| Boot screenshot (visual) | `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/waitgen-boot.png` + @vision | **PASS** — "complete V-OS boot log (uart/fb, trap, heap, timer, kbd, gpu, disk, fs, syscalls, sched, spawn shell pid 1, launch), followed by `v-os> help` output listing commands and apps, and a clean trailing `v-os>` prompt… no blank/corrupted, garbled, cut-off, or striped regions"; sha256 `34eeb9da382df53aafbee7acaace67915d3cb73d237f50bc0ab1b1a27a5dcbd4` |
| Plasma screenshot (visual) | `screenshot.py --plasma-out /var/tmp/opencode/shots/waitgen-web.png` + @vision | **PASS** — "canvas fills its frame edge-to-edge with a smooth, continuous multi-colour plasma swirl in purple, lime green, teal, and blue, with no blank, corrupted, or striped regions (aside from a small "plasma: frame 3 shaded" text overlay in the top-left corner)"; sha256 `4a59771d7cc208ead28e496577cefed58ad18e89509bec781e8e820632529cdb` |
| Scope/tag/contract integrity | `git status --porcelain`; `git diff --name-only -- docs/specs docs/NORTH-STAR.md Cargo.toml Cargo.lock OS/build.sh OS/apps`; `git rev-parse v0.1.0`; `git ls-files Showcase/dist` | kernel + tests + goldens/docs + EOL set only; forbidden-path diff empty; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; dist untracked |
| Wasm identity | `sha256sum Showcase/dist/vshow.wasm` | 300,442 B, sha256 `937f769dc0c9308faf6979abe772ad2fc7f2eabfc71ff1d7f4937c875ba033db` (was 296,658 B `b1c80b94…` — kernel grew) |
| Comment-only post-panel edit is binary-identical | `bash OS/build.sh` after `sched.vl` header-comment edit | `build/kernel.vbin` sha256 `04df77117bfdfd5cc652f2124f812643ae58b676f8bb983824faad1a6e54e3b1` before and after (`waitgen-comment-rebuild.log`) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts, edit
  `docs/NORTH-STAR.md`, or pull the remaining deferred list forward without a
  founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a
  build artifact, never commit it. Demo: `docs/DEMO.md`. Wasm module is now 300,442 B
  (`937f769d…`) — update any doc that quotes the old size/hash.
- Canonical fetched count is now **37,882,924** (steps 37,882,952) on both runners;
  transcript `6217341e…` / framebuffer `03b7ea3b…` unchanged. Kernel scheduler state that
  must not enter the frozen PCB lives in parallel heap arrays in `OS/kernel/sched.vl`
  (`WAIT_KIND`, `WAKE_AT`, `PID_GEN`, `PARENT_GEN`, `WAIT_TARGET_GEN`) — follow that
  pattern, not a PCB edit.
