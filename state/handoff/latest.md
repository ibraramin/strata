# Handoff — Post-v0.1.0 — Frontend bake-off round 2: ground-up multi-page, none adopted

> Regenerated at the END of the round-2 bake-off session from `state/handoff/TEMPLATE.md`.
> It supersedes the round-1 handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> ADR-0004 `c1b8809`, audit `a11e2fe`, P3 residuals `520a10e`, P3 nitpicks `e7f1a0b`,
> showcase bug fixes `ddaca40`, brag regen `e671f4d`, bake-off round 1 `7725cde`, then
> this session's commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder corrected round 1: not a facelift — a **complete ground-up UI** with more
pages (architecture for CPU/GPU/OS, a language page, programs, plus designer-invented
extras), all variants from the **same starting point** with design free. Founder
decisions: multi-page files; live-launch program cards; facts locked, copy free;
archive round-1 and rebuild ground-up. GO'd plan: shared `PACKET.md`, `app.js`
`?app=` autostart enabling change, 9 fresh designer lanes, multipage live harness,
vision, shipped gate, panel — **no winner adopted** without a founder pick.

## Phase / status

- Phase: Post-v0.1.0 — frontend bake-off round 2 — **GREEN** (harness2 9/9; vision
  live PASS 9/9; shipped gate 9/9; panel approved below).
- Commit: this session's commit (see Uncommitted).
- Contracts touched: **none** (ABI/OS v1.2, MEMORY-MAP v1, NORTH-STAR untouched, tag
  `a648f81` unmoved, `MAX_STEPS` unchanged). Guest pins unchanged: fetched
  **41,159,421**, transcript `92d2be68…`, wasm 953,083 B `dc04526f…`; workspace
  **573/0/2**. Shipped `Showcase/web/index.html`+`style.css` byte-untouched vs HEAD
  (`variants2-r2verify.log`); the **only** shipped-file change is the plan-approved
  `app.js` autostart block (`app.js:923-931`, whitelist `app.js:90`).
- Alignment counter **7** (last audit 2026-12-11, due ≥10).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Round 1 archived intact**: `Showcase/variants/` → `Showcase/variants-round1/`
  (29 files, R100 staged renames persisted in `variants2-staged.log`); round-1
  harness renamed + path updated. Round-2 lanes were fresh sessions — round-1
  designers deliberately not follow-upped, to avoid anchoring.
- **Autostart enabling change** (shared, shipped `app.js`): `?app=` validated by
  exact `CANONICAL_APPS.includes()` before assignment to `pendingRunApp` +
  `bootRequested`, replayed through the existing button handler (`app.js:552-557`)
  — one launch path for clicks and deep links. Probe: plasma frame 3 with zero
  clicks, bogus value ignored, plain page unchanged; vision PASS on the capture.
  R1 verified TDZ ordering (decl `app.js:574` executes before assignment `:929`
  and `bootPage()` `:933`) and no injection surface (whitelist before selector
  interpolation; nothing URL-derived reaches DOM as HTML).
- **Packet, not template**: `Showcase/variants/PACKET.md` locks only facts,
  honesty invariants (compile = host-side halt-mode not in-V-OS, edit RAM-only,
  pacing page-side), minimum pages (index/architecture/language/programs), and
  the index-only JS contract. 6/9 variants invented a `proof.html`; IA/copy/layout
  otherwise diverged per builder (punch-card vs disk-listing vs ruled-ledger vs
  screenshot-grid programs pages, etc.). Residual skeleton sameness (page names,
  nav, factual diagram order) is packet-mandated — Q1 ruled it within intent.
- **Copy-duplicate hygiene**: five builders copied `app.js` (one also `vshow.wasm`)
  into their folders; all copies sha-verified byte-identical to dist and **removed**
  by the orchestrator (BUILDER-NOTES annotated; harness2 stages dist copies).
- **Extended-harness lesson carried**: round-2 panes use definite heights; harness2
  clicks compile under running plasma in every variant (no stability failures).

## Panel outcomes (parallel panel, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (autostart whitelist/TDZ/replay verified; composition
  argument for non-plasma autostarts noted, not blocking). R2 **APPROVED** (no
  arbitrary-app/injection path; zero external refs independently grepped; caller
  git/sha items closed in `variants2-r2verify.log`). Q1 **APPROVED** (verbatim
  ground-up intent + all four founder decisions; sameness = mandated minimum).
  Q2 **CHANGES_REQUESTED** evidence-only (claim-5 citation conflation; claim-7
  staged renames not persisted — my first staged log was `head`-truncated before
  the autostart tail, caught by Q2).
- **Closure:** `variants2-staged.log` completed with the autostart grep tail
  (`app.js:923-929`); claim-5 citation separated (gate log vs app.js lines) in
  this handoff. Q2 closure **APPROVED** both items; fresh whole-tree **APPROVED**
  (notes: design-studio contrast qualitative minor — tokens measured by lane at
  muted oklch68 on oklch13, no sub-AA counterexample constructed, fix-on-adoption;
  harness prints overflow "0" for tolerance ≤1 — log proves ≤1, wording noted).
  ≥1 APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **Winner adoption pending founder pick** (see Next actions). Variant folders are
  not standalone-runnable (harness/README stage `app.js`+wasm beside them) by design.
- Fix-on-adoption minors by variant: design-studio low-contrast body text;
  hero-first below-fold machine (default/taste); trace pane-edge clipping
  (hallmark 390px/impeccable/anti-slop captions); frontend-design internal SVG
  scroller at 390px; taste controls below 900px fold.
- Doc lag unchanged: NORTH-STAR says S1 (founder-owned); `OS.md` seven-file
  enumeration without `/edit`; no `LICENSE`. Capture residuals unchanged.

## Blockers

- None. Founder pick is the only gate to adoption.

## Next actions (ordered; first is the next session kickoff)

1. **Founder picks a round-2 winner** — browse live at
   `/var/tmp/opencode/variant-sites2/<name>/` (serve that root; paths
   `/<name>/index.html` etc.) or the contact sheet
   `/var/tmp/opencode/shots/variants2-contact-all.png` (`310c43ef…`, tile order
   anti-slop avoid-ai broom / default design-studio frontend-design /
   hallmark impeccable taste). Availability note: staged sites are /var/tmp
   artifacts of this session — re-stage per `Showcase/variants/README.md` in a
   later session. Adoption session (separate, gated): copy winner →
   `Showcase/web/`, fix its minors, update `screenshot.py` anchors if moved,
   gate 9/9 + panel.
2. Else founder-pick territory: capture residuals, K probe if approved, deferred
   hardening. Counter 7 (audit due ≥10).

## Uncommitted files

None at close except this session's commit contents; verified with
`git status --porcelain` after committing. `Showcase/dist/` gitignored (0 tracked);
shots/staged sites live under `/var/tmp/opencode/`, not the repo.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Autostart works, safe defaults | `python3 /var/tmp/opencode/autostart-probe.py` (`autostart-probe.log`) | `AUTOSTART_PLASMA: PASS (frame 3, zero clicks)`, `BOGUS_IGNORED: PASS`, `PLAIN_UNCHANGED: PASS`; code at `app.js:90,923-931` (persisted in `variants2-staged.log` tail) |
| Autostart visual | @vision on `shots/autostart-plasma.png` (`61e82fc1…`, in `variants2-vision.txt`) | PASS: vivid plasma frame 19, UART/trace advancing, layout intact |
| 9 ground-up multipage builds | harness static checks (`variants2-harness.log`) | PASS 9/9: min pages present (proof in 6/9), exact id= contract, preset byte-identical, six `?app=` links each, link crawl clean, external sweep clean |
| Live function 9/9 | `python3 Showcase/test/variants2-shots.py` (`variants2-harness.log`) | PASS 9/9: boot → shell, plasma frame 1, compile `fib(10)=55` halted, Programs plasma click-through autostart, no page errors, overflow ≤1 (log prints 0) all pages 1440+390 |
| Visual proof (all pages) | harness shots + @vision (`variants2-vision.txt` rounds 1–live) | Live-sheet PASS 9/9 (vivid plasma every tile, no collapse); pre-boot sheet caveats recorded (design-studio contrast, hero-first fold) — not laundered |
| Shipped gate 9/9 (separate citation) | task-gate 9 commands (`variants2-gate.log:1038-1040`) | `GATE PASSED (9 command(s))`; pins inside: fetched 41,159,421 / transcript `92d2be68…`; autostart-in-tree evidenced separately at `app.js:923-931` |
| Holds honored | `variants2-r2verify.log` + `variants2-staged.log` | specs/NORTH-STAR/web html+css diff empty vs HEAD; tag `a648f817…`; wasm `dc04526f…`/953,083; dist tracked 0; renames R100 staged |
| JSON valid + counter | `python3 /var/tmp/opencode/variants2-update.py` + json load | valid; counter 7; decisions 298 / open_risks 160 / next_actions 67 / artifacts 434 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick first**: choose a round-2 winner (or none). Adoption is separate
  and gated — do not silently promote a variant or delete the other eight.
- Do not: move tag `v0.1.0`, change frozen contracts (ABI/OS **v1.2**), edit
  NORTH-STAR, commit `Showcase/dist/`/shots/staged sites, raise `MAX_STEPS`,
  hand-edit `capture.golden`, widen `?app=` beyond the `CANONICAL_APPS`
  whitelist, or load `app.js` on non-index variant pages.
- Canonical values unchanged: fetched **41,159,421**, transcript `92d2be68…`, wasm
  **953,083 B** `dc04526f…`, workspace **573/0/2**, golden PASS; brag assets
  `74b8b018…/a691424e…/92c289c3…`; round-1 archive at `variants-round1/` (`7725cde`).
- Evidence: `/var/tmp/opencode/autostart-probe.log`, `variants2-harness.log`,
  `variants2-vision.txt`, `variants2-contact-sha.log`, `variants2-gate.log`,
  `variants2-staged.log`, `variants2-r2verify.log`, shots
  `/var/tmp/opencode/shots/variants2/`, staged sites
  `/var/tmp/opencode/variant-sites2/`, `/var/tmp/opencode/variants2-update.py`.
