# Handoff — Post-v0.1.0 — Focused `vmachine` `step_once` unit tests

> Regenerated at the END of the step-tests session from `state/handoff/TEMPLATE.md`. It
> supersedes the parity handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `bc24638` =
> stale-OS check, `c00362b` = status-tests, `9130244` = GPU console scroll, `ce99fc4` =
> parity golden + shared `vmachine` core). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder pick-one (fresh session after the parity close, tree clean at `ce99fc4`):
**"Focused step_once tests (Recommended)"** — the parity panel's R1 follow-up: "goldens pin
end-to-end outputs but do not directly unit-pin `step_once`'s WFI fast-forward,
budget-precedence, or GPU-drain-error outcomes". Approved plan: 9 in-crate `#[cfg(test)]`
tests appended to `Vm/src/lib.rs` only (zero shipped code), covering WFI fast-forward,
budget precedence in both directions, and GPU drain-error via a hand-built GPU-only `Bus`;
`DeadlockKind::TimerMissing` comment-only (unreachable by construction); 3 mutation
spot-checks; contracts frozen; `docs/NORTH-STAR.md` untouched; tag unmoved; close with DoD
gate → panel → handoff/state/CHANGELOG → commit → fresh session.

## Phase / status

- Phase: Post-v0.1.0 focused `step_once` tests — **GREEN**. 9/9 new tests pass, all three
  mutations killed and undone, S9 DoD gate re-ran 7/7 (workspace 544/0/2); fresh
  screenshots @vision PASS/PASS.
- Commit: hash assigned at commit; subject `Tests: pin vmachine step_once WFI/budget/GPU-drain outcomes`.
- Contracts touched: **none** — diff is `Vm/src/lib.rs` only (+277 lines, single append hunk
  `@@ -481,0 +482,277 @@`, entirely inside the new `#[cfg(test)] mod tests`), plus this EOL set
  (`state/session-state.json`, `state/handoff/latest.md`, `docs/activeContext.md`,
  `CHANGELOG.md`). `git diff --name-only -- docs/specs docs/NORTH-STAR.md OS/kernel OS/apps
  Language Cargo.toml Cargo.lock` empty; no dependencies added; no tag move.
  `Showcase/dist/` remains gitignored/untracked. Wasm module unchanged: 296,658 B sha256
  `b1c80b94619484ac381ec1c590e8677181b3ceb1cd7dc69de605b350891cd38b`.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Founder pick-one = focused `step_once` tests.** No other deferred-hardening item
  (register allocator, word-wise `__memcpy`, `wait` pid generation, FS hardening,
  non-blocking key poll) was pulled forward.
- **9 tests, in-crate `#[cfg(test)]` module appended to `Vm/src/lib.rs`** (no `Cargo.toml`
  change, no new deps): `wfi_fast_forward_wakes_at_deadline_without_retiring` (timer armed
  via direct device writes + `mie` bit0 before stepping; retire is `Executed` pc→pc+4,
  `mtime()==10` reachable only via the fast-forward, `instr_count` unchanged),
  `bare_wfi_deadlocks_at_step_once`, `budget_session_exhausted_on_running_machine_does_not_step`
  + `budget_slice_exhausted_on_running_machine_does_not_step` (no step taken),
  `halted_state_beats_session_budget` (`Halted{status:7}`),
  `unhandled_trap_state_beats_slice_budget` (`cause 3, mtval 0, pc 0`),
  `deadlocked_suspended_beats_session_budget`, the key pin
  `wakeable_suspended_fast_forwards_before_slice_budget_returns` (`SliceExhausted` returned
  AFTER the fast-forward side effect — `mtime==10`, still `Suspended`, no step), and
  `gpu_submit_without_framebuffer_is_drain_error_and_stays_pending` (hand-built GPU-only
  `Bus`; exact `StepRecord` pc/next/`Executed` + exact drain message; `submit_pending()` still
  true). `DeadlockKind::TimerMissing` is documented unreachable by construction
  (`can_assert` implies `device_as::<Timer>` is `Some`; `device_as`/`device_as_mut` are
  symmetric) — no fake test.
- **Mutation spot-checks (each exit 101, undone by reversing the edit):** M1 budget match
  duplicated before the state loop → 4 precedence tests fail; M2 `fast_forward_to_deadline`
  call skipped → both WFI fast-forward tests fail; M3 drain error swallowed as `Stepped` →
  the GPU drain-error test fails. Logs in `/var/tmp/opencode/step-tests-mutations.log`.
- **North-star alignment:** counter 6, last audit 2026-12-09 — no audit due. This pick
  serves metrics #3/#5 (deterministic tests; nothing faked — tests pin the real shared core
  both runners use). `docs/NORTH-STAR.md` still says "Next phase: S1" (founder-owned;
  untouched).

## Panel outcome (parallel panel, ≥2 + ≥2 lanes)

- Dispatched in parallel in one message: R1 + R2 (`@reviewer`), Q1 + Q2
  (`@requirements-reviewer`), disjoint focuses, evidence bundle at
  `/var/tmp/opencode/step-tests-evidence.log`.
- **R1 (correctness/test adequacy) — APPROVED**, zero blocking. Non-blocking suggestions
  recorded as follow-ups (see Open risks): mtval/pc both 0 in the ebreak test; loop-top
  timer sync not pinned; no masked-`mie` case; one assert-message nitpick.
- **R2 (contract/determinism) — APPROVED**, zero blocking: every added line inside
  `#[cfg(test)]` (`Vm/src/lib.rs:483-758`), no shipped line altered, no deps/forbidden
  strings/nondeterminism sources, wasm and gate hashes unchanged.
- **Q1 (verbatim scope) — APPROVED**, zero blocking: WFI/budget/GPU-drain-each mapped to
  named tests; no deferred item pulled forward; tag/contracts/NORTH-STAR holds verified
  against the evidence bundle's git records.
- **Q2 (acceptance/evidence) — APPROVED**, zero blocking: every claim mapped to a log or
  sha-pinned artifact; mutation logs fail exactly the targeted tests; gate log binds PASS
  lines to exit codes. Its one non-blocking note (clippy log lacked an exit-code line) was
  closed by the orchestrator's pinned re-run (`CLIPPY_EXIT:0`,
  `/var/tmp/opencode/step-tests-clippy2.log`).
- Zero unresolved blocking findings; no lane disagreement. The EOL commit below is the
  ritual's last step.

## Open risks / known debt

- **Remaining founder pick-one items (unchanged):** register allocator, word-wise
  `__memcpy`, `wait` pid generation, FS hardening, non-blocking key poll (needs ADR).
  The parked-S8 list remains empty and the R1 parity follow-up is now **done**.
- **R1 suggestions from this panel (non-blocking, follow-ups only):** (a) the
  unhandled-trap test (`Vm/src/lib.rs:641-668`) cannot distinguish `mtval` from `pc` (both
  0 at `ebreak` pc 0) — a pre-`ebreak` instruction (trap pc 4) would pin both; (b) deleting
  the loop-top timer sync (`Vm/src/lib.rs:407-410`) survives all 9 tests — a
  `tick_instrs = 1` setup with one pre-WFI instruction would pin it; (c) no case arms the
  timer with `mie` bit0 clear — `Deadlock(Suspended)` with `mtime` unchanged would pin that
  no fast-forward side effect occurs when masked (`Vm/src/lib.rs:420-438`); nitpick: reword
  the `submit_pending` assert message (`Vm/src/lib.rs:756`).
- **Accepted residual (unchanged):** wrapper *policy* (budgets, trace formatting, status
  mapping, diagnostic strings) intentionally remains duplicated by design — only the
  machine-core mechanics are shared, and only those mechanics are unit-pinned here.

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
| 9 new `step_once` tests pass | `cargo test -p vmachine` | 9 passed / 0 failed (`/var/tmp/opencode/step-tests-orchestrator.log`) |
| Tests are discriminating (mutations killed) | M1 budget-before-state, M2 skip fast-forward, M3 swallow drain error; each `cargo test -p vmachine`, then undone | M1 exit 101, 4 fail; M2 exit 101, 2 fail; M3 exit 101, 1 fail; green rerun after undo (`/var/tmp/opencode/step-tests-mutations.log`) |
| Clippy clean | `cargo clippy -p vmachine --all-targets -- -D warnings; echo CLIPPY_EXIT:$?` | `CLIPPY_EXIT:0` (`/var/tmp/opencode/step-tests-clippy2.log`) |
| Full S9 DoD gate green | `scripts/gates/task-gate.sh` with the exact 7 commands from `docs/sessions/S9-buffer.md` | `GATE PASSED (7 command(s))`, exit 0 (`/var/tmp/opencode/step-tests-gate.log`) |
| Workspace totals + hashes unchanged | gate log (`cargo test --workspace`, Node smoke) | 544 passed / 0 failed / 2 ignored (535 baseline + 9); transcript sha256 `6217341e7a311a881fdcfac3af52e7d8256025464ede08f6371f6e7f1befdaaf`, framebuffer sha256 `03b7ea3b6ac0d57df2b9883623216f1f7735ad5a364aacff04034976fdd6b96b`, fetched `37880076` — all identical to baseline |
| Boot screenshot (visual) | `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/step-tests-boot.png` + @vision | **PASS** — "complete V-OS boot with kernel log lines through shell spawn, the full shell help output, and a clean final `v-os>` prompt in both the framebuffer console and UART terminal, with no garbled, cut-off, or striped regions"; sha256 `159298733766455ea24c3541a775fb4634236ba1106a1ad4913c0fde3ee233f3` |
| Plasma screenshot (visual) | `screenshot.py --plasma-out /var/tmp/opencode/shots/step-tests-web.png` + @vision | **PASS** — "canvas fills its entire frame with a smooth, continuous multi-colour plasma swirl in green, purple, blue, and yellow, with no blank, corrupted, or striped regions (aside from the small "plasma: frame 3 shaded" text overlay in the top-left corner)"; sha256 `d4d908e6f8c5ebbdc46cfdee89303cf4eaae399f654686a2dc525eced3c13eaf` |
| Scope/tag/contract integrity | `git status --porcelain`; `git diff --name-only -- docs/specs docs/NORTH-STAR.md OS/kernel OS/apps Language Cargo.toml Cargo.lock`; `git rev-parse v0.1.0`; `git ls-files Showcase/dist` | only `Vm/src/lib.rs` (+ EOL set at close); forbidden-path diff empty; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; dist untracked |
| Wasm identity | `sha256sum Showcase/dist/vshow.wasm` | 296,658 B, sha256 `b1c80b94619484ac381ec1c590e8677181b3ceb1cd7dc69de605b350891cd38b` (unchanged — tests never ship) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts, edit
  `docs/NORTH-STAR.md`, or pull the remaining deferred list forward without a
  founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a
  build artifact, never commit it. Demo: `docs/DEMO.md`. Wasm module is 296,658 B
  (`b1c80b94…`) — update any doc that quotes the old size/hash.
- Runner changes now land in `Vm/src/lib.rs` (`step_once`, line ~403); its unit tests are
  the `#[cfg(test)]` module at the end of the same file. Wrapper policy stays in
  `Tools/vrun/src/runner.rs` / `Showcase/vshow/src/lib.rs`. Edit only the shared core
  once — the parity golden will fail if the two runners ever diverge again.
