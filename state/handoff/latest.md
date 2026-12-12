# Handoff — Post-v0.1.0 — Round-2 `default` adopted as the shipped frontend

> Regenerated at the END of the adoption wrap-up from `state/handoff/TEMPLATE.md`.
> It supersedes the round-2 handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` =
> `v0.1.0`, ADR-0004 `c1b8809`, audit `a11e2fe`, P3 residuals `520a10e`, P3 nitpicks
> `e7f1a0b`, showcase bug fixes `ddaca40`, brag regen `e671f4d`, bake-off round 1
> `7725cde`, bake-off round 2 `5304a92`, then this session's commit). Tag unchanged.

## Objective (what this session was asked to deliver)

Founder picked the round-2 `default` rendition ("leagues better than the rest") and
directed the wrap-up: **explicitly isolate what changed** to make its design work
(portable to other sessions), **figure out and fix** the excessive left/right empty
space (suspected display/scaling; pronounced at 1920×1080 too), **make the final
README and package**, **redo the brag video**, and wrap up.

## Phase / status

- Phase: Post-v0.1.0 — frontend adoption — **GREEN** (gate 9/9; screenshot regression
  PASS unchanged; vision PASS; panel approved below).
- Commit: this session's commit (see Uncommitted).
- Contracts touched: **none** (ABI/OS v1.2, MEMORY-MAP v1, NORTH-STAR untouched, tag
  `a648f81` unmoved, `MAX_STEPS` unchanged). Guest pins unchanged: fetched
  **41,159,421**, transcript `92d2be68…`, wasm 953,083 B `dc04526f…`; workspace
  **573/0/2**. Shipped `Showcase/web/` is now the `default` multipage site
  (cmp-identical to `variants/default/`); only pre-existing shipped change retained
  is the round-2 `app.js` autostart block.
- Alignment counter **8** (last audit 2026-12-11, due ≥10).

## Why `default` upgraded (isolated, portable — founder-requested)

1. **Packet freedom, not template lock.** Round 1's BRIEF locked section anatomy
   order + verbatim copy, so lanes could only reskin one page. Round 2 locked only
   facts, honesty invariants, minimum pages, and the JS contract — IA, layout,
   copy voice, extra pages all free. That is the single biggest delta: `default`
   invented a real site (sticky shared nav, hero → exhibit → compile → "go deeper"
   flow, an invented Proof page), others mostly re-skinned.
2. **One material system.** "Paper lab-bench": warm paper, ink rules, hard offset
   shadows, one accent (amber/rust) drawn from the machine, serif display + sans
   body + mono labels — applied identically across all five pages. No mixed tells
   (no gradients/glass/pills/card-soup from other templates).
3. **Dark only where the machine is.** Canvas bezel, UART, trace and compile
   outputs stay near-black; everything else is light paper. The live framebuffer
   becomes the single dark/saturated object — hierarchy by contrast, so the
   exhibit reads as hardware bolted onto the page instead of decoration.
4. **Fluid grids, capped prose.** Grids/cards/fact-strip stretch with the
   container, while text measures stay capped (`18ch` H1, `68ch` lede, `82ch`
   honesty, `62ch` footer). Wide screens gain structure, never longer lines.
5. **Real content architecture.** Locked numbers up front as a fact strip,
   founder claim as a pull-quote card, annotated real fib specimen on Language,
   typographic program cards carrying keys + honesty notes (edit RAM-only,
   pacing) — every section earns its place with verifiable content.

**Width bug, isolated:** `.wrap { width: min(1180px, 100% - 2.5rem) }`
(`default/style.css:38`) capped content at 1180px regardless of viewport —
61% of 1920px, 46% of 2560 CSS-px, ~77% even at 1536 CSS-px (3072@200%).
A design cap, **not** display scaling (100% scaling at 1080p made it worse,
exactly as the founder saw). Second strand: `#screen` fixed at 640px would have
sat stranded-left inside any wider panel. Fix: `.wrap → min(2048px, 100% - 4rem)`,
`#screen → width:100%` (pixelated/aspect preserved). Measured on shipped dist:
1920 → 1856px/96.7% (canvas 1018/1036px), 2560 → 2048px/80%, 390 → 93.4%,
overflow 0 measured (harness tolerance is ≤1px — wording precision noted).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Adoption**: founder pick recorded; `variants/default/{5 pages,style.css}`
  copied to `Showcase/web/` (cmp-identical, `adopt-r2verify.log`); other 8
  variants + round-1 archive retained as artifacts, nothing deleted.
- **Package**: `Showcase/build.sh` (`cp -R web/`) now packages all five pages —
  dist listing verified (8 files). Shipped `screenshot.py` needed **zero edits**:
  every segment anchors on preserved ids/guest text, all PASS on the adopted page.
- **Brag redo**: `capture.mjs` rerun from the unchanged guest build produced
  **byte-identical** assets (same sha256s/sizes/stepped counts) — deterministic
  guest frames + same local encoder; no README asset churn owed.
- **READMEs finalized**: root (multipage + `?app=` autostart, F4 edit wording,
  variants in repo map) and Showcase (adopted multipage section, file map,
  variants2 harness line). `variants/README.md` corrected to winner-adopted.
- **Panel**: R1 APPROVED, R2 APPROVED (caller git/cmp/sha items closed in
  `adopt-r2verify.log`), Q1 APPROVED conditional on this EOL landing (discharged
  here), Q2 closure APPROVED (`adopt-width.log` + `adopt-shas.log` persists),
  fresh APPROVED conditional on EOL. Zero unresolved blocking findings.

## Open risks / known debt

- Adopted hero-first layout still puts the machine below the fold in a
  1440×1120 top capture (founder accepted by picking it; width fix is sideways).
- 2048px wrap cap leaves ≥20% margins above 2560 CSS-px by design.
- Variant folders remain non-standalone (harness stages app.js/wasm) by design.
- Doc lag unchanged: NORTH-STAR says S1 (founder-owned); no `LICENSE`.

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a **fresh session** (this burst carried three closed tasks: brag regen,
   bake-off rounds 1–2, adoption). Founder pick only: capture-gate residuals,
   K page-side probe (only if approved), deferred hardening (SLOT_COUNT/MAX_PROCS,
   Disk write8/16, __memcpy over-read). Counter 8 — alignment audit due at ≥10
   (likely within ~2 sessions; run at that session start before picked work).
2. Demo: `bash OS/build.sh && bash Showcase/build.sh`, serve `Showcase/dist`.

## Uncommitted files

None at close except this session's commit contents; verified with
`git status --porcelain` after committing. `Showcase/dist/` gitignored (0 tracked).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Width cause + fix measured | Playwright on shipped dist → `adopt-width.log` | 1920: wrap 1856px/96.7%, canvas 1018/1036px, overflow 0; 2560: 2048px/80.0%; 390: 93.4% (tolerance ≤1px wording noted) |
| Adopted copy identity | `cmp` all pages+css (`adopt-r2verify.log`) | INDEX/CSS + architecture/language/programs/proof IDENTICAL web vs variants/default |
| Shipped regression unchanged | `python3 Showcase/test/screenshot.py` (`adopt-screenshot.log`) | PASS all segments (boot/plasma/snake/vtext/gputest/edit/compile/buttons/meters), zero script edits |
| Full gate 9/9 | task-gate 9 commands (`adopt-gate.log`) | `GATE PASSED (9 command(s))`; pins fetched 41,159,421 / transcript `92d2be68…` / wasm `dc04526f…` |
| Visual proof (adopted) | @vision on shipped shots (`variants2-vision.txt` ADOPTION ROUND) | PASS 3/3: boot anchor (live terminal), plasma full-frame, architecture diagram legible full-width |
| Brag redo | `node Showcase/test/capture.mjs` (`adopt-capture.log`) + `adopt-shas.log` | Complete; stepped 50,770,000/instr 50,659,030 identical; sha256s `74b8b018…/a691424e…/92c289c3…` byte-identical to baseline |
| Holds honored | `adopt-r2verify.log` | specs/NORTH-STAR diff empty; tag `a648f817…`; dist tracked 0; changed names = adoption paths only |
| JSON valid + counter | `python3 /var/tmp/opencode/adopt-update.py` + json load | valid; counter 8; decisions 300 / open_risks 161 / next_actions 69 / artifacts 436 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (counter 8): adoption closed; shipped site is the
  `default` multipage design. Serve: `bash Showcase/build.sh && python3 -m http.server -d Showcase/dist 8000`.
- Do not: move tag `v0.1.0`, change frozen contracts (ABI/OS **v1.2**), edit
  NORTH-STAR, commit `Showcase/dist/`/shots, raise `MAX_STEPS`, hand-edit
  `capture.golden`, widen `?app=` beyond `CANONICAL_APPS`, load `app.js` on
  non-index shipped pages, or delete bake-off variants without founder say-so.
- Canonical values unchanged: fetched **41,159,421**, transcript `92d2be68…`, wasm
  **953,083 B** `dc04526f…`, workspace **573/0/2**, golden PASS; brag assets
  `74b8b018…/a691424e…/92c289c3…` (8.5s/75.0s).
- Evidence: `/var/tmp/opencode/adopt-width.log`, `adopt-shas.log`,
  `adopt-capture.log`, `adopt-harness-default.log`, `adopt-screenshot.log`,
  `adopt-gate.log`, `adopt-r2verify.log`, `variants2-vision.txt`, shots
  `/var/tmp/opencode/shots/s8-web*.png`, `/var/tmp/opencode/adopt-update.py`.
