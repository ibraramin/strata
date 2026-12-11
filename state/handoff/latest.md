# Handoff — Post-v0.1.0 — Showcase bug fixes landed (snake pacing, plasma loop, F2/F4 edit, GPU console_clear)

> Regenerated at the END of the showcase-bug-fix session from `state/handoff/TEMPLATE.md`.
> It supersedes the P3-nitpicks handoff as the current entry point; earlier records
> are preserved in `state/session-state.json` decisions and git history (`a648f81` =
> `v0.1.0`, ADR-0004 `c1b8809`, audit `a11e2fe`, P3 residuals `520a10e`, P3 nitpicks
> `e7f1a0b`, then this session's commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder-reported browser bugs after using the showcase: (1) paint canvas with no way
to draw, (2) snake tick rate crashes into the wall next frame, (3) plasma is a single
frame, (4) gputest likewise, (5) edit can't write/delete/new-scratch, (6) repeated
"step budget reached". Founder GO'd the presented plan: diagnose → measure → research →
fix page pacing + edit chords + plasma loop, drift-gated re-pin only with founder OK.

## Phase / status

- Phase: Post-v0.1.0 — showcase bug fixes — **GREEN** (final gate 9/9; browser probe PASS; panel below).
- Commit: this session's commit (see Uncommitted).
- Contracts touched: **none** (ABI/OS v1.2, MEMORY-MAP v1, NORTH-STAR untouched,
  tag `a648f81` unmoved, `MAX_STEPS` unchanged). Kernel change is inside frozen
  OS §7 behaviour (console_clear output identical, faster path only).
- Canonical pins **re-pinned at founder Option A** (measured sole-cause below):
  fetched **41,159,421** / steps **41,159,454**; transcript sha256 `92d2be68…`
  FNV `0x423f3b226c18f379`; FB FNV `0xba873e6cb925b2e5`; disk 270/8; capture
  golden PASS (5 lines re-pinned). Workspace **573/0/2**. Wasm **953,083 B**
  sha256 `dc04526f672cbaac879715ddaa3731b328f6da1561541592ea45c15cf29090c3`.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Diagnosis**: paint = 4-scene gallery by design (keys 1–4/q; no pointer device
  exists); gputest = one-shot by design. Snake: turn = `sys_sleep(2)` + poll,
  ticks are instruction-derived, WFI fast-forward warps them; measured turn
  15–20k steps ≈ 285 turns/s at page speed. Plasma: exactly 3 frames warped into
  one paint (frame ≈280k steps + ~75ms spark). Edit: Ctrl+N/S are browser-reserved
  (Chrome/FF facts in research record below). Budget: warp-paced apps never trip
  the idle throttle; button polling refreshed activity unconditionally.
- **Research record** (researcher lane, before implementation): snake ~7 cells/s
  (classic-snake tables 7.4→13.3); plasma loop 15–20fps target, pause-on-hidden
  (rAF-natural); **reject Alt chords** (accesskey/menu inconsistency), adopt
  F2=new/F4=dump + clickable buttons fallback; hint = one verb-first line under
  the screen, ≤8 tokens, jargon in a separate caption; budget honesty = label
  pacing exhibit behaviour, never enlarge budget silently.
- **Snake governor** (page-side): 120,000 steps/s credit (burst 40k) while
  `foregroundApp=snake`, **gated on this launch's first `score: 0`** (baseline
  occurrence count). First implementation gated on the banner and deadlocked:
  spawn copy + board-record building make no visible progress >1s at governor
  rate → idle throttle froze init (probe FAIL, instr frozen 24,245,141). Score
  gate fixed it (probe: wall-death 2.9s, ~134k steps/s incl. burst).
- **Plasma loop + console_clear fast path**: loop-until-q with `sys_poll_key`
  break; writer's per-frame `sys_console_clear()` measured ~9M steps/frame
  (CPU `fb_fill` 307,200px) → kernel `console_clear` gained `fb_fill_gpu`
  (one FILL+PRESENT via pre-allocated scroll records, `gpu_ready`-gated, CPU
  fallback pre-`gpu_init` — boot clears pre-init so canonical fetches unchanged,
  proven by parity PASS). Probe after: 85 frames/6s (~14fps), ~4M steps/s.
- **Edit/page**: F2→14/F4→19 in `keyBytes` (Ctrl+S/N mappings removed), clickable
  New/Dump buttons via the key wake path, canvas click-to-focus, `APP_HINTS` line
  switched by `setForegroundApp` (keys verified vs `OS/apps/*.vl`; snake WASD+q
  only — no arrows), static pacing caption, progress-based idle activity
  (polls no longer refresh `lastActivity`; `readTranscript` only on growth).
- **Drift (founder Option A)**: plasma 11,890→11,825 B, edit 23,186→23,178 B →
  fetched −6,126, transcript/FB FNVs moved, wasm `c3bb85ca…` then `dc04526f…`
  after the kernel fast path. Sole-cause: substituting the two size strings in
  the new transcript reproduces old FNV/sha **exactly**
  (`p3fix-dump.mjs`); disk 270/8 unchanged. Capture golden re-pinned twice by
  measured regeneration (ls digits; plasma phase from loop restructure, then
  GPU-clear tick delta ~184 ticks; prompt-after-plasma exit-line timing).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (2 non-blocking suggestions recorded in Open
  risks: reset snake credit at score-gate flip for determinism; theoretical
  slow-host pre-score idle freeze — both accepted as-is, burst cap verified),
  R2 **APPROVED** (GPU path output-equivalent + gated; boot/canonical
  unreachable by it; holds verified), Q1 **APPROVED** (all 6 symptoms mapped;
  kernel fast path accepted in-scope as enabling change for the approved
  plasma loop), Q2 **CHANGES_REQUESTED** (evidence-only: persist probe
  outputs/scripts; panel-outcome append). Vision PASS x3 recorded above.
- **Closure:** probe scripts committed as diagnostics
  (`Showcase/test/pacing-probe.py`, `measure-turns.mjs`, `transcript-dump.mjs`)
  with outputs persisted (`p3fix-probe.log`, `p3fix-dump.log` — numbers
  reproduce: snake 15–20k/turn, plasma ~290k steps/frame, substitution exact).
- **Closure re-runs:** Q2 **APPROVED** (gaps 1/2/5 closed; one figure nit
  fixed: 279,998 → persisted 289,998), fresh whole-tree **APPROVED** (notes:
  accepted snake-credit burst item + pin-specific dump script by design).
  ≥1 APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- Governor keys off tracked `foregroundApp` (button + manual `run`); an untracked
  snake launch path would warp again (none known). Pre-heading snake idle-pauses
  by design (keydown wakes).
- Plasma loop: UART transcript grows ~21 B/frame while viewing; wasm transcript
  buffer grows with session (long-view revisit only if observed).
- F2/F4 verified in headless Chromium + code path; Fn-row/browser variance is
  why clickable buttons ship as the guaranteed fallback.
- Brag assets (`docs/assets`) not regenerated: hero/poster plasma phases are
  from the previous build (still valid visuals). Optional manual regen.
- Doc lag unchanged: NORTH-STAR says S1 (founder-owned); `OS.md` seven-file
  enumeration without `/edit`; no `LICENSE`. Capture-gate residuals unchanged.

## Blockers

- None. Founder action only if desired: edit NORTH-STAR "Current stage".

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; founder pick only. Recorded territory: capture-gate
   residuals, K page-side probe (only if approved; guest measured unclipped),
   deferred hardening (SLOT_COUNT/MAX_PROCS, Disk write8/16, __memcpy over-read;
   regalloc-starvation + orphan-reparenting retired), optional brag-asset regen.
   Alignment counter now 4 (next audit due ≥10, last 2026-12-11).
2. Demo: `docs/DEMO.md`; build `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close except this session's commit contents; verified with
`git status --porcelain` after committing. `Showcase/dist/` gitignored (0 tracked).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full DoD gate 9/9 final tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash OS/build.sh" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check"` | PASS 9/9 GATE_EXIT:0 (`/var/tmp/opencode/p3fix-gate-final.log`); workspace 573/0/2 |
| Snake playable-paced in real Chromium | `python3 /var/tmp/opencode/p3fix-browser-probe.py` | PASS: heading→wall death in 2.9s, instr rate 133,839/s (≈120k governor + burst), died=True (probe3 log). Pre-fix probe2 FAIL showed banner-gate freeze (12,626/s, no death in 30s) — the bug the score-gate fixed |
| Plasma animates + loops | Same probe, plasma section | PASS: 85 transcript frames in 6s (~14fps), 19 distinct sampled frames, instr ~4M/s; exit via q to prompt |
| Edit F2/F4 + buttons work in Chromium | Same probe, edit section | PASS: F4 dump present; F2-new + typed `Z` + Dump-button dump shows `Z` + `END DUMP: 1 lines`; hint reads `F2 new · F4 dump · Esc quit` |
| Turn/frame costs measured | `node Showcase/test/measure-turns.mjs` (output `p3fix-probe.log`) | snake moves 14,999–19,998 steps (~3ms wall full-speed); plasma frames 2–3: 289,998 steps / ~75ms wall each (pre-loop code measured 279,998) |
| Drift sole-cause (transcript) | `node /var/tmp/opencode/p3fix-dump.mjs` | New transcript FNV `0x423f3b226c18f379` sha `92d2be68…`; substituting `11825→11890`, `23178→23186` reproduces old FNV `0x3c1e22b53ea71c98` + sha `6a3463d8…` **exactly** |
| Canonical parity after kernel fast path | Gate-final smokes (native + wasm pins) | PASS both runners at new pins (fetched 41,159,421) — boot/canonical unchanged by `fb_fill_gpu` (pre-init fallback) |
| Capture golden final | `node Showcase/test/capture.mjs --check` | PASS 26/26 (`p3fix-capture-check3.log` after measured `--update-golden` x2; instr_count identical across regenerations within each pin set) |
| Visual proof (browser captures) | `python3 Showcase/test/screenshot.py` (gate 8) → shots | @vision PASS x3: plasma `e040993d…` "vivid pink/green/blue/yellow swirling pattern, not blank" (minor: frame label slightly clipped at left edge, known x=0 artifact); snake `25a2bfd9…` board/snake/food/score legible; edit-dump `7ab03312…` EDIT DUMP readable (top typed lines `HELL/DONE…` overlap noted = segment's own typed-then-dumped content) |
| Wasm pin = README | `sha256sum Showcase/dist/vshow.wasm` | `dc04526f…` / 953083, persisted `p3fix-wasm-sha.log`, matches `Showcase/README.md` parity table |
| Holds honored | `git diff --name-only -- docs/specs …` empty; tag; dist count | specs/other-tree diff empty; tag `a648f81`; dist tracked 0; `MAX_STEPS` value unchanged |
| JSON valid + counter | `python3 -c json.load(...)` after `p3fix-update.py` | valid; counter 4; decisions 292 / open_risks 157 / next_actions 61 / artifacts 428 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (counter 4): bug-fix burst closed; territory in
  Next actions. Live showcase: `bash Showcase/build.sh && python3 -m http.server -d Showcase/dist 8000`.
- Do not: move tag `v0.1.0`, change frozen contracts (ABI/OS **v1.2**; next change
  = ADR + bump), edit NORTH-STAR, commit `Showcase/dist/`, raise `MAX_STEPS`,
  claim in-V-OS persistence/compiling, present exhibit pacing as guest timing,
  or reintroduce Ctrl+N/S chords (browser-reserved) / banner-gated snake pacing
  (score-gate required — spawn+draw must run unpaced).
- Canonical values: fetched **41,159,421** (steps 41,159,454); transcript
  `92d2be68…` / FNV `0x423f3b226c18f379`; FB FNV `0xba873e6cb925b2e5`; disk 270/8;
  wasm **953,083 B** (`dc04526f…`); workspace **573/0/2**; golden PASS.
- Evidence: `/var/tmp/opencode/p3fix-gate-final.log`, `p3fix-browser-probe.py`
  (+ probe2 FAIL / probe3 PASS logs), `p3fix-probe.mjs`, `p3fix-dump.mjs`,
  `p3fix-capture-*.log`, `p3fix-wasm-sha.log`, shots in `/var/tmp/opencode/shots/`,
  `/var/tmp/opencode/p3fix-update.py`.
