# Handoff — Post-v0.1.0 — Brag assets regenerated from current build

> Regenerated at the END of the brag-regen session from `state/handoff/TEMPLATE.md`.
> It supersedes the showcase-bug-fix handoff as the current entry point; earlier records
> are preserved in `state/session-state.json` decisions and git history (`a648f81` =
> `v0.1.0`, ADR-0004 `c1b8809`, audit `a11e2fe`, P3 residuals `520a10e`, P3 nitpicks
> `e7f1a0b`, showcase bug fixes `ddaca40`, then this session's commit). The `v0.1.0`
> tag is unchanged.

## Objective (what this session was asked to deliver)

Founder pick-only session: founder picked **brag-asset regen** — regenerate
`docs/assets` hero/poster/tour from the current build (plasma phase stale post
loop-restructure) via the deterministic `capture.mjs` route, vision check, pins
unchanged. Founder GO'd the presented plan (baseline → wasm-pin check → regen →
verify → gate → panel → EOL), including the stop-and-report clause if the driver
needed a fix, and the conditional README duration edit only if ffprobe disagreed.

## Phase / status

- Phase: Post-v0.1.0 — brag-asset regen — **GREEN** (gate 9/9; panel approved; below).
- Commit: this session's commit (see Uncommitted).
- Contracts touched: **none** (ABI/OS v1.2, MEMORY-MAP v1, NORTH-STAR untouched,
  tag `a648f81` unmoved, `MAX_STEPS` unchanged). No code or script change at all:
  `capture.mjs` and `capture.golden` untouched (golden PASS 26/26).
- Assets **regenerated from ddaca40**: hero.gif 85f/8.5s **479,693 B**
  sha256 `74b8b018…`; tour.mp4 750f/75.0s **684,094 B** sha256 `a691424e…`;
  hero-poster.png **326,334 B** sha256 `92c289c3…` (was 378,820 / 604,537 /
  328,289 B). Durations unchanged → README "75-second" verified, **no README edit**.
- Guest pins **unchanged**: fetched **41,159,421**, transcript sha256 `92d2be68…`,
  wasm **953,083 B** `dc04526f…` (reproduced exactly at build and at gate rebuild).
  Workspace **573/0/2**. Alignment counter **5** (last audit 2026-12-11, due ≥10).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Route held first-try**: weakest assumption (ffmpeg encode path untested since
  Dec 10 on looping plasma) did not bite — capture completed clean, plasma distinct
  3/3, driver already q-exits after frame 3 (`capture.mjs:426`), no driver fix, so
  the stop-and-report clause was correctly not triggered and the keep-old-assets
  alternative was not needed.
- **Determinism**: regen, `--check`, and gate drives are frame-identical (all 26
  dumped FNV hashes, stepped 50,770,000 / instr 50,659,030 in all three;
  `brag-r2verify.log`, `brag-closure.log` mtime chain baseline→build→capture→
  check→gate→postregen→vision). Encoded GIF/MP4 bytes remain ffmpeg-build-scoped
  (`capture.mjs:23-24`); guest frames are the deterministic part and the golden
  pins them.
- **Conditional README edit correctly not taken**: post-regen ffprobe tour
  duration 75.000000 (`brag-postregen.log`) matches README.md:10 "75-second" —
  editing it would have been churn. README absent from diff.
- **Vision chapter relocation**: round-1 snake probe at @68s hit the legible Exit
  title card (timestamp miss, not an asset defect); re-extraction @58s/@62s shows
  the snake board with `score: 0`, snake and food legible — PASS. @54s is still
  the plasma chapter tail (`plasma: frame 4 shaded`, exit 0, prompt) as expected
  pre-snake.

## Panel outcomes (parallel panel, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (determinism: 3 drives byte-identical frame hashes;
  non-blocking note: encoded-byte determinism is toolchain-scoped, guest frames
  are the pinned part). R2 **APPROVED** lane-scoped (holds: tag a648f817…, spec
  headers v1.2/v1, dist untracked, README claim; its no-shell git gap closed by
  orchestrator `brag-r2verify.log`: diff = 3 assets only, specs/NORTH-STAR/README/
  capture diff empty, tour 75.000000, `MAX_STEPS` 400,000,000). Q1 **APPROVED**
  (verbatim scope; conditional README edit correctly not taken; stop-clause
  correctly not triggered). Q2 **CHANGES_REQUESTED** evidence-only (4 persists:
  post-regen sha/ffprobe log, git-scope log, vision verdict file, ordering).
- **Closure:** `brag-postregen.log` (asset+wasm sha256, post ffprobe, git stat),
  `brag-closure.log` (shot sha256 actuals, mtime order chain, git scope),
  `brag-vision.txt` (per-shot verdicts + sha256s, machine cross-checked 7/7 match).
  Q2 closure re-review **APPROVED** (all 4 closed; exit-code numerals shell-observed
  only, explicitly non-blocking since terminal log lines entail success — build
  "ready", capture `[summary]`, check golden PASS line, gate `GATE PASSED`).
  Fresh whole-tree confirmation **APPROVED** (notes: x=0 poster fragment is the
  pre-existing guest artifact, frames match unchanged golden pins; EOL pending by
  design at that gate). ≥1 APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- Encoded asset bytes are ffmpeg/libx264-build-scoped (documented in
  `capture.mjs:23-24`): a future regen on a different toolchain may differ in
  bytes while frames stay golden-identical. Accepted; the golden, not the asset
  hashes, is the determinism pin.
- Poster top-left tiny white fragment = known x=0 guest artifact (pre-existing,
  frames unchanged per golden) — K territory unchanged, deprioritised.
- Doc lag unchanged: NORTH-STAR says S1 (founder-owned); `OS.md` seven-file
  enumeration without `/edit`; no `LICENSE`. Capture-gate residuals unchanged
  (golden ordinal labels, shared p5-frames wipe, duplicate-dump names).

## Blockers

- None. Founder action only if desired: edit NORTH-STAR "Current stage".

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; founder pick only. Recorded territory: capture-gate
   residuals, K page-side probe (only if approved; guest measured unclipped),
   deferred hardening (SLOT_COUNT/MAX_PROCS, Disk write8/16, __memcpy over-read;
   regalloc-starvation + orphan-reparenting retired). Alignment counter now 5
   (next audit due ≥10, last 2026-12-11).
2. Demo: `docs/DEMO.md`; build `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close except this session's commit contents; verified with
`git status --porcelain` after committing. `Showcase/dist/` gitignored (0 tracked).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Baseline before regen | `sha256sum docs/assets/*` + ffprobe → `brag-baseline.log` | old shas `3743e5b4…/1470a25c…/fa0fd828…`, sizes 378,820/328,289/604,537 B, gif 8.5s/mp4 75.0s |
| Wasm pin reproduced pre-capture | `bash Showcase/build.sh` (`brag-build.log`) + `sha256sum Showcase/dist/vshow.wasm` (`brag-postregen.log`) | PASS smoke; 953,083 B `dc04526f…` identical at build, gate rebuild, and post-regen |
| Regen complete, plasma 3/3 | `node Showcase/test/capture.mjs` (`brag-capture.log`) | exit-complete to `[summary]`; distinct hashes 3/3; gif 85f 479,693 B, mp4 750f 684,094 B, poster 326,334 B; stepped 50,770,000/instr 50,659,030 |
| Golden PASS + untouched | `node Showcase/test/capture.mjs --check` (`brag-check.log`) + git status (`brag-closure.log`) | PASS 26/26, identical counts; `capture.golden` absent from diff |
| Durations/sizes post-regen + README claim | ffprobe (`brag-postregen.log`, `brag-r2verify.log`) | gif 85f duration=8.500000; mp4 750f duration=75.000000 = README.md:10 "75-second" → no edit owed/taken |
| Visual proof (assets) | ffmpeg extracts → @vision (`brag-vision.txt`, shots in `/var/tmp/opencode/shots/brag-*.png`) | PASS x4: poster `92c289c3…` "vivid plasma … swirling purple/magenta, lime-green/yellow, teal and blue"; gif-plasma `9f338ad1…` same pattern; paint@30s `066ca4b8…` rainbow sunburst; snake@58s `d3c91a69…` + @62s `11d69fe4…` "score: 0_, 3-segment green snake, red food" legible (@68s `24fe2ac2…` = Exit title card, timestamp miss closed) |
| Full DoD gate 9/9 | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash OS/build.sh" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check"` | PASS 9/9 `GATE PASSED (9 command(s))` (`brag-gate.log`); workspace 573/0/2 summed from its test-result lines; fetched 41,159,421 / transcript `92d2be68…` unchanged |
| Holds honored | `git status/diff` (`brag-r2verify.log`) | only 3 assets modified; specs/NORTH-STAR/README/capture.mjs diff empty; tag `a648f817…`; HEAD `ddaca40…`; dist tracked 0; `MAX_STEPS=400_000_000` |
| JSON valid + counter | `python3 /var/tmp/opencode/brag-update.py` + json load | valid; counter 5; decisions 294 / open_risks 158 / next_actions 63 / artifacts 430 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (counter 5): brag regen closed; territory in Next
  actions. Live showcase: `bash Showcase/build.sh && python3 -m http.server -d Showcase/dist 8000`.
- Do not: move tag `v0.1.0`, change frozen contracts (ABI/OS **v1.2**; next change
  = ADR + bump), edit NORTH-STAR, commit `Showcase/dist/` or `p5-frames/`, raise
  `MAX_STEPS`, hand-edit `capture.golden` (regenerate via `--update-golden` only),
  or reintroduce Ctrl+N/S chords / banner-gated snake pacing.
- Canonical values: fetched **41,159,421** (steps 41,159,454); transcript
  `92d2be68…` / FNV `0x423f3b226c18f379`; FB FNV `0xba873e6cb925b2e5`; disk 270/8;
  wasm **953,083 B** (`dc04526f…`); workspace **573/0/2**; golden PASS.
  Assets: hero.gif **479,693 B** `74b8b018…` (8.5s), tour.mp4 **684,094 B**
  `a691424e…` (75.0s), hero-poster.png **326,334 B** `92c289c3…`.
- Evidence: `/var/tmp/opencode/brag-baseline.log`, `brag-build.log`,
  `brag-capture.log`, `brag-check.log`, `brag-gate.log`, `brag-postregen.log`,
  `brag-closure.log`, `brag-r2verify.log`, `brag-vision.txt`, shots
  `/var/tmp/opencode/shots/brag-*.png`, `/var/tmp/opencode/brag-update.py`.
