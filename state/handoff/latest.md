# Handoff — Post-v0.1.0 — Frontend bake-off: 9 renditions built, none adopted

> Regenerated at the END of the frontend bake-off session from `state/handoff/TEMPLATE.md`.
> It supersedes the brag-regen handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> ADR-0004 `c1b8809`, audit `a11e2fe`, P3 residuals `520a10e`, P3 nitpicks `e7f1a0b`,
> showcase bug fixes `ddaca40`, brag regen `e671f4d`, then this session's commit). The
> `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder: regenerate the frontend to be less "AI-sloppish", and generate 9 renditions —
1 default + 8 different skills (anti-slop, avoid-ai, broom, design-studio,
frontend-design, hallmark, impeccable, taste). Founder located the skills at
`~/Opencode/Designing` (vendor manuals under `skill-bakeoff/vendor/`), then GO'd the
presented plan: research-first BRIEF (recorded P4/P5 viewer research reused), 9 parallel
designer lanes sharing the real `app.js` id contract, shipped `Showcase/web/` untouched,
live screenshot evaluation, **no winner adopted** without a founder pick.

## Phase / status

- Phase: Post-v0.1.0 — frontend bake-off — **GREEN** (harness 9/9 live; vision PASS 9/9;
  shipped gate 9/9; panel approved below).
- Commit: this session's commit (see Uncommitted).
- Contracts touched: **none** (ABI/OS v1.2, MEMORY-MAP v1, NORTH-STAR untouched, tag
  `a648f81` unmoved, `MAX_STEPS` unchanged, guest pins unchanged: fetched **41,159,421**,
  transcript `92d2be68…`, wasm 953,083 B `dc04526f…`; workspace **573/0/2**).
- Alignment counter **6** (last audit 2026-12-11, due ≥10).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Skills sourced, not guessed**: after an initial "not installed" check, founder
  pointed at `~/Opencode/Designing`; all 8 vendor manuals verified present
  (frontend-design via `anthropics-skills/skills/frontend-design`). Each lane followed
  its manual first, site constraints second (no external requests/fonts/CDN — every
  conflict logged brief-wins in BUILDER-NOTES).
- **BRIEF.md** (`Showcase/variants/BRIEF.md`): current-page anatomy fixed, honesty copy
  verbatim-locked (compile disclosure, pacing note, trace note, H1, labels), full JS id
  contract enumerated, live-exhibit-first evaluation (booted screenshots, not static).
- **Near-duplicate is data**: vision/Q1 flag avoid-ai ≈ default (cream two-column,
  black terminals; differ in accent/heading treatment). Q1 ruled it legitimate
  bake-off output — present both at pick time; forcing divergence would invent a
  requirement the founder never asked for.
- **Extended harness caught a real defect**: adding live `#compile-run` clicks +
  mobile post-boot overflow to `variants-shots.py` failed design-studio ("#compile-run
  never stable" — UART/trace panes grew with plasma output, pushing compile down).
  Lane fixed with definite pane heights (15.5rem/12.4rem, shipped sizing) + trace ink
  raised; builder- and orchestrator-reverified (bbox stable, compile fires
  `fib(10)=55`); harness3 PASS 9/9. R1's pre-adoption suggestion thus already done.

## Panel outcomes (parallel panel, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (live function: harness boot/plasma/compile structural
  contract all 9; minors are candidate trade-offs — hallmark 390px trace half-cut,
  taste controls below 900px fold, frontend-design internal SVG scroller at 390px,
  anti-slop/impeccable caption overlap, design-studio dim trace then noted).
  R2 **APPROVED** (holds: shipped web untouched, build.sh copies web/ only, tag ref
  read `a648f817…`, zero external hits independently grepped, no secrets; its two
  no-shell items closed by orchestrator git/sha256 run). Q1 **APPROVED** (verbatim:
  exactly the 9 named folders, manuals cited per notes, no winner adopted, no creep;
  near-duplicate judged legitimate data). Q2 **CHANGES_REQUESTED** evidence-only
  (vision verdicts prose-only; contact-sheet sha truncated; design-studio trace
  caveat unresolved in artifacts).
- **Closure:** `variants-vision.txt` (rounds 1–3 persisted with lane provenance),
  `variants-shots-sha.log` (full sha256s; contact sheet `a4c216a4…`, tile order
  documented), round-3 design-studio recheck PASS (trace readable, caveat closed),
  extended harness3 9/9. Q2 closure **APPROVED**; fresh whole-tree **APPROVED**
  (suggestion: tighten harness id check to parsed DOM if it becomes the shipped
  regression). ≥1 APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **Winner adoption is pending founder pick** — shipped page is still the pre-bakeoff
  design. Adoption must fix the winner's minors (see Next actions) and re-run
  `screenshot.py` (it asserts shipped-page anchors) + gate.
- Encoded-asset note from brag session unchanged; capture residuals unchanged.
- Doc lag unchanged: NORTH-STAR says S1 (founder-owned); `OS.md` seven-file
  enumeration without `/edit`; no `LICENSE`.

## Blockers

- None. Founder pick is the only gate to adoption.

## Next actions (ordered; first is the next session kickoff)

1. **Founder picks a winner** among `Showcase/variants/<name>/` — browse live from
   `/var/tmp/opencode/variant-sites/<name>/` (serve that root) or the contact sheet
   `/var/tmp/opencode/shots/variants-contact-sheet.png`. Note avoid-ai/default
   near-duplicate. Then an adoption session: copy winner → `Showcase/web/`, fix its
   minors (hallmark 390 trace half-cut; design-studio pane-edge partial rows;
   anti-slop/impeccable trace-caption overlap; taste below-fold controls;
   frontend-design internal SVG scroller; tighten harness id check if promoted),
   update `screenshot.py` expectations if anchors moved, gate 9/9 + panel.
2. Else founder-pick territory: capture-gate residuals, K page-side probe (only if
   approved), deferred hardening (SLOT_COUNT/MAX_PROCS, Disk write8/16, __memcpy
   over-read). Counter 6 (audit due ≥10).

## Uncommitted files

None at close except this session's commit contents; verified with
`git status --porcelain` after committing. `Showcase/dist/` gitignored (0 tracked);
variant shots live in `/var/tmp/opencode/shots/variants/`, not the repo.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| 9 renditions, manuals followed | `ls Showcase/variants/*/BUILDER-NOTES.md` + BRIEF | 9/9 folders ×3 files; notes cite each vendor manual (Q1 line-cited) |
| ID/preset/honesty contract | reconcile sweep → `variants-reconcile.log` | all 9: missing_ids=[], preset byte-identical, aria-live=3, external_hits=[]; design-studio H1 span renders verbatim (recapture log) |
| Live function 9/9 (boot/plasma/compile) | `python3 Showcase/test/variants-shots.py` (`variants-harness3.log`) | PASS 9/9: booted, plasma frame 1, compile click `fib(10)=55` halted, no page errors, overflow m=0 d=0 (harness2 FAIL caught design-studio pane-growth pre-fix) |
| Visual proof (all variants) | harness shots + @vision rounds 1–3 (`variants-vision.txt`) | 9/9 PASS desktop+mobile legible, plasma rendering; contact sheet `a4c216a4…`; design-studio fixed shot `21550b45…` trace readable (quoted lines) |
| Shipped gate 9/9, pins unchanged | task-gate 9 commands (`variants-gate.log`) | `GATE PASSED (9 command(s))`; fetched 41,159,421 / transcript `92d2be68…` / wasm `dc04526f…` (orchestrator sha256sum) |
| Holds honored | git status/rev-parse/sha256sum | only untracked `Showcase/variants/` + harness; tag `a648f817…`; `Showcase/web/` unmodified; dist has no variant files |
| JSON valid + counter | `python3 /var/tmp/opencode/variants-update.py` + json load | valid; counter 6; decisions 296 / open_risks 159 / next_actions 65 / artifacts 432 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick first**: choose a bake-off winner (or none). Adoption is a separate
  gated session (see Next actions) — do not silently promote a variant.
- Do not: move tag `v0.1.0`, change frozen contracts (ABI/OS **v1.2**), edit
  NORTH-STAR, commit `Showcase/dist/` or shots, raise `MAX_STEPS`, hand-edit
  `capture.golden`, break the variant id contract if editing variants, or claim a
  variant is shipped while `Showcase/web/` is untouched.
- Canonical values unchanged: fetched **41,159,421**, transcript `92d2be68…`, wasm
  **953,083 B** `dc04526f…`, workspace **573/0/2**, golden PASS; assets from brag
  session (`74b8b018…/a691424e…/92c289c3…`).
- Evidence: `/var/tmp/opencode/variants-reconcile.log`, `variants-harness3.log`,
  `variants-vision.txt`, `variants-shots-sha.log`, `variants-gate.log`, contact
  sheet + shots under `/var/tmp/opencode/shots/variants/`, staged sites
  `/var/tmp/opencode/variant-sites/<name>/`, `/var/tmp/opencode/variants-update.py`.
