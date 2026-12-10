# Handoff — Post-v0.1.0 — P4 residuals #6+#8 cap export

> Regenerated at the END of the P4 #6+#8 session from `state/handoff/TEMPLATE.md`. It
> supersedes the P4-residuals switch-away handoff as the current entry point; earlier records
> are preserved in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `ea0a6d7` = P1, `f7f2db7` = audit+P2, `4911c69` = P3, `12568d2` = P4, `7e50af1` = P5,
> `f2b1c94` = capture gate, `9b6c015` = P4-residuals switch-away, then this session's
> #6+#8 commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Session start presented the remaining founder-pick territory after founder-delegated
P4-residuals switch-away landed: (A) P3 alloc-export hardening (founder-gated: JS scratch/
sbrk, `copy_in` ptr/len, `panic=abort`); (B) P4 residuals #4/#6/#7/#8; (C) bare-pid wait ADR;
(D) kernel gutter. The founder delegated — "Choose whatever you think is best" — and the
orchestrator scoped all four from the recorded explorer findings, presented a plan, and
the founder GO'd it: pick **B items #6+#8** (cap-literal single-sourcing + `lib.rs:32`
wording, same rebuild). Explicit exclusions: #4 by-design modified-edit discard and #7
meter-99% are accepted-as-documented and untouched; A/C/D not pulled forward. Contracts:
**none touched**; `docs/NORTH-STAR.md` untouched; tag unmoved; `Showcase/dist/` not
committed; `MAX_STEPS` value unchanged (400M).

## Phase / status

- Phase: P4 residuals #6+#8 — **GREEN** (gate 9/9 on the pre-closure tree + closure
  re-verification; vision PASS; panel round 1 + closure re-review + fresh confirmation
  all APPROVED, zero blocking — see Panel outcomes).
- Commit: this #6+#8 commit (Showcase export/page/test/docs + EOL files).
- Machine now: guest **unchanged** — fetched **40,937,767** (steps 40,937,800),
  transcript sha256 `7c9f140c…` / FNV `0xa4906126db4382c4`, framebuffer FNV
  `0x7c3286993036d665`, disk **265 sectors / 8 files**; workspace **570/0/2**;
  `capture.golden` sha256 `af946210…` unchanged and PASS.
- Wasm **changed by design** (the GO'd re-pin): **944,402 B** sha256 `c8918f1c…`
  (+46 B vs 944,356 B `ae417b1b…` — one new export function).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Pick rationale:** A rejected for this slice — alloc/free ABI surface plus
  `panic=abort` shared-instance isolation is a separable design question (second
  instance vs unwind), larger than one closable item. C rejected — ADR +
  generation-crossing ABI for a harm no shipped app can hit. D rejected — largest
  blast radius (ADR/`COLS` decision + framebuffer/capture/brag-asset re-pin).
  #4 accepted (by-design, RAM-only labelled everywhere). #7 accepted —
  `floor(fetched/cap)` is mathematically honest and exhaustion is already signalled
  by the status label; forcing 100% would contradict the displayed numerator.
  #6+#8 chosen: #6 closes the last shipped duplication of `MAX_STEPS` across the
  wasm boundary; #8 piggybacks the same rebuild at zero marginal cost.
- **Implementation:** `Showcase/vshow/src/lib.rs` — `vshow_max_steps() -> u64`
  returning `MAX_STEPS`, session-independent (beside `vshow_instr_count`, same
  u64/BigInt ABI, no imports added); status-5 module-doc wording "instruction
  budget" → "machine-step budget" (cap enforced on steps in `run_slice`, fetched
  counted; README status row already said machine-step). `Showcase/web/app.js` —
  after instantiate, `SESSION_CAP`/`SESSION_CAP_BIGINT` are read from the export
  (`typeof` guard + `cap > 0n`, `lastInstr` reset forces meter repaint); percent =
  BigInt `floor(count*100/cap)` capped 100, value-identical to the old
  `floor(count/4_000_000)`. Pre-boot literals (app.js fallback, `index.html:51`)
  remain as documented placeholders repainted at instantiate; smoke pins the
  export value and screenshot.py pins the displayed denominator, so drift fails
  loudly either way. `Showcase/test/smoke.mjs` — thirteen-export surface +
  `EXPECTED_MAX_STEPS = 400_000_000n` assertion. `Showcase/README.md` — export
  table row, thirteen count, meter-source prose, wasm re-pin.
  `Showcase/web/index.html` — twelve→thirteen. Closure (R1 notes): smoke missing-
  export path is a named FAIL not a TypeError; host test
  `step_without_a_session_is_an_error` pins `vshow_max_steps() == MAX_STEPS`
  pre-session — test/harness only, wasm sha reproduced identical after rebuild.
- **Mutation evidence (both directions):** export temporarily returned
  `MAX_STEPS-1` → build-time smoke FAIL (2 assertions, `BUILD_EXIT:1`), node smoke
  FAIL both runs (`399999999 steps`), and a Playwright probe on the live page read
  `0 / 399,999,999 · 0% used` — the page provably consumes the export at runtime.
  Restored; rebuild reproduced `c8918f1c…` exactly (twice: post-restore and
  post-closure).
- **Panel round 1:** R1/R2/Q1/Q2 **APPROVED**, zero blocking. Non-blocking notes:
  R1 (smoke unconditional call + host pin suggestion — both fixed in closure;
  placeholder literal and count-0 probe accepted as recorded), R2 (historical
  "twelve" records correctly untouched; sha verified against logs, no shell in
  lane), Q2 (EOL CHANGELOG must supersede the old #6/#8 exclusion + old wasm pin —
  done in this close-out).
- **Alignment:** counter 6 → 7 at this EOL (last audit 2026-12-10, next due ≥10).
  The change serves north-star metrics 1/4/5 (the exhibit's budget meter cannot
  silently desync from the machine cap) — no scope drift, no non-goal breach.
  `docs/NORTH-STAR.md` still says S1 (founder-owned lag, flagged, untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 APPROVED, R2 APPROVED, Q1 APPROVED, Q2 APPROVED — zero blocking.
- **Closure round:** smoke named-FAIL guard + host pre-session pin (test/harness
  only); re-verified by `cargo test -p vshow` (16/0/1), `bash Showcase/build.sh`
  (wasm sha unchanged `c8918f1c…`), `node Showcase/test/smoke.mjs` PASS.
  Re-reviews: **R1 APPROVED** (both deltas verified present/correct, zero blocking),
  **fresh whole-tree confirmation APPROVED** (docs coherence verified; 2 non-blocking
  notes — old wasm pin in pre-EOL activeContext/handoff bullets, screenshot.py
  literal denominator as intentional display pin — the first closed by this EOL).
  At least one APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **Next territory (founder pick only):** P3 alloc-export hardening (founder-gated:
  JS scratch/sbrk assumption; `copy_in` trusts JS ptr/len; `panic=abort` traps the
  shared instance — isolation design choice still open: second instance vs unwind);
  bare-pid wait ADR (same-incarnation waits remain API-inherent after wait-gen; no
  shipped app can hit it); kernel gutter (~1px x=0 clip — fix needs ADR/`COLS`
  decision + drift gate + re-pin). Regalloc starvation tuning + orphan-zombie
  reparenting retired at the 2026-12-10 audit (recorded risks only, revisit on
  observed failure).
- **Accepted P4 residuals (recorded, deliberate):** #4 by-design modified-edit
  discard via pre-sent `y` (RAM-only, labelled everywhere); #7 meter reads 99% at
  step-budget exhaustion because the numerator is fetched words while the cap is
  enforced on steps (canonical delta 33) — the status label carries exhaustion.
- **Placeholder literals (new residual, transient):** `index.html:51` and the
  app.js fallback still write `400,000,000` before the module loads; if
  `MAX_STEPS` ever changed they would show stale text only until instantiate
  repaints from the export. screenshot.py:480,488 keeps the literal denominator
  as the intentional independent drift detector — update all three together with
  any future cap change.
- **Capture-gate residuals (unchanged, panel-noted earlier):** diff labels are
  data-line ordinals; golden modes still mkdir `titleDir` and wipe the shared
  `p5-frames` dir; trailing-whitespace-only strip; duplicate dump names would
  collapse (none exist).
- **Historical count records (unchanged, correct):** S8 brief, CHANGELOG past
  entries, session-state S8/P3 decisions, and activeContext S8 narratives still
  say twelve / old wasm pins — append-only history, superseded by this session's
  entries, not rewritten.
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates
  the v0.1.0 seven-file image without `/edit`; NORTH-STAR still says S1. Neither
  touched (frozen / founder-owned). No `LICENSE` exists in-tree (founder-owned
  choice).

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **founder pick only** — remaining territory: P3
   alloc-export hardening (founder-gated), bare-pid wait ADR, kernel gutter
   (alignment counter now 7, next audit at ≥10).
2. Demo: `docs/DEMO.md` (leads with the GIF/MP4 fallbacks); build
   `bash OS/build.sh && bash Showcase/build.sh`; gate includes
   `node Showcase/test/capture.mjs --check` (Node + dist only; no ffmpeg);
   regenerate brag assets any time with `node Showcase/test/capture.mjs`
   (dist + ffmpeg + DejaVu font).

## Uncommitted files

None at close — this session's commit contains the #6+#8 export/page/test/docs
change + EOL set; verified with `git status --porcelain` after committing.
`Showcase/dist/` remains gitignored/untracked (0 tracked files).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full gate on pre-closure tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check" "git diff --exit-code --quiet -- docs/specs docs/NORTH-STAR.md"` | GATE PASSED 9/9 exit 0 (`p6-gate1.log`); workspace 570/0/2 (32 test-result lines, Q2-summed); capture gate `[golden] PASS — 26 dumped frame hashes match`; smoke `PASS session cap export — 400000000 steps` x2 runs |
| Export is live on both sides | temporary `MAX_STEPS-1` return → `bash Showcase/build.sh`; `node Showcase/test/smoke.mjs`; Playwright meter probe | BUILD_EXIT:1, smoke FAIL both runs `399999999 steps` (`p6-mutant-smoke.log`); live page meter `0 / 399,999,999 · 0% used` (`p6-mutant-probe.log`); restored rebuild reproduced wasm sha `c8918f1c…` exactly |
| Closure delta re-verified | `cargo test -p vshow`; `bash Showcase/build.sh`; `node Showcase/test/smoke.mjs` | 16 passed/0 failed/1 ignored (`p6-closure-test.log`); build PASS, wasm sha unchanged `c8918f1c…` (`p6build3.log`); smoke PASS (`p6-closure-smoke.log`) |
| Guest pins unchanged, wasm re-pin accurate | smoke parity lines in gate log; `sha256sum Showcase/dist/vshow.wasm` | fetched 40,937,767 / transcript `7c9f140c…` / FB FNV `0x7c3286993036d665` identical both runners; wasm 944,402 B `c8918f1c780f239874647ab3cdcadffd38decd7aa682a11c0268a34bf392fe05` = README pin |
| Scope/tag/contract integrity | gate 8+9, `git rev-parse v0.1.0`, `git ls-files Showcase/dist` | specs/NORTH-STAR diff empty; tag `a648f817…` unmoved; dist tracked 0; diff exactly 5 Showcase files (+EOL); #4 couplet and #7 semantics verified untouched by Q1 |
| Screenshot gate | `python3 Showcase/test/screenshot.py` capture `/var/tmp/opencode/shots/p4-residual-paint.png` | **@vision PASS** — "clean paint scene rendered and meter shows 400,000,000 cap" (meter `82,973,448 / 400,000,000 · 20% used`; no overlap/tearing/corruption); png sha256 `7d39be56…`; verdict persisted in `/var/tmp/opencode/shots/p6-vision.txt` |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (alignment counter now 7, next audit at ≥10):
  remaining territory is the founder-gated list in Open risks.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls
  0–20), edit `docs/NORTH-STAR.md` (founder-owned), commit `Showcase/dist/`, raise
  `MAX_STEPS`, or claim editor persistence / in-V-OS compiling. The compile panel
  remains host-side Rust→wasm in a **halt-mode** session. The machine export surface
  is now **thirteen** (`vshow_max_steps` added); keep current-facing counts in sync.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve
  `python3 -m http.server -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
  Capture gate: `node Showcase/test/capture.mjs --check` (no ffmpeg);
  brag-assets regen: `node Showcase/test/capture.mjs` (dist + ffmpeg + DejaVu);
  intentional golden re-pin: `node Showcase/test/capture.mjs --update-golden`
  (review the golden diff like a re-pin).
- Canonical values: fetched **40,937,767** (steps 40,937,800); transcript
  `7c9f140c…` / FNV `0xa4906126db4382c4`; framebuffer FNV `0x7c3286993036d665`;
  disk 265 sectors / 8 files; wasm **944,402 B** (`c8918f1c…`); workspace **570/0/2**;
  `capture.golden` sha256 `af946210…`.
- Evidence this session: `/var/tmp/opencode/p6-gate1.log`, `/var/tmp/opencode/p6-evidence.log`,
  `/var/tmp/opencode/p6-mutant-{build,smoke,probe}.log`, `/var/tmp/opencode/p6build{1,2,3}.log`,
  `/var/tmp/opencode/p6-closure-{test,smoke}.log`, `/var/tmp/opencode/shots/p6-vision.txt`,
  `/var/tmp/opencode/shots/p4-residual-paint.png` (sha `7d39be56…`).
