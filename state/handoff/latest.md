# Handoff — Post-v0.1.0 — Alignment audit + Showcase P2 (in-RAM editor)

> Regenerated at the END of the audit+P2 session from `state/handoff/TEMPLATE.md`. It
> supersedes the Showcase P0+P1 handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `ea0a6d7` = P1,
> then this session's P2 commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Run the **north-star alignment audit** first (counter 10 ≥ 10, last audit 2026-12-09) — compare
active plans against `docs/NORTH-STAR.md`, propose retire/re-prioritise, reset counter + set
`last_alignment_audit` — then execute founder-approved **P2**: an in-RAM text editor app in
V-OS/V-lang (no ADR, no persistence claim; save = dump to terminal; disk 7→8 files needs drift
gate + re-pin). Founder approvals during execution: drift re-pin accepted, Fix A approved
(browser Ctrl+S/Ctrl+N forwarding + editor burst-batching), screenshot reset-segment Option A
(rejected MAX_STEPS raise). Contracts: **none touched**; `docs/NORTH-STAR.md` untouched; tag unmoved.

## Phase / status

- Phase: Alignment audit + Showcase P2 — **GREEN** (audit done at session start; editor landed,
  founder-gated/ratified re-pins, panel round 1 + closure rounds, final gate green).
- Commit: this P2 commit (editor/build/help/page/screenshot/pins/docs + EOL files).
- Machine now: fetched **40,558,829** (steps 40,558,862), transcript sha256 `1e063461…` /
  FNV `0xd48989c5ccb7cf30`, framebuffer FNV `0x027ed1286146cb45`, disk 265 sectors / 135,680 B /
  8 files, wasm 331,393 B sha256 `035d2b8ea2520aa9f0b2b20d01bfdb5979176eccd58a62b17b1d26e3fd52414d`,
  workspace **563/0/2**.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Alignment audit 2026-12-10 (counter 10 → 0 at start, 0 → 1 at this EOL):** goal = one coherent
  self-built stack bootable in a browser proving end-to-end low-level depth. Phase actually
  reached: S1–S9 + `v0.1.0` (`a648f81`) + post-tag hardening + P0+P1 (`ea0a6d7`). All five
  north-star metrics were already met at v0.1.0, so P2–P5 deepen metrics 2/4/5 rather than close
  gaps. Drift flags: NORTH-STAR "Current stage: S1" is founder-owned doc lag (flagged, untouched);
  P3 must stay host-Rust-wasm + labelled halt-mode (non-goal guard); P2 disk 7→8 re-pins canonical
  pins (drift-gated, done). **Retired from active queue:** regalloc starvation tuning, orphan-
  zombie reparenting (safe-sided today, zero metric impact; recorded risks only). **Deprioritised
  pick-one-only:** bare-pid wait ADR ambiguity, kernel x=0 gutter. Founder order P2→P3→P4→P5 kept;
  if the P3 spike fails, pull the P5 layer-cake README ahead of P4. No rule prune proposed.
- **P2 editor design (research-first + explorer):** modeless always-insert app at contractually
  free slot 6 (base `0x00160000`, OS §3 free row — no frozen value changed, no ADR, specs
  untouched). Loads `/README` as a sanitized in-RAM copy (printable+`\n`, ≤80 cols/line) or empty
  scratch via Ctrl+N; heap buffer 8 KiB; all screen painting via fd2 (full repaint per batch:
  header + 27-row viewport + footer, `_` cursor cell) so the transcript stays clean; Ctrl+S dumps
  the buffer to fd1 labelled RAM-only/NOT-to-disk; Esc quit-confirm when modified; modified flag
  clears only on Ctrl+N (dump does not clear it). Keys: printable, Enter, Backspace (8/127),
  arrows `ESC[A-D` (poll-window disambiguation from bare Esc), Ctrl+S dump, Ctrl+N new, Esc quit.
- **Drift chain (sole-cause = `ls` edit-size digits at every step):** Stage 1 fetched
  38,250,086 → 40,495,615 (transcript `eeaaa1ff…` → `d1c83cc1…`, FB `0x86df10cb…` →
  `0x2c9bc79a…`, disk 220 → 264 sectors) — **founder accepted** before re-pin. Fix A changed the
  image 22,116 → 22,356 B → fetched 40,515,395 (FNV `0x663df2f4…`) — **founder approved Fix A**.
  Closure guard changed it → 22,404 B → fetched **40,519,531** (orchestrator-verified sole-cause:
  byte diffs at indices 642–644 only; substituting `22404→22356` reproduces the prior
  sha `51ba42b5…`/FNV exactly). **Closure-2 (founder-ratified):** the
  closure-guard re-pin above was panel-driven (not founder-gated at the time) — founder
  **ratified** it 2026-12-10 and approved fixing the R1 re-review join-overflow hole:
  `do_delete` now rejects a backspace-join when prev+cur line > 80 (S4 replay: README
  lines 3+4 = 52+62 rejected intact; S2 short joins still work). Edit grew 22,404 → 22,866 B
  crossing disk 264 → 265 sectors — expanded sole-cause (sector digit byte 231 + size digits
  642–644; dual substitution reproduces prior sha/FNV exactly, orchestrator-verified).
  Final: fetched **40,558,829**, transcript `1e063461…`, FB FNV `0x027ed1286146cb45`,
  wasm 331,393 B `035d2b8e…`.
- **Fix A (founder-approved):** `app.js` `keyBytes` returned null for every `ctrlKey`, so
  Ctrl+S/Ctrl+N could never reach the guest in-browser (native worked). Minimal forwarding
  Ctrl+S→19 / Ctrl+N→14 (meta/alt still rejected; downstream `preventDefault` verified in code).
  Editor burst-batching: blocking first key, then drain the poll queue applying edits, one
  repaint per batch; dump/new/quit break the batch. Proven by fresh-session Playwright probe
  (real Control+s dump, captures differ) before being folded into `screenshot.py`.
- **Budget finding + Option A (founder-approved):** the same-session marathon segments burn
  ~399.9M of `vshow`'s cumulative 400M `MAX_STEPS` (measured 399,858,656 "step budget reached"
  after gputest) — edit cannot start in that session. `screenshot.py`'s edit segment therefore
  runs fresh after Reset+Boot (documented in-code; exit counter re-baselined). Raising
  `MAX_STEPS` was **rejected** for P2 (P4 budget-meter territory).
- **Closure round:** 80-col guard now rejects by current line length (`edit.vl:175`), not only
  cursor column (mid-line insert on a full line previously made 81 cols and broke paint);
  `smoke.rs` "seven-file" comment → "eight-file" (comment only).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 APPROVED (non-blocking: 80-col edge above, stale native-log key rendering,
  ESC-sequence nitpicks), R2 APPROVED (notes: OS.md/`/README` enumeration lag, smoke.rs comment,
  shell ctrl-byte path), Q1 CHANGES_REQUESTED (Ctrl+N never replayed — closed by closure S1/S2),
  Q2 CHANGES_REQUESTED evidence-only (stale pre-FixA canonical citation, unpersisted sole-cause/
  vision/approvals — closed by `p2-closure-canonical.txt/.err`, orchestrator sole-cause
  verification, `p2-vision.txt`, this EOL record, capture re-hash below).
- **Re-reviews after closure round 1:** R1 APPROVE (join-overflow issue → closure-2 guard),
  Q1 APPROVED, Q2 CHANGES_REQUESTED (closure-guard re-pin lacked an explicit founder-approval
  record — closed by founder ratification recorded in state + handoff), fresh
  CHANGES_REQUESTED (handoff asserted the not-yet-landed commit/clean tree, `Showcase/README`
  +136 arithmetic typo, placeholder — closed by closure-2 doc fixes, these outcome fills, and
  the commit + post-commit clean-tree check that end this ritual).
- **Final affected re-reviews** (R1 join guard, Q2 ratification/final numbers, fresh whole-tree
  incl. committed-clean verification): dispatched on this EOL draft; outcomes appended below
  before the closing commit: R1 final APPROVE (join guard verified at all positions, S4
  discriminates), Q1 APPROVED (earlier re-review; closure-2 changed no scope), Q2 final
  CHANGES_REQUESTED wording-only (stale next_actions entry + phase-line phrasing — closed by
  superseding append-only state entries + qualification in this commit), fresh APPROVED
  (arithmetic exact to 40,558,829, pins/EOL/honesty consistent). Zero blocking findings remain;
  the Q2 wording item is closed in-tree by this commit and re-verified post-commit below.

## Open risks / known debt

- **Next territory (founder-approved order):** P3 browser compile-and-run — timeboxed
  `vlang`→wasm32 spike first (labelled halt-mode emulated-vCPU session, preset snippet;
  fallback = in-machine interpreter playground; pull P5 README ahead of P4 if the spike fails);
  P4 capabilities polish (all-app buttons incl. edit, budget meter — the product answer to the
  400M session cap); P5 brag GIF/video + professional README/repo (research-led; includes the
  `OS/fs/README` app-list update, which changes `/README` size and needs its own drift gate).
  Still excluded without a founder pick: bare-pid wait ADR, orphan reparenting, regalloc
  starvation tuning, kernel left-margin gutter (FB re-pin).
- **P2 residuals (non-blocking, panel-noted):** `ESC[` + non-arrow byte eats that byte and the
  following bytes insert as text (PageUp inserts `~`); confirm prompts read raw keys (arrow at
  prompt cancels, leftovers insert); bare-Esc quit on an unmodified buffer consumes the next
  byte (documented in `edit.vl`); shell accepts Ctrl+S/N bytes into the command line (echoed
  control glyphs → `unknown:`, harmless); cursor `_` at col 0 falls in the clipped x=0 column
  (Ln/Col header compensates); exactly-80-col lines rely on console auto-wrap; repaint ≈13M
  steps per human keypress (bursts batch to one repaint); `screenshot.py` pre-edit segments run
  within ~0.2M of the 400M cap (one timing-dependent flake observed during gputest — rerun
  before investigating); untested branches remain: buffer-full, OOM, sanitizer drops, viewport
  scroll >27 rows, empty-buffer dump, ignored CR/ctrl bytes.
- **Doc lag (founder-visible):** `docs/specs/OS.md` §3/§6/§8/§9 still enumerate the v0.1.0
  seven-file image without `/edit` (slot 6 was contractually free → no frozen value changed, no
  ADR per founder scope; reconcile at the next contract touch). NORTH-STAR still says S1.

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **P3 spike brief:** timeboxed `vlang`→wasm32 spike (compile the preset
   snippet in-browser, run on the emulated vCPU in a labelled halt-mode session, show errors +
   disassembly). Stop and report the spike result before building the panel; on failure use the
   in-machine interpreter-playground fallback (honestly labelled) and pull P5 README ahead of P4.
2. P4 polish (all-app buttons incl. `edit`, budget meter making the 400M cap visible), then P5
   research-led brag assets + professional README/repo. Demo: `docs/DEMO.md`; build
   `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — the P2 commit contains the editor + build/help/page wiring + re-pins/docs +
screenshot segment + this EOL set; verified with `git status --porcelain` after committing.
`Showcase/dist/` remains gitignored/untracked; `Showcase/test/__pycache__/` removed before commit.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Audit counters reset | `python3 /var/tmp/opencode/p2-eol-state.py` + `jq` | Applied asserted; `sessions_since_alignment_audit` 10→0 at start, 0→1 at EOL; `last_alignment_audit=2026-12-10`; JSON valid |
| Editor logic incl. Ctrl+N/arrows/join/line-full | `python3 /var/tmp/opencode/p2-closure-native.py` | OVERALL PASS: S1 dump = `CD` only (scratch), S2 first line `V-OS READMEZQ` (join+confirm-n), S3 dump line = 80×`a`, no `x` (`p2-closure-native.log`) |
| Full gate incl. parity pins both runners | `bash scripts/gates/task-gate.sh "cargo test --workspace" "bash OS/build.sh" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "test -s …p2-edit-screen.png" "test -s …p2-edit-dump.png" "git diff --check"` | GATE PASSED 7/7 (`p2-gate-final2.log`); workspace 563 passed / 0 failed / 2 ignored |
| Canonical pins (final) | native canonical (`p2-closure2-canonical.txt/.err`) + wasm smoke in gate | fetched 40,558,829 (steps 40,558,862), transcript sha `1e063461581083faddf8c7d93ca6cef15bf1870f381aed27043dfc38ab1f884c`/FNV `0xd48989c5ccb7cf30`, FB FNV `0x027ed1286146cb45`, disk 265 sectors, wasm 331,393 B `035d2b8ea2520aa9f0b2b20d01bfdb5979176eccd58a62b17b1d26e3fd52414d` |
| Drift sole-cause (closure-2 step) | python3 substitution on `p2-closure2-canonical.txt` vs `p2-closure-canonical.txt` | Diff bytes 231 (264→265 sectors) + 642–644 (`22404`→`22866` digits) only; dual substitution reproduces prior sha `040b0e67…` + FNV `0xd5cc02789ab843e3` exactly (orchestrator-verified) |
| Browser edit end-to-end | `python3 Showcase/test/screenshot.py` | EXIT 0 PASS (`p2-closure-screenshot.log`); edit segment fresh after Reset+Boot (400M cap documented in-code); captures below |
| Visual quality | screenshot captures + @vision (3 rounds) | Content PASS all criteria both rounds; legibility FAIL-marginal = pre-existing x=0/smear defect (`p2-vision.txt`); screen sha `a265122791f1e6c0fdb79b322f1644eef561b6c3c6ee1d5c6617004fc051655f`, dump sha `ebe1272e396f18082297e5701b3c0902798831409a7850e3993d9745a0c6ef35` (re-hashed at close, `p2-gate-final2.log` tree) |
| Scope/tag/contract integrity | `git diff --name-only -- docs/specs`, `git rev-parse v0.1.0` | 0 spec files; tag still `a648f817…`; NORTH-STAR untouched; `Showcase/dist/` untracked |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **P3 spike first** (founder order; audit counter now 1, next audit at ≥10): timeboxed
  `vlang`→wasm32 compile-and-run spike, labelled halt-mode session on the emulated vCPU —
  never claim compiling inside V-OS.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls 0–20 —
  further change needs a new ADR + bump; MEMORY-MAP still v1), edit `docs/NORTH-STAR.md`
  (founder-owned), commit `Showcase/dist/`, or claim editor persistence / in-V-OS compiling.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve `python3 -m http.server
  -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
- Canonical values now: fetched **40,558,829** (steps 40,558,862); transcript `1e063461…` /
  FNV `0xd48989c5ccb7cf30`; framebuffer FNV `0x027ed1286146cb45`; disk 265 sectors /
  135,680 B / 8 files; wasm 331,393 B (`035d2b8e…`); workspace 563/0/2.
- Evidence this session: `/var/tmp/opencode/p2-{gate-final,closure-native,closure-canonical,
  closure-screenshot,fixA2-screenshot,vision}.*`, `p2-closure-native.py`,
  shots `/var/tmp/opencode/shots/p2-edit-{screen,dump}.png`. Retained failures:
  `p2-stage2-screenshot.log` (ctrl-unreachable + budget wall), `p2-fixA-screenshot.log`
  (same-session 400M wall before edit).
