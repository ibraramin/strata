# Handoff — Post-v0.1.0 — synthetic vshow status-path tests (2/3/4/5)

> Regenerated at the END of the status-tests session from `state/handoff/TEMPLATE.md`. It
> supersedes the stale-OS handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `b633c00`
> = post-tag docs commit, `bc24638` = stale-OS check). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder pick-one for this burst (continuing in the stale-OS session at founder direction,
tree clean at `bc24638`): **"vshow status tests (Recommended) — tests-only proof of
halt-nonzero/trap/deadlock/budget status paths; zero shipped-behavior risk."** Approved
plan: synthetic `vasm`-assembled images in the `Showcase/vshow` inline test module only;
statuses 2/3/4 as normal tests, status 5 `#[ignore]`d with a logged release evidence run;
contracts frozen; `docs/NORTH-STAR.md` untouched; tag unmoved; close with DoD gate →
4-lane panel → handoff/state/CHANGELOG → commit → fresh session.

## Phase / status

- Phase: Post-v0.1.0 status-path tests — **GREEN**. Debug suite pins 2/3/4, the release
  budget run pins 5, S9 DoD gate re-ran 7/7 (workspace 534/0/2), all baseline hashes
  identical, fresh screenshots @vision PASS/PASS.
- Commit: hash assigned at commit; subject `Tests: pin vshow status paths 2/3/4/5`.
- Contracts touched: **none** — diff is `Showcase/vshow/src/lib.rs` (test module only,
  +52 lines, zero shipped-code hunks) and `Showcase/README.md` (one Tests-section
  paragraph), plus this EOL set (`state/session-state.json`, `state/handoff/latest.md`,
  `docs/activeContext.md`, `CHANGELOG.md`). `git diff -- docs/specs docs/NORTH-STAR.md`
  empty; no dependencies added (`vasm` was already a `vshow` dependency); no tag move.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Founder pick-one = synthetic `vshow` status-path tests.** No other deferred-hardening
  item (console scroll, register allocator, word-wise `__memcpy`, `wait` pid generation,
  FS hardening, non-blocking key poll) or parked-S8 item (parity golden/shared loop) was
  pulled forward; each remains gated on an explicit founder pick-one.
- **Design: inline synthetic-image tests; budget test ignored + release evidence.**
  `synthetic_kernel` builds VBIN bytes via the public `vasm::assemble(source, 0).to_bytes()`;
  `assert_reaches_terminal` asserts `create_from(&kernel, DISK_IMG) == STATUS_RUNNING`,
  steps to the terminal status, then pins the post-terminal no-op (same status returned,
  `instr_count` unchanged). Programs: `li a0, 7; halt` → 2 (`exec_halt` reads a0, Cpu
  `machine.rs:778-781`); bare `ebreak` → 3 (`mtvec == 0`); bare `wfi` → 4 (mie bit0 clear,
  timer never armed); tight `j loop` → 5 at cumulative `MAX_STEPS`. The budget test is
  `#[ignore]`d (400M steps by design) with the exact release command in its comment and in
  `Showcase/README.md`; the approved alternative (test-only `MAX_STEPS` hook) was rejected
  because it would change shipped code for tests. **Weakest assumption (accepted):**
  bare-metal images exercise the same `run_slice` mapping as the embedded OS — true by
  construction (only image bytes differ; loader acceptance is asserted via `create == 0`).
- **North-star alignment:** counter 3, last audit 2026-12-09 — no audit due.
  `docs/NORTH-STAR.md` still says "Next phase: S1" (founder-owned; untouched).

## Panel outcome (round 1 — all lanes APPROVED, no re-review needed)

- **R1 (test correctness) — APPROVED.** Each synthetic program verified to pin its claimed
  path through `run_slice` (halt/a0, ebreak/mtvec==0, wfi deadlock branch, cumulative-steps
  budget), post-terminal no-op valid via the `lib.rs:124` early return, thread-local
  session isolation sound. Notes only (unbounded-looking step loop is bounded by
  `MAX_STEPS`; correctness depends on frozen ISA/vasm contracts).
- **R2 (contract/determinism) — APPROVED.** Zero shipped-code hunks, no new dependency,
  tag/contracts intact, dist untracked, gate hashes/size identical, README disclosure of
  the ignored budget test accurate, no forbidden strings.
- **Q1 (verbatim scope) — APPROVED.** All four status tests present with every
  approved-plan element (create/terminal/no-op asserts, ignore rationale + release command
  in test comment and README); no creep; holds honored.
- **Q2 (acceptance/evidence) — APPROVED.** Every DoD item mapped to a durable log
  (verification table below); budget log proves the ignored test was selected and ran
  (4.86 s ≪ 120 s ceiling), not filtered out; totals 534/0/2 verified from the gate log.

## Open risks / known debt

- **Remaining founder pick-one items (unchanged):** console scroll cost, register
  allocator, word-wise `__memcpy`, `wait` pid generation, FS hardening, non-blocking key
  poll (needs ADR); parked S8: native↔wasm parity golden/shared runner loop. Both
  stale-OS and status-test items are **done** — removed from the parked lists.
- **Budget-test residual (accepted, disclosed):** status 5 is not exercised by the default
  debug suite — it runs only via the documented release command
  (`cargo test --release -p vshow --lib tests::budget_exhaustion_reports_status_5 --
  --ignored --exact --nocapture`, 4.86 s evidence this session). A future `MAX_STEPS`/
  `run_slice` change must re-run it. Never commit `Showcase/dist/`.

## Blockers

- None. Founder-owned nit only: `docs/NORTH-STAR.md` "Current stage" still says S1
  (agents must not edit it).

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; if code work is wanted, founder picks ONE item from the
   remaining lists above (non-blocking key poll needs an ADR first).
2. Demo use: `docs/DEMO.md`; build with `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — this commit contains the whole change; verified with
`git status --porcelain` after committing.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Statuses 2/3/4 pinned by normal tests | `cargo test -p vshow --lib` | exit 0 — `halt_nonzero_reports_status_2 ... ok`, `unhandled_trap_reports_status_3 ... ok`, `deadlock_reports_status_4 ... ok`, budget `ignored, runs 400M steps...`, `9 passed; 0 failed; 1 ignored` (`/var/tmp/opencode/status-tests.log`) |
| Status 5 budget path exercised | `cargo test --release -p vshow --lib tests::budget_exhaustion_reports_status_5 -- --ignored --exact --nocapture` (timed) | exit 0, 5 s wall — `budget_exhaustion_reports_status_5 ... ok`, `1 passed ... finished in 4.86s`, 9 filtered out (proves selection, not filtering) (`/var/tmp/opencode/status5.log`) |
| Full S9 DoD gate green | `scripts/gates/task-gate.sh` with the exact 7 commands from `docs/sessions/S9-buffer.md` | `GATE PASSED (7 command(s))`, exit 0 (`/var/tmp/opencode/status-gate.log`) |
| Workspace totals | summed `test result:` lines in gate log | 534 passed / 0 failed / 2 ignored (baseline 531/0/1 + 3 fast tests + 1 ignored budget test) |
| Determinism + wasm unchanged | gate smoke (×2) + `sha256sum Showcase/dist/vshow.wasm` | transcript `6217341e…daaf`, framebuffer `03b7ea3b…76fdd6b96b`, fetched 220,884,459, 2/2 byte-identical; wasm 294,080 B sha256 `d1c1d4312dde869159a9e3aa859be33982a18d6072b570408c7c671b3081cbfb` (`/var/tmp/opencode/status-hashes.log`) |
| Gate screenshots exist (s9-clean set) | gate commands 5–6 `test -s /var/tmp/opencode/shots/s9-clean-{boot,web}.png` | PASS in gate log; those exact PNGs were @vision PASS in the post-tag session (shas `34ee6e3a…` / `40f2bdede…`) — distinct from this session's captures below |
| Boot screenshot (visual, this session) | `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/status-check-boot.png` + @vision | **PASS** — "Canvas shows V-OS boot text … `spawn: shell pid 1 from /shell` … `v-os> help` … ending at `v-os> _`; no overlap or error text"; sha256 `0fa06e7420038e117b91ef747b1a29a97aa3751a48464231518a245b35256b4d` (`/var/tmp/opencode/status-screenshot.log`) |
| Plasma screenshot (visual, this session) | `screenshot.py --plasma-out /var/tmp/opencode/shots/status-check-web.png` + @vision | **PASS** — "filled edge-to-edge with a colorful plasma/swirl pattern … `plasma: frame 3 shaded`"; sha256 `9d72b547387ddf0a69abf8d6a09625e01a2a3694d059769e97224750fa715f11` |
| Scope/tag/contract integrity | `git status --porcelain`; `git diff --stat`; `git rev-parse refs/tags/v0.1.0` | only `Showcase/vshow/src/lib.rs` + `Showcase/README.md` + EOL docs; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; specs/NORTH-STAR diff empty |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts, edit
  `docs/NORTH-STAR.md`, or pull the remaining deferred/parked lists forward without a
  founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a
  build artifact, never commit it. Demo: `docs/DEMO.md`. Budget-status evidence (if
  `run_slice` ever changes): the release command in `Showcase/README.md` Tests section.
