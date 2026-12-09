# Handoff — Post-v0.1.0 — stale-OS check in Showcase/build.sh

> Regenerated at the END of the stale-OS session from `state/handoff/TEMPLATE.md`. It
> supersedes the post-tag handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `b633c00`
> = post-tag docs commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder pick-one for this session (via the kickoff options, **not** pulled forward):
**"Stale-OS check (Recommended) — smallest build-script guard; prevents stale-OS demo; no
contract/hash churn."** Approved plan: `Showcase/build.sh` auto-rebuilds the OS when
artifacts are missing **or stale**; only `Showcase/build.sh` + `Showcase/README.md` change
in code; contracts frozen; `docs/NORTH-STAR.md` untouched; tag unmoved; close with DoD
gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.

## Phase / status

- Phase: Post-v0.1.0 stale-OS check — **GREEN**. S9 DoD gate re-ran 7/7 on the changed
  tree (`/var/tmp/opencode/stale-gate.log`), workspace 531 passed / 0 failed / 1 ignored,
  all baseline hashes identical, fresh screenshots @vision PASS/PASS.
- Commit: hash assigned at commit; subject `Stale-OS: auto-rebuild stale OS in Showcase/build.sh`.
- Contracts touched: **none** — code diff is `Showcase/build.sh` + `Showcase/README.md`
  only, plus this EOL set (`state/session-state.json`, `state/handoff/latest.md`,
  `docs/activeContext.md`, `CHANGELOG.md`). `git diff -- docs/specs docs/NORTH-STAR.md`
  empty; no Rust, no dependencies, no tag move.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Founder pick-one = stale-OS check.** No other deferred-hardening item (console scroll,
  register allocator, word-wise `__memcpy`, `wait` pid generation, FS hardening,
  non-blocking key poll) or parked-S8 item (parity golden/shared loop, synthetic `vshow`
  status tests) was pulled forward; each remains gated on an explicit founder pick-one.
- **Design: auto-rebuild on stale (approved over fail-fast / always-rebuild /
  content-hash stamp).** `Showcase/build.sh:26-40`: missing-artifact branch unchanged; else
  branch runs `find OS Language/runtime Cpu Drivers Gpu Language/vasm Language/vlang
  Tools/vrun Cargo.toml Cargo.lock -type f ! -name '*.md' -newer <artifact>` against both
  artifacts and runs `bash OS/build.sh` on the first hit, logging `stale OS input <path>`.
  Fresh artifacts skip the rebuild; `*.md` edits never trigger it. **Weakest assumption
  (accepted in the approved plan):** timestamps track content — a bare `touch`/checkout
  costs one harmless rebuild; symlinked inputs are invisible to `find -type f` and a
  backdated touch can false-negative (content-hash stamp is the recorded alternative).
- **North-star alignment:** counter 3, last audit 2026-12-09 — no audit due.
  `docs/NORTH-STAR.md` still says "Next phase: S1" (founder-owned; untouched).

## Panel outcome (round 1, then evidence/EOL fixes + re-review)

- **R1 (correctness) — APPROVED.** Branch ordering, `-newer` strictness against both
  artifacts, `*.md` exclusion, and `set -euo pipefail` safety verified at
  `Showcase/build.sh:26-40`; notes only (symlinks invisible to `-type f`; logged filename
  is find's first hit).
- **R2 (contract/determinism) — APPROVED.** Tag unmoved at `a648f81`, frozen contracts
  intact, no forbidden strings/deps/network, gate hashes/size match baseline.
- **Q1 (verbatim scope) — round 1 CHANGES_REQUESTED → fixed.** Gaps were close-out items:
  EOL docs still described the check as parked (regenerated in this commit) and no commit
  yet (this commit). Scope itself verified: exactly the picked item, no creep.
- **Q2 (acceptance/evidence) — round 1 CHANGES_REQUESTED → fixed.** Gaps were durability:
  fixer scenario runs were prose-only and the gate's `s9-clean-*.png` vs this session's
  `stale-check-*.png` vision records were unmapped. Closed by orchestrator-logged re-runs
  (`/var/tmp/opencode/stale-*.log`, verification table below) mapping both screenshot sets.
- **Re-review round: Q1 APPROVED, Q2 APPROVED, fresh confirmation lane APPROVED** — zero
  unresolved blocking findings; ≥1 APPROVE per family (reviewer: R1/R2/fresh;
  requirements: Q1/Q2). The commit follows immediately per the approved close order.

## Open risks / known debt

- **Remaining founder pick-one items (unchanged):** console scroll cost, register
  allocator, word-wise `__memcpy`, `wait` pid generation, FS hardening, non-blocking key
  poll (needs ADR); parked S8: native↔wasm parity golden/shared runner loop, synthetic
  `vshow` status-path tests (2/3/4/5). The stale-OS item is **done** — removed from the
  parked list in state/activeContext.
- **Stale-check residual (accepted):** timestamp-based detection — symlinked source files
  are missed by `find -type f`; a backdated `touch` can false-negative. Running
  `bash OS/build.sh` first remains valid at any time. Never commit `Showcase/dist/`.

## Blockers

- None. Founder-owned nit only: `docs/NORTH-STAR.md` "Current stage" still says S1
  (agents must not edit it).

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; if code work is wanted, founder picks ONE item from the
   remaining lists above (non-blocking key poll needs an ADR first).
2. Demo use: `docs/DEMO.md`; build with `bash OS/build.sh && bash Showcase/build.sh`
   (the second command now also heals a stale OS by itself).

## Uncommitted files

None at close — this commit contains the whole change; verified with
`git status --porcelain` after committing.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Syntax valid | `bash -n Showcase/build.sh` | exit 0 (`/var/tmp/opencode/stale-bashn.log`) |
| Stale app input triggers OS rebuild | `touch OS/apps/shell.vl; bash Showcase/build.sh` | `stale OS input OS/apps/shell.vl; running bash OS/build.sh`, smoke PASS (`/var/tmp/opencode/stale-app.log`) |
| Fresh artifacts skip rebuild | immediate re-run of `bash Showcase/build.sh` | 0 stale lines / 0 missing lines / 0 OS-rebuild sections, smoke PASS (`/var/tmp/opencode/stale-fresh.log`) |
| Stale runtime input triggers rebuild | `touch Language/runtime/mem.s; bash Showcase/build.sh` | `stale OS input Language/runtime/mem.s; running bash OS/build.sh`, smoke PASS (`/var/tmp/opencode/stale-runtime.log`) |
| Missing artifact regression | `mv build/disk.img aside; bash Showcase/build.sh` | `build/ artifacts missing; running bash OS/build.sh`, smoke PASS (`/var/tmp/opencode/stale-missing.log`) |
| Full S9 DoD gate green | `scripts/gates/task-gate.sh` with the exact 7 commands from `docs/sessions/S9-buffer.md` | `GATE PASSED (7 command(s))`, exit 0 (`/var/tmp/opencode/stale-gate.log`) |
| Workspace totals unchanged | summed `test result:` lines in gate log | 531 passed / 0 failed / 1 ignored (30 lines) |
| Determinism + wasm unchanged | gate smoke (×2) + `sha256sum Showcase/dist/vshow.wasm` | transcript `6217341e…daaf`, framebuffer `03b7ea3b…76fdd6b96b`, fetched 220,884,459, 2/2 byte-identical; wasm 294,080 B sha256 `d1c1d4312dde869159a9e3aa859be33982a18d6072b570408c7c671b3081cbfb` (`/var/tmp/opencode/stale-hashes.log`) |
| Gate screenshots exist (s9-clean set) | gate commands 5–6 `test -s /var/tmp/opencode/shots/s9-clean-{boot,web}.png` | PASS in gate log; those exact PNGs were @vision PASS in the post-tag session (shas `34ee6e3a…` / `40f2bdede…`, post-tag handoff) |
| Boot screenshot (visual, this session) | `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/stale-check-boot.png` + @vision | **PASS** — "Canvas shows V-OS boot text including `spawn: shell pid 1 from /shell` … prompt and help listing … ending at `v-os> _`; no overlap or error text"; sha256 `a645fd0cf54da68ff6b2ef8d0d4ea19f795817d612a72b8518bb347d8f888f32` (`/var/tmp/opencode/stale-screenshot.log`) |
| Plasma screenshot (visual, this session) | `screenshot.py --plasma-out /var/tmp/opencode/shots/stale-check-web.png` + @vision | **PASS** — "filled edge-to-edge with a colorful plasma/swirl pattern … `plasma: frame 3 shaded`"; sha256 `cab42c48f5d52db306999cf16c969bf064a240226b6f9af807fd3f8f942defa1` |
| Scope/tag/contract integrity | `git status --porcelain`; `git diff --stat`; `git rev-parse refs/tags/v0.1.0` | only `Showcase/build.sh`, `Showcase/README.md` + EOL docs; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; specs/NORTH-STAR diff empty |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts, edit
  `docs/NORTH-STAR.md`, or pull the remaining deferred/parked lists forward without a
  founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh` (Showcase now heals a
  stale OS itself); `Showcase/dist/` is a build artifact, never commit it. Demo:
  `docs/DEMO.md`.
