# Handoff — Post-v0.1.0 — Showcase P0+P1 (diagnose + fix the browser exhibit)

> Regenerated at the END of the showcase-fix session from `state/handoff/TEMPLATE.md`. It
> supersedes the follow-ups-burst handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `9e91d44` poll_key,
> `fd57b25` regalloc s0–s5, `50c9075`…`1bdad1e` follow-ups burst, then this session's P1 commit).
> The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder reported the localhost:8000 showcase "still a bit broken" and directed: inspect
**everything** with a vision model, then — as the next goals — add a text editor, a way to compile
our language and run it, more capability showcase, plus a brag video/GIF and professional
README/repo. Founder decisions locked at the approval gate: editor = **in-RAM scratchpad**
(no ADR, no persistence claim); compile-and-run = **browser wasm-compiler spike** (honestly
labelled halt-mode session on the emulated vCPU, never "inside V-OS"). This session delivered
**P0** (research + diagnosis) and **P1** (page-only fix) under the research-first gate; P2–P5
remain as approved future briefs. Contracts: **none touched**; `MEMORY-MAP`, `docs/NORTH-STAR.md`
untouched; tag unmoved.

## Phase / status

- Phase: Showcase P0+P1 — **GREEN**. Diagnosis complete (vision 20 frames + pixel crops +
  explorer file:line + presentation research); P1 fix landed page-only (3 files), panel-approved,
  vision PASS twice including a final-tree anchor re-check.
- Commit: this P1 commit (Showcase/web/app.js, Showcase/web/style.css,
  Showcase/test/screenshot.py + state/handoff/activeContext/CHANGELOG EOL files).
- Machine unchanged: fetched **38,250,086** (steps 38,250,115), transcript sha256 `eeaaa1ff…` /
  FNV `0x32b54c12d00acc71`, framebuffer FNV `0x86df10cbcd989335`, disk 220 sectors, wasm
  308,353 B sha256 `6b553806ea5a3494d94105813c3abb0ef6c48d54dc591b43121abc029cf550b2` (identical
  on every build — the page-only nature is proven, not asserted).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **P0 vision (20 frames).** Native guest frames all PASS (an early paint1 "FAIL" was the
  inspector prompt's wrong scene expectation — fills is scene 1, fan is scene 2 by design).
  Browser defects ranked: fractional-scaling smear impression; mobile first viewport (Boot
  below fold, orphaned kicker wrap, illegible shrunk canvas); marathon-session stall;
  stale run-button focus outline.
- **P0 smear locus (pixel-proven).** Nearest-neighbour crops of native FB *and* browser canvas
  are clean single-strike glyphs (vision PASS both) — kernel painting (`console.vl:122-140`)
  and the 1:1 `putImageData` path are exonerated; the smear impression is downstream scaling
  (`max-width:100%` fractional shrink below 1080px + whole-screenshot downscale). ~1px
  left-edge stem clipping at x=0 is real but small; a kernel margin fix is excluded from P1
  (framebuffer-changing, needs its own drift gate).
- **P0 stall locus (explorer, file:line).** The 1s idle throttle froze the machine whenever
  transcript output paused, but paint blocks silently on a key and snake/plasma sleep between
  turns/frames; run buttons injected `run <app>` into the foreground app's key queue (bytes
  eaten, no error). Reproduced as paint→snake→plasma timeout at ~244M cumulative instructions.
- **P0 research (sourced).** Casual: plain-language first line, one Boot affordance above the
  fold, 6–8s hero GIF starting on action. Portfolio reviewer: layer-cake README
  (outcome → demo/GIF → what I built → run → verify → limits), chaptered 60–90s video with
  duration shown, compile panel with a *preset* snippet. Technical peer: spec-linked tables,
  explicit host/guest boundary, determinism rerun on screen. Honesty guardrails: label trimmed
  dead time, no speed-ramping/faked input, numbers only if rerunnable.
- **P1 fix (page-only).** Idle throttle now pauses only when *neither* transcript nor
  framebuffer progressed for 1s (per-pixel RGB checksum per render) — this **supersedes the
  approved prompt-only rule** after the gate measured prompt-only burning the 400M budget
  (399,849,005) with silent paint open; Q1 ratified it as faithful intent. Run buttons are
  async wait-for-prompt (Phase A grace 600ms / 60s pre-first-prompt, Phase B `q` + 20s poll,
  Phase C backspace-clear partial line; inject only at prompt; `runPending` guard; blur +
  canvas focus); `waitForShellPrompt` force-runs the machine while polling (fixes a measured
  deadlock: a paused blocked app could never consume `q`); `runGeneration` cancels pending
  sequences on reset/halt; pre-load clicks replay via `pendingRunApp`. Mobile ≤760px: controls
  above canvas, single-line kicker, natural-size 640px canvas in a scrollable frame.
  `screenshot.py` gains the same-session paint/paint2/snake/vtext/gputest regression sequence
  (prompt-anchored `exit 0` counting, non-background gate, derived captures in the docstring).
- **North-star alignment:** counter 9 → **10** at this EOL (last audit 2026-12-09) — the next
  session MUST run the alignment audit before executing P2. `docs/NORTH-STAR.md` still says
  "Next phase: S1" (founder-owned; untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **P1 round 1:** R1 APPROVED, R2 APPROVED, Q1 APPROVED; Q2 CHANGES_REQUESTED (evidence only:
  wasm sha unlogged, vision verdict pending) → both artifacts persisted
  (`p1-wasm-sha.log`, `p1-vision.txt`) → Q2 re-review APPROVED. Post-panel microfixes (denser
  FB sampling, pre-load replay, generation abort, count/docstring/mkdir) → R1/R2 re-reviews
  APPROVED + fresh confirmation APPROVED. Zero blocking findings at close. Vision PASS 11/11
  twice, second pass anchored to the final-tree captures (closes Q2's traceability residual).

## Open risks / known debt

- **Next territory (founder-approved order):** P2 in-RAM `edit` app (disk 7→8 files needs its
  own drift gate + re-pin); P3 browser compile-and-run (vlang→wasm spike, timeboxed, fallback
  = in-machine interpreter playground); P4 capabilities polish (all-app buttons, budget meter);
  P5 brag GIF/video + professional README/repo (research-led; includes the Showcase/README
  screenshot-docs drift R2 noted). Still excluded without a founder pick: bare-pid wait ADR,
  orphan reparenting, regalloc starvation tuning, kernel left-margin gutter (FB re-pin).
- **P1 residuals (non-blocking, panel-noted):** pre-load replay not cleared by Reset
  (constructed, unobserved); keys may be sent to a halted machine after waiter abort
  (harmless); a hypothetical >1s silent compute-bound app would idle-pause mid-work (no
  shipped app does this); full-buffer checksum cost on phones unmeasured; landscape phones
  (≤1080 but >760px wide) keep controls below canvas; CSS `order:-1` diverges visual/DOM
  focus order (WCAG 2.4.3); `screenshot.py` conditional-`q` guards snake only, exit counting
  assumes code 0, colour thresholds timing-sensitive; paint scenes 3–4 not in captures.

## Blockers

- None. (Alignment audit due at next session start is a gate, not a blocker.)

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **run the alignment audit FIRST** (counter = 10 ≥ 10): compare
   P2–P5 against `docs/NORTH-STAR.md`, propose retire/re-prioritise, reset counter + set
   `last_alignment_audit` — before executing picked work.
2. **P2 editor brief:** in-RAM text-editor app in V-OS/V-lang (load `/README` or scratch,
   edit, dump/save-to-terminal; no persistence claim). Disk-file addition → founder drift
   gate before any re-pin.
3. **P3 compile-and-run:** timeboxed `vlang`→wasm32 spike; on success a preset-snippet panel
   (compile errors shown, run on emulated vCPU in a labelled halt-mode session, disassembly
   view); on failure the in-machine interpreter-playground fallback.
4. **P5 assets/README** research-led when its turn comes (hero GIF, chaptered video,
   layer-cake README). Demo today: `docs/DEMO.md`; build `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — the P1 commit contains the code fix + this EOL set; verified with
`git status --porcelain` after committing. `Showcase/dist/` remains gitignored/untracked.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Machine/wasm unchanged by P1 | `bash Showcase/build.sh` (smoke) ×3 builds | PASS every run; fetched 38,250,086, transcript `eeaaa1ff…`, FB FNV `0x86df10cbcd989335`; wasm sha logged `6b553806…` 308,353 B (`p1-final-build.log`, `p1-wasm-sha.log`) |
| Full same-session app sequence works | `python3 Showcase/test/screenshot.py --out …/p1-boot.png --plasma-out …/p1-plasma.png` | EXIT 0 PASS: boot/plasma/paint/paint2/snake/vtext/gputest all captured (`p1-final-screenshot.log`); earlier FAILs retained (`p1-screenshot.log`: 399M prompt-only burn + `qrun` race) |
| Run-button races fixed | `python3 /var/tmp/opencode/p1-race.py` | RACE1 run-before-boot OK (28,498,985); RACE2 plasma→paint button-switch OK (89,975,596); ERRORS none (`p1-final-race.log`); deadlock iteration in `p1-race2.log` |
| Mobile first viewport | race script layout probe @390×844 | bootTop 531.98, bootBottom 566.77 < vh 844; canvasW 640 natural (`p1-final-race.log:4`) |
| Visual quality (desktop + mobile) | screenshot.py + @vision (2 rounds) | PASS 11/11 both rounds, final-anchor re-check PASS; minors: downscale smear impression, canvas focus ring, paint 3–4 uncaptured (`p1-vision.txt`, shots sha in final log) |
| Smear locus is presentation, not machine | pixel crops native FB + browser canvas (nearest ×3/×4) + @vision | Both PASS clean single-strike; only ~1px x=0 stem clip (`shots-inspect/native/*crop*`, `browser-canvas-region-x4.png`) |
| Scope/tag/contract integrity | `git status --porcelain`, `git diff --stat`, `git rev-parse v0.1.0` | Only `Showcase/web/app.js`, `style.css`, `Showcase/test/screenshot.py` (+EOL files); tag still `a648f817…`; no specs/Cargo/kernel diff |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Alignment audit FIRST (counter = 10):** run it at session start before executing P2;
  compare active plans against `docs/NORTH-STAR.md`, propose retire/re-prioritise, reset
  counter + set `last_alignment_audit`.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls 0–20 —
  further change needs a new ADR + bump; MEMORY-MAP still v1), edit `docs/NORTH-STAR.md`
  (founder-owned), commit `Showcase/dist/`, or claim editor persistence / in-V-OS compiling.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve `python3 -m http.server
  -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
- Canonical values unchanged: fetched **38,250,086** (steps 38,250,115); transcript
  `eeaaa1ff…` / FNV `0x32b54c12d00acc71`; framebuffer FNV `0x86df10cbcd989335`; disk 220
  sectors / 112,640 B; wasm 308,353 B (`6b553806…`); workspace 563/0/2.
- Evidence this session: `/var/tmp/opencode/p1-{final-build,final-screenshot,final-race,
  wasm-sha,vision}.log|txt`, `p1-screenshot.log` + `p1-race2.log` (retained failures),
  shots `/var/tmp/opencode/shots/p1-*.png`, P0 crops under `/var/tmp/opencode/shots-inspect/`.
