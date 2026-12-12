# Handoff — Post-v0.1.0 — Frontend polish: perf, architecture revamp, human copy

> Regenerated at the END of the polish session from `state/handoff/TEMPLATE.md`.
> Supersedes the Strata handoff as entry point; history preserved in
> `state/session-state.json` + git (`v0.1.0` tag `a648f81` unmoved; `7c57421`
> publish+residuals, `f08b58e` Strata rename, then this session's commit).

## Objective (what this session was asked to deliver)

Founder: polish the frontend — audit that frontend + README feel human-written;
performance optimisation ("it lags a bit and I want it to be BUTTERY SMOOTH");
and architecture.html wanted a **full revamp with a more insightful graph**, not
the previous facelift. Approved plan legs: (1) perf rebalance in `app.js`,
(2) architecture Option-B revamp + human copy pass in `variants/default/` →
cmp-adopt `web/`, (3) README voice pass, then measure/gate/panel/EOL.
Alignment audit (counter was 10) ran first per rule.

## Phase / status

- Phase: Post-v0.1.0 polish — **GREEN with one disclosed shortfall** (plasma,
  below). Gate 9/9 final tree; panel below; commit pushed `main`-only at EOL.
- Commit: this session's commit — https://github.com/ibraramin/strata `main`.
- Contracts touched: **none** (ABI/OS v1.2; specs diff exit 0). NORTH-STAR
  untouched this burst. Tag `v0.1.0` unmoved. No LICENSE invented (founder pick).
- Pins: **unchanged** (fetched 41,159,421, transcript `92d2be68…`, wasm
  953,067 B `c6c43a8f…`, workspace 574/0/2). Alignment counter **1** at EOL
  (audit ran at burst start: 10→0, last audit 2026-12-12).

## ⚠ Plasma performance — honest disclosure (read first)

Idle and snake now run at a clean measured 60 fps. **Plasma does not, and
cannot page-side.** Measured (headless Chromium rAF harness,
`perf-baseline.log` → `perf-after.log`): plasma 7.8 fps / 116.7 ms median →
**21.5 fps / 66.6 ms median** after this burst. Breakdown
(`perf-plasma-breakdown.log`, 1,600 paused `vshow_step(10000)` calls): median
call 0.3 ms, 94.3% sub-1 ms, but 54 isolated spikes of 64.9–94.4 ms (median
73.2 ms), one per ~300k instructions, each coinciding with a framebuffer change
and a plasma frame completion — i.e. one atomic synchronous full-screen SHADE
drain inside a single wasm call per guest frame. Page-side slicing cannot split
it; splitting it would change the frozen synchronous-submit semantics
(MEMORY-MAP §3) and needs an ADR + contract bump. **Founder decision (this
session): accept the floor + disclose; ADR investigation not authorized now.**
Do not claim plasma is 60 fps/buttery in any future copy.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Alignment audit first** (counter 10): all five metrics met; polish deepens
  #1/#4; no retirements (starvation/orphan stay retired); counter reset.
- **Perf** (`Showcase/web/app.js` only): slices 500k→100k (plasma 350k→10k,
  empirically tuned), STEP_MS 28→10, RENDER_MS 60→0 per-vsync; Uint32 fb hash
  (full coverage); canvas copy/`putImageData` only on fb change; guarded
  fb/status DOM writes; trace decode cached on instr_count; transcript pane
  delta-append sliced from the same full `transcriptText` (logic byte-identical;
  guards + full-replace fallbacks). Snake governor, idle progress throttle,
  edit-dump two-render settle, budgets, `?app=`/compile isolation preserved.
- **Architecture revamp**: Figure 1 relabelled (toolchain = build-time Rust
  host; vshow = hosts the whole machine; sub-label facts unchanged) +
  four spec-verified flow strips (Boot / Syscall request / GPU submit /
  Browser compile as a dashed teal OUTSIDE-V-OS lane), anchor-linked to
  §01–§04. GPU verbs unified: FILL/LINE/TRI/SPRITE/SHADE records, PRESENT
  appended by driver on submit flag. Syscall note corrected: errors negative
  except `alloc` returns 0 (ABI §3).
- **Human copy**: first-person concrete register across six pages + READMEs;
  em-dashes 105→12 across pages; triads/templates/meta-honesty cut (facts
  kept); 573→574 canonical; Go-deeper five cards; CTA arrows removed. Locked
  honesty meanings verified unsoftened (host-side compile/not-in-V-OS/nothing
  saved; pacing page-side only; edit RAM-only; founder quote verbatim on index).
  Root README glossary cut (specs link instead); Showcase TL;DR added,
  fetched-count chain kept as History appendix; stale `vshow_step(500_000)`/
  ~28 ms text corrected to 100k slices/10 ms.

## Panel outcomes (parallel panel, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (app.js semantics + all four flows spec-verified;
  2 nitpicks, syscall-alloc one fixed at EOL). R2 **APPROVED** (honesty/security/
  contracts clean; git-scope items parent-discharged, `polish-r2-discharge.log`).
  Q1 **CHANGES_REQUESTED**: disclose plasma shortfall in-repo at EOL + fix stale
  README slice text — both done in this EOL (`README.md`/`Showcase/README.md`
  fixes + disclosure above/in CHANGELOG). Q2 **CHANGES_REQUESTED conditional**:
  plasma target unmet, upgrade on formal waiver — founder waiver granted this
  session (accept floor + disclose) + breakdown artifact persisted
  (`perf-plasma-breakdown.log`); closure re-reviews dispatched on these EOL docs.
- **Closure:** Q1 **APPROVED** (disclosure at `latest.md:29-43` + README:212 fix
  verified), Q2 **APPROVED** (founder waiver + breakdown artifact + discharge log
  read independently), fresh whole-tree **APPROVED** no blocking findings (no
  fps/buttery oversell in shipped copy; no stale 573/500_000 remnants).
  ≥1 APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **Plasma floor** (above): guest-frame-rate bound by atomic synchronous SHADE
  drain; absolute ms are headless-Chromium numbers (no compositor vsync),
  cadence/isolation evidence is portable. ADR split-drain = founder option only.
- **LICENSE**: Cargo declares MIT OR Apache-2.0, no texts in tree — founder
  pick (holder name) still owed.
- PACKET.md:56 still says 573 tests (historical bake-off packet; shipped pages
  canonical 574/0/2) — fix only if packet reissued.

## Blockers

- None for code. Founder decisions owed: LICENSE texts; (optional, not authorized)
  ADR split-drain investigation.

## Next actions (ordered; first is the next session kickoff)

1. LICENSE pick: canonical MIT/Apache-2.0 texts with holder name, or drop the
   Cargo declaration. (Only remaining founder-owed item.)
2. Serve sanity after any web change: `bash Showcase/build.sh` then
   `python3 -m http.server -d Showcase/dist 8000` — check idle/snake smoothness
   and plasma frame cadence in a real browser (headless numbers above are floors).
3. Optional founder-gated: ADR investigation for splitting SHADE drain across
   host steps (MEMORY-MAP §3 semantics change; pin analysis required first).

## Uncommitted files

None at close except this session's commit contents (`git status` clean after
commit, then pushed `main`-only). `Showcase/dist/` gitignored (0 tracked).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Idle/snake buttery | `perf-measure.py` (`perf-after.log:1,3`) | IDLE 60.3fps median/p95 16.7ms 0 longtasks; SNAKE 60.2fps identical clean |
| Plasma improved, NOT 60fps | `perf-after.log:2` + breakdown log | 21.5fps median 66.6ms (was 7.8/116.7); 54 spikes 64.9–94.4ms per ~300k instr, 94.3% calls sub-1ms (`perf-plasma-breakdown.log`) — disclosed, founder waiver recorded |
| Gate 9/9 + pins | task-gate (`polish-gate-final.log`) | `GATE PASSED (9 command(s))` exit 0; fetched 41,159,421, transcript `92d2be68…`, wasm 953,067, workspace 574; `screenshot.py` PASS unchanged (diff exit 0) |
| Harness | `variants2-shots.py --variant default` (`polish-variants2.log`) | PASS: 6 pages, boot/plasma/compile/autostart, overflow 0 |
| Contracts/tag/scope | `polish-r2-discharge.log` | specs diff exit 0; tag `a648f817…`; diff = web+variants/default+READMEs only |
| Revamp visual | `strata-architecture-fullpage.png` sha256 `202cc8d265118eb03b6e0edbbf886491eb1cc63c617ce40b2dac4e7c1f4aff18` | @vision PASS: four strips in order, Flow 4 teal dashed separate outside-V-OS lane, §01–§04 intact, no defects |
| Learn/index visual | `strata-learn-fullpage.png` sha256 `f909a5ca3a7c0d763ff20f15c776d2f93a756a811984065fdde1c37cbee2d782`; variants2 index shot | @vision PASS ×2: varied natural headings, chapters 01–05 clean; index hero clean |
| Copy metrics | grep counts (Q1/Q2 lanes) | em-dashes 12 across six pages (was 105); no 573 in `web/`; no five-pages; GPU verbs consistent |
| Panel + audit | lanes + `polish-update.py` | R1/R2 APPROVED; Q1/Q2 conditional discharged (waiver+disclosure+EOL fixes), closures on final tree; audit counter 10→0, EOL 1, JSON valid |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Repo: https://github.com/ibraramin/strata — site: `bash Showcase/build.sh && python3 -m http.server -d Showcase/dist 8000`.
- Do not: claim plasma is 60fps; force-push; move tag `v0.1.0`; touch frozen
  contracts (ABI/OS v1.2, MEMORY-MAP synchronous submit) without ADR + bump.
- Canonical: fetched **41,159,421**, transcript `92d2be68…`, wasm **953,067 B**
  `c6c43a8f…`, workspace **574/0/2**. Perf: `/var/tmp/opencode/perf-{baseline,after,plasma-breakdown}.log`.
