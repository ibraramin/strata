# Handoff — Post-v0.1.0 — P4-residuals switch-away hardening

> Regenerated at the END of the P4-residuals session from `state/handoff/TEMPLATE.md`. It
> supersedes the founder-pick #5 handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `ea0a6d7` = P1, `f7f2db7` = audit+P2, `4911c69` = P3, `12568d2` = P4, `7e50af1` = P5,
> `f2b1c94` = capture gate, then this session's P4-residuals commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Remaining founder-pick territory after founder-pick #5: (1) P3 alloc-export hardening
(founder-gated); (2) P4 residuals; (3) bare-pid wait ADR; (4) kernel gutter. The session
presented that territory and waited; the founder delegated — "Pick one yourself" — and the
orchestrator scoped all four items (3 parallel explorer lanes) and picked **P4 residuals
items 1+2+3+5 (switch-away foreground hardening), page-only**, then GO'd the presented plan
on the recommended scope: (1) track manually-started apps, (2) clear stale `foregroundApp`,
(3) gate the edit quit couplet on dump/quit-confirm transients, (5) Phase-C backspace settle
loop. Explicit exclusions: #4 by-design modified-edit discard, #6 cap literals, #7 meter 99%,
#8 `lib.rs:32` wording. Contracts: **none touched**; `docs/NORTH-STAR.md` untouched; tag
unmoved; `Showcase/dist/` not committed; `MAX_STEPS` unchanged.

## Phase / status

- Phase: P4-residuals switch-away hardening — **GREEN** (page-only; gate 9/9 on final tree;
  vision PASS; panel round 1 + closure re-reviews + fresh confirmation all APPROVED,
  zero blocking — see Panel outcomes).
- Commit: this P4-residuals commit (app.js + screenshot.py + Showcase README + EOL files).
- Machine now: **unchanged by this session** — fetched **40,937,767**
  (steps 40,937,800), transcript sha256 `7c9f140c…` / FNV `0xa4906126db4382c4`,
  framebuffer FNV `0x7c3286993036d665`, disk **265 sectors / 8 files**;
  wasm **944,356 B** sha256 `ae417b1b…` (byte-identical, evidence log);
  workspace **570/0/2**; `capture.golden` sha256 `af946210…` unchanged.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Pick rationale (founder-delegated choice):** all four territory items scoped first.
  Kernel gutter rejected for this session (explorer: needs ADR + `COLS 80→79` since
  `80×8=640` fills the framebuffer — `OS/kernel/console.vl:26-33,127` — plus framebuffer/
  capture re-pin and a founder drift gate). Bare-pid wait rejected (ADR + syscall 21 for a
  harm no shipped app can hit — shell waits only just-spawned/zombie pids). P3 alloc-export
  hardening deferred (alloc/free exports move the wasm hash and add a new unsafe surface
  while `panic=abort` instance isolation stays a separable larger change). P4 items 1+2+3+5
  chosen: the only item closable with zero wasm/kernel change and zero canonical drift, and
  the manual-`run edit` switch-away hang is reachable today via the documented terminal.
- **Implementation (Showcase/web/app.js only for shipped code):** (1) `trackPhysicalKey`
  (~392, parse ~417-428) accumulates physical-keydown bytes only while
  `foregroundApp==null && status==0`, parses `run <app>`/bare `<app>` on Enter (canonical
  list; strips one leading `/`, extra args ignored — mirrors `shell.vl:421-434,513-518`),
  `exit` clears; button injections bypass keydown so no double-set. (2)
  `updateForegroundFromTranscript` (~194) arms after non-prompt transcript, then clears on
  prompt return (also resets shell buffer + Esc-mirror flag). (3) Dump gating: transcript
  `--- END DUMP:` marker + framebuffer-sample settle over two renders (~217-246); dismissal
  = sample change after settle; Phase B sends nothing while dump active, polls ≤20 s,
  timeout aborts fail-safe injecting nothing. Quit-confirm is framebuffer-only (`edit.vl`
  FD_ERR), so the page mirrors the physical Esc keydown in tracked edit and Phase B answers
  only `y` (121) when pending; the mirror is cleared on new dump marker and on dismissal.
  (5) Phase-C bounded settle loop (10 attempts/3 s, ~605) over `shellPromptRemainder()`
  (~268) which simulates shell `\b␣\b` echoes (a cleared line is otherwise undetectable in
  the raw transcript). Follow-ups: Phase-B shell-foreground skip (~586-601 — no quit key /
  20 s poll when the shell prompt line itself is foreground) and a local post-couplet poll
  that exits on `shellPromptRemainder()>=0` instead of burning 20 s on the unmodified-edit
  stray-`y` case.
- **Gate failure → fix chain (orchestrator evidence, all logged):** gate1 FAILED at case (d)
  (`p4res-gate.log`: step budget reached, instr 399,812,883, tail `v-os> run paq`) — the old
  Phase B sent `q` into a shell-foreground partial line and polled 20 s for a prompt that
  could never return; the Phase-B shell-foreground skip fixed it (gate2 9/9). Case (c2) got
  its own fresh session (was 95% cumulative). Closure per R1: `await sleep(120)` before
  `continue` in the dump-in-progress branch (busy-spin fix), parse robustness, Esc-mirror
  clearing, post-couplet poll, (b) `foregroundApp===null` assertion, (b-slash) case with its
  own fresh session (gate3 shared-session margin 75% → 28-35%). Final gate4 9/9 margins:
  (a) 26% (b) 32% (b-slash) 28% (c1) 58% (c2) 29% (d) 21%.
- **Panel round 1:** Q1 APPROVED (Esc-mirror + Phase-B skip judged in-scope; asked that the
  skip be recorded here — it is, above), R2 APPROVED (exclusions verified; fail-safe design
  praised), R1 CHANGES_REQUESTED (1 major: dump-in-progress busy-spin, above; plus
  non-blocking notes — (b) not pinning item 2, slash/extra-arg forms, unmodified-Esc 20 s
  burn, Esc-mirror/dump race, two theoretical fail-safe notes, one comment citation drift —
  all addressed or recorded below), Q2 CHANGES_REQUESTED evidence-only (wasm/golden sha,
  diffstat, vision verdict unpersisted — closed by `p4res-evidence.log` + `p4res-vision.txt`).
- **Alignment:** counter 5 → 6 at this EOL (last audit 2026-12-10, next due ≥10).
  The hardening serves north-star metrics 1/4 (exhibit app-switching works when apps are
  started from the terminal) — no scope drift, no non-goal breach. `docs/NORTH-STAR.md`
  still says S1 (founder-owned lag, flagged, untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 CHANGES_REQUESTED (busy-spin major), R2 APPROVED, Q1 APPROVED,
  Q2 CHANGES_REQUESTED (evidence-only: sha/diffstat/vision artifacts missing).
- **Closure round:** busy-spin yield fix, parse/Esc-mirror/post-couplet fixes, (b) pin +
  (b-slash) case + fresh sessions, README nitpicks, persisted evidence bundle + vision txt,
  gates 3–4 green on the closure/final trees. Re-reviews on the final tree: **R1 APPROVED**
  (busy-spin blocking finding explicitly CLOSED; in-progress branch inspection-verified,
  unexercised by tests — recorded below), **Q2 APPROVED** (all four evidence gaps closed
  with matching artifacts), **fresh whole-tree confirmation APPROVED** (one non-blocking
  doc nit — "fresh session each" wording for (a)+(b) — fixed in CHANGELOG/activeContext
  before commit). At least one APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **Next territory (founder pick only):** P3 alloc-export hardening (founder-gated: JS
  scratch/sbrk assumption; `copy_in` trusts JS ptr/len; `panic=abort` traps the shared
  instance); remaining P4 residuals **#4** by-design modified-edit discard via pre-sent `y`,
  **#6** `SESSION_CAP`/screenshot cap literals vs `MAX_STEPS`, **#7** meter 99% at
  exhaustion, **#8** cosmetic `lib.rs:32` wording (forces wasm re-hash); bare-pid wait ADR
  (same-incarnation waits remain API-inherent after wait-gen; no shipped app can hit it);
  kernel gutter (~1px x=0 clip — fix needs ADR/`COLS` decision + drift gate + re-pin).
  Regalloc starvation tuning + orphan-zombie reparenting retired at the 2026-12-10 audit
  (recorded risks only, revisit on observed failure).
- **Timing sensitivity (new residual cases):** budget burn is wall-clock-polling dependent —
  observed (c1) 50% isolated → 77% in gate3 context → 58% gate4; (d) was 89–99% pre-fix.
  Fresh Reset+Boot per case (only (a)+(b) share session 1). If a case flakes, rerun before
  investigating; record margins in the gate log.
- **Dump-settle heuristic (R2 suggestion):** dismissal = any fb-sample change after settle;
  a late fb-only repaint could in principle false-trigger (two-render settle absorbs the
  Press-any-key paint). A stability-window hardening is the recorded follow-up if observed.
- **Theoretical R1 notes (constructed, fail-safe, not observed):** dismissal before settle
  samples can lock the captured sample onto the editor screen (20 s abort, injects nothing);
  Phase-B shortcut reads render-time transcript (queued unechoed keys could merge with the
  injected line — Phase-C re-snapshot bounds it); the dump-in-progress yield branch is
  inspection-verified only (case (c1) clicks after END +800 ms, so that window is
  unexercised by tests).
- **Capture-gate residuals (unchanged, panel-noted earlier):** diff labels are data-line
  ordinals; golden modes still mkdir `titleDir` and wipe the shared `p5-frames` dir;
  trailing-whitespace-only strip; duplicate dump names would collapse (none exist).
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates the v0.1.0
  seven-file image without `/edit`; NORTH-STAR still says S1. Neither touched (frozen /
  founder-owned). No `LICENSE` exists in-tree (founder-owned choice).

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **founder pick only** — remaining territory: P3 alloc-export
   hardening (founder-gated), P4 residuals #4/#6/#7/#8, bare-pid wait ADR, kernel gutter
   (alignment counter now 6, next audit at ≥10).
2. Demo: `docs/DEMO.md` (leads with the GIF/MP4 fallbacks); build
   `bash OS/build.sh && bash Showcase/build.sh`; gate includes
   `node Showcase/test/capture.mjs --check` (Node + dist only; no ffmpeg);
   regenerate brag assets any time with `node Showcase/test/capture.mjs`
   (dist + ffmpeg + DejaVu font).

## Uncommitted files

None at close — this session's commit contains the app.js switch-away hardening +
screenshot.py residual cases + Showcase README docs + EOL set; verified with
`git status --porcelain` after committing. `Showcase/dist/` remains gitignored/untracked
(0 tracked files).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full gate on final tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check" "git diff --exit-code --quiet -- docs/specs docs/NORTH-STAR.md"` | GATE PASSED 9/9 exit 0 (`p4res-gate4.log`); workspace 570/0/2 (32 test-result lines, Q2-summed on gate2, suite untouched); capture gate `[golden] PASS — 26 dumped frame hashes match`; screenshot margins (a)26% (b)32% (b-slash)28% (c1)58% (c2)29% (d)21% |
| Failure → fix chain is real | gate1 vs gate2 logs | gate1 FAIL (`p4res-gate.log`): case (d) timeout, instr 399,812,883 step-budget tail `v-os> run paq`; fixed by Phase-B shell-foreground skip; gate2/gate3/gate4 PASSED 9/9; two consecutive isolated screenshot PASS runs per fixer round (followup + closure + micro-fix logs) |
| Zero shipped-code drift | `sha256sum Showcase/dist/vshow.wasm Showcase/test/capture.golden`; `git diff --stat`; smoke pins | wasm `ae417b1b…` identical, golden `af946210…` identical (`p4res-evidence.log`); diff exactly `app.js`/`screenshot.py`/`Showcase/README.md` (+EOL); smoke fetched 40,937,767 / transcript `7c9f140c…` / FB FNV `0x7c3286993036d665` |
| Scope/tag/contract integrity | gate 8+9, `git rev-parse v0.1.0`, `git ls-files Showcase/dist` | specs/NORTH-STAR diff empty; tag `a648f817…` unmoved; dist tracked 0; exclusions #4/#6/#7/#8 present-verified by R2/Q1 |
| Screenshot gate | `python3 Showcase/test/screenshot.py` case (d) capture `/var/tmp/opencode/shots/p4-residual-paint.png` | **@vision PASS** — "paint visibly running; canvas clean, not blank or corrupt" (concentric-rectangle scene 1, clean layout; terminal line shows backspace-echo boxes between cleared `run pa` and injected `run paint` — noted artifact, canvas unaffected); png sha256 `c0ba11fc…`; verdict persisted in `/var/tmp/opencode/shots/p4res-vision.txt` |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (alignment counter now 6, next audit at ≥10):
  remaining territory is the founder-gated list in Open risks.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls
  0–20), edit `docs/NORTH-STAR.md` (founder-owned), commit `Showcase/dist/`, raise
  `MAX_STEPS`, or claim editor persistence / in-V-OS compiling. The compile panel
  remains host-side Rust→wasm in a **halt-mode** session.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve
  `python3 -m http.server -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
  Capture gate: `node Showcase/test/capture.mjs --check` (no ffmpeg);
  brag-assets regen: `node Showcase/test/capture.mjs` (dist + ffmpeg + DejaVu);
  intentional golden re-pin: `node Showcase/test/capture.mjs --update-golden`
  (review the golden diff like a re-pin).
- Canonical values unchanged: fetched **40,937,767** (steps 40,937,800); transcript
  `7c9f140c…` / FNV `0xa4906126db4382c4`; framebuffer FNV `0x7c3286993036d665`;
  disk 265 sectors / 8 files; wasm **944,356 B** (`ae417b1b…`); workspace **570/0/2**;
  `capture.golden` sha256 `af946210…`.
- Evidence this session: `/var/tmp/opencode/p4res-gate{,2,3,4}.log`,
  `/var/tmp/opencode/p4res-evidence.log`, `/var/tmp/opencode/shots/p4res-vision.txt`,
  `/var/tmp/opencode/shots/p4-residual-paint.png`,
  `/var/tmp/opencode/shots/p4res-followup-run{1,2}.log`.
