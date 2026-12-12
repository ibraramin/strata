# Handoff — Post-v0.1.0 — Strata rename + Figure 1 + Learn page

> Regenerated at the END of the Strata session from `state/handoff/TEMPLATE.md`.
> It supersedes the publish handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` =
> `v0.1.0`, ADR-0004 `c1b8809`, audit `a11e2fe`, P3 residuals `520a10e`, P3 nitpicks
> `e7f1a0b`, showcase bug fixes `ddaca40`, brag regen `e671f4d`, bake-off rounds
> `7725cde`/`5304a92`, adoption `c2b7b90`, publish+residuals `7c57421`, then this
> session's commit). The `v0.1.0` tag is unchanged; no new tag was created.

## Objective (what this session was asked to deliver)

Founder decisions (presented plan, GO received): **1. Rename VL Stack → Strata**
(display only — page wordmarks/titles, root + Showcase READMEs, NORTH-STAR title
line; internal names unchanged pin churn). **2. Figure 1 redo** on
`architecture.html` in the default lab-bench system, same facts/labels — built in
`variants/default/` via designer lane, then adopt-copy to `web/` (cmp-identical).
**3. New `learn.html`** ("Build your own": CPU → GPU → Language → OS → Toolchain
from this repo's actual history, try-it `?app=…`/`#compile`, nav on all pages;
PACKET facts/honesty, no invented numbers). Holds: do not move tag v0.1.0,
force-push, or touch frozen contracts (ABI/OS v1.2).

## Phase / status

- Phase: Post-v0.1.0 — Strata + Figure 1 + Learn — **GREEN** (gate 9/9 final
  tree; panel APPROVED below; commit pushed `main`-only at EOL, then GitHub repo
  renamed `strata` — see Verification note).
- Commit: this session's commit (see Uncommitted) — pushed to
  https://github.com/ibraramin/strata `main` at EOL (no new tag). Rename via
  `gh repo rename strata` AFTER the push per approved order; old `vl-stack` URL
  redirects (founder-approved). Local `origin` re-pointed at EOL.
- Publication holds: repo rename only; **no LICENSE file** — `Cargo.toml:14`
  declares `MIT OR Apache-2.0`, no license texts in tree (founder pick owed,
  not fabricated).
- Contracts touched: **none** (ABI/OS v1.2, MEMORY-MAP v1; specs diff exit 0).
  NORTH-STAR edited **only** its title line (`# NORTH STAR — Strata`) at founder
  direction; Goal/Non-goals/Metrics/Sign-off untouched.
- Pins: **unchanged** (fetched 41,159,421, transcript `92d2be68…`, wasm
  953,067 B `c6c43a8f…`, workspace 574/0/2, capture golden PASS). Alignment
  counter **10** at EOL — audit due ≥10 at NEXT session start, before picked work.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Naming**: Strata picked by founder (Atlas reserved for PerfPal; Vulcan
  rejected). Display-only sweep: wordmark `VL—STACK`→`STRATA` + `<title>`s/meta/
  SVG title on all 6 pages (variants/default + web), root README `# Strata`
  (working-title dropped), Showcase README title/counts/lists, NORTH-STAR title
  line, CSS/JS exhibit comments. Internal names `vcpu`/`vlang`/guest `v-os`
  banner/crates/dirs untouched — no pin churn.
- **Figure 1**: designer-lane redraw in `variants/default/architecture.html` +
  `style.css` `.diagram` rules (ink rules, offset shadow rects, mono labels,
  amber connectors); 16/16 SVG `<text>` labels byte-identical to HEAD
  (parent script, `strata-figure1-labels.log`); layer order/facts/caption kept.
- **Learn**: new `learn.html` (both trees) — chapters 01 CPU (S1/S2) → 02 GPU
  (S5) → 03 Language (S3/S4) → 04 OS (S6/S7) → 05 Toolchain (S2/S8) + closing
  numbers section; try-it links whitelist `?app=` (snake/paint/plasma/gputest/
  vtext/edit) + `#compile` + plain index; honesty invariants verbatim in meaning;
  canonical numbers only (574/0/2 over PACKET's stale 573, flagged in
  BUILDER-NOTES addendum). Nav Learn header+footer all 6 pages, aria-current
  only on learn.
- **Adoption**: `variants/default/` → `web/` cmp-identical (6 html + style.css;
  BUILDER-NOTES variants-only). `variants2-shots --variant default` PASS pre-
  and post-rename (6 pages auto-globbed); shipped `screenshot.py` unchanged
  (diff exit 0) and PASS.

## Panel outcomes (parallel panel, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (Figure labels/links/nav verified; notes: byte-
  label diff + byte-cmp not lane-verifiable — discharged by parent logs). R2
  **BLOCKED evidence-only** (no shell in lane; all readable checks clean, tag/
  pins verified). Q1 **CHANGES_REQUESTED docs-only** (README five→six counts,
  Showcase title/list). Q2 **BLOCKED evidence-only** (lane could not run cmp/
  sha/git; every artifact it read showed PASS).
- **Closure:** README fixes + parent discharges (`strata-q2-discharge.log`:
  cmp ×7, PNG shas, screenshot.py diff exit 0; `strata-r2-discharge.log`:
  specs exit 0, title-only NORTH-STAR, tag `a648f817…`; figure-labels log).
  Q1 **APPROVED**, Q2 **APPROVED**, R2 **APPROVED**, fresh whole-tree
  **APPROVED** (nitpicks: BUILDER-NOTES historical "5 pages" superseded by
  addendum; index/proof qualified 573 counts stale vs 574 — follow-up).
  ≥1 APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **LICENSE**: Cargo.toml declares `MIT OR Apache-2.0`, no license texts in
  tree (GitHub shows no license; rename to Strata does not affect). Founder
  pick: add canonical texts (needs copyright holder) or drop declaration.
- **Alignment audit due**: counter 10 — run at next session start before
  picked work; propose retire/re-prioritise, reset counter.
- Stale qualified 573-test counts on index/proof pages vs canonical 574/0/2
  (Learn correct) — unify only on founder pick.
- Repo rename relies on GitHub redirect for old `vl-stack` links; local origin
  re-pointed at EOL.

## Blockers

- None for code. Founder decisions owed: LICENSE texts; alignment audit at
  next session start (not founder-optional — counter rule fires).

## Next actions (ordered; first is the next session kickoff)

1. **Alignment audit FIRST** (counter 10 ≥ 10): restate goal+phase vs
   NORTH-STAR, compare active plans, propose retire/re-prioritise, reset
   counter + set `last_alignment_audit`, before executing picked work.
2. Verify Strata live: https://github.com/ibraramin/strata (old URL redirects);
   confirm pushed `main` + tag `v0.1.0` (`a648f81`) intact via ls-remote.
3. LICENSE pick (canonical MIT/Apache texts with holder name, or drop
   Cargo declaration).
4. Optional (founder pick): unify 573→574 qualified counts on index/proof.

## Uncommitted files

None at close except this session's commit contents; verified with
`git status --porcelain` after committing (then pushed main-only; repo renamed
after push per approved order). `Showcase/dist/` gitignored (0 tracked).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Figure 1 same facts | label diff vs HEAD (`strata-figure1-labels.log`) | 16/16 `<text>` labels IDENTICAL=True, same order/viewBox |
| Learn links/nav correct | variants2-shots + R1 lane read | PASS: 6 pages incl learn, `?app=` whitelist only, `#compile` at index:146, aria-current learn-only |
| variants2 PASS pre/post rename | `python3 Showcase/test/variants2-shots.py --variant default` (`strata-variants2.log`, `strata-variants2-postrename.log`) | exit 0 both: boot/plasma/compile/autostart ok, overflow all 0 |
| Adoption cmp-identical | `cmp` ×7 (`strata-q2-discharge.log:1-8`) | OK index/architecture/language/programs/proof/learn/style.css |
| Display sweep complete | grep `VL Stack\|vl-stack` in swept surfaces | none remaining; NORTH-STAR diff = title line only |
| Contracts/tag holds | `git diff --exit-code -- docs/specs` + `git rev-list -n1 v0.1.0` (`strata-r2-discharge.log`) | exit 0; tag `a648f817fc5cc4cb460515d424ac27b06c08e1be` |
| Gate 9/9 + pins final tree | task-gate 9 cmds (`strata-gate-final.log:1046`) | `GATE PASSED (9 command(s))` exit 0; fetched 41,159,421, transcript `92d2be68…`, wasm 953,067 B `c6c43a8f…`, workspace 574 sum; capture PASS 26/26; screenshot.py PASS (unchanged, diff exit 0) |
| Figure 1 visual | full-page PNG `/var/tmp/opencode/shots/strata-architecture-fullpage.png` sha256 `e42074caecf11731a03a4c34475ac6c3879a82c28cb6f8a88e1a9caeb8fd1531` | @vision PASS verbatim: "bottom “vshow — wasm32, raw C ABI” box … complete ink border, offset shadow, legible mono label … No clipped, overlapping, stretched, or broken elements" |
| Learn visual | `/var/tmp/opencode/shots/strata-learn-fullpage.png` sha256 `985446350c842ece0866ff5c13530f50d3fec9a4ad515ca7df4b938e504cc7b5` + top/mobile variants2 shots | @vision PASS verbatim: "All five chapters render in order: 01 CPU, 02 GPU, 03 Language, 04 OS, 05 Toolchain … No horizontal overflow, clipping, overlap, or broken layout" |
| Panel | ≥2+≥2 lanes + closure + fresh | R1 APPROVED; R2/Q1/Q2 closure APPROVED; fresh APPROVED no blocking |
| JSON + counter | `strata-update.py` | valid; counter 10; decisions 309 / risks 166 / next 75 / artifacts 443 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Alignment audit first** (counter 10). Repo: https://github.com/ibraramin/strata
  (old `vl-stack` URL redirects). Serve: `bash Showcase/build.sh && python3 -m http.server -d Showcase/dist 8000`.
- Do not: force-push ever, move tag `v0.1.0`, change frozen contracts (ABI/OS
  **v1.2**), edit NORTH-STAR beyond founder direction, invent LICENSE holder.
- Canonical values: fetched **41,159,421**, transcript `92d2be68…`, wasm
  **953,067 B** `c6c43a8f…`, workspace **574/0/2**, golden PASS.
- Evidence: `/var/tmp/opencode/strata-{gate,gate-final,variants2,variants2-postrename,q2-discharge,r2-discharge,figure1-labels}.log`,
  `strata-fullpage.py`, `strata-update.py`, shots `strata-{architecture,learn}-fullpage.png`.
