# Handoff — Post-v0.1.0 — Published + residuals fixed (naming thread open)

> Regenerated at the END of the publish/fix session from `state/handoff/TEMPLATE.md`.
> It supersedes the adoption handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` =
> `v0.1.0`, ADR-0004 `c1b8809`, audit `a11e2fe`, P3 residuals `520a10e`, P3 nitpicks
> `e7f1a0b`, showcase bug fixes `ddaca40`, brag regen `e671f4d`, bake-off round 1
> `7725cde`, bake-off round 2 `5304a92`, adoption `c2b7b90`, then this session's
> commit). The `v0.1.0` tag is unchanged and pushed; no new tag was created.

## Objective (what this session was asked to deliver)

Founder directives: **1. Publish. 2. Edit it** (NORTH-STAR stage). **3. Fix**
(capture-gate residuals, deferred hardening, K probe). Plus: confirm the width
fix live on a port (served at http://127.0.0.1:8001/, 200s persisted in
`serve-check-dated.log`; port 8000 was still held by the earlier variant-sites
server). A Greco-Roman renaming thread was opened mid-session (shortlist
presented; **no pick yet** — see Next actions).

## Phase / status

- Phase: Post-v0.1.0 — published + residuals fixed — **GREEN** (gate 9/9; panel
  approved below; fix commit pushed at EOL, main only).
- Commit: this session's commit (see Uncommitted) — pushed to
  https://github.com/ibraramin/vl-stack `main` at EOL (no new tag).
- Publication: repo **ibraramin/vl-stack** PUBLIC, created this session;
  `main` + `v0.1.0` (`a648f817…`) pushed with normal pushes; `origin/main`
  verified by `publish-lsremote.log` (HEAD `c2b7b901…` pre-fix-commit).
  **No LICENSE file exists** — `Cargo.toml:14` declares `MIT OR Apache-2.0`
  but no license texts are in the tree (disclosed here; founder pick owed:
  add canonical texts or drop the declaration — not fabricated by agents).
- Contracts touched: **none** (ABI/OS v1.2, MEMORY-MAP v1). NORTH-STAR edited
  **only** in Current stage at founder's explicit direction (exception recorded
  in session-state decisions; Goal/Non-goals/Metrics/Sign-off untouched).
- Pins: guest **unchanged** (fetched 41,159,421, transcript `92d2be68…`);
  wasm re-pinned **953,067 B** `c6c43a8f…` (Disk fix; Showcase/README:176);
  workspace **574/0/2** (Disk custom-base test added). Alignment counter **9**
  — audit due at ≥10 on a subsequent session start.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Publish**: repo created public, pushed main+tag; no force-push anywhere in
  reflog-visible history; fix commit at EOL pushed `main` only, no new tag (Q1
  condition). Working-title slug `vl-stack` provisional pending naming pick.
- **NORTH-STAR**: stage section now reads post-v0.1.0 (dated, founder-directed);
  founder-owned guardrail header retained, edit recorded as founder-instructed.
- **Capture residuals fixed**: duplicate dump-name throw; golden trim both ends;
  named diff labels (`<name> (line N)`); per-pid frames dirs for check/update
  modes (regeneration mode unchanged; concurrent `--check` PASS ×2,
  `capture-conc1/2.log`; golden file untouched).
- **SLOT_COUNT unified**: deleted in `syscall.vl`, all five uses now `MAX_PROCS`
  (sched.vl survivor); `kernel.vbin` sha256 identical before/after
  (`d78a7c45…`, after-value persisted `kernel-sha-after.log`). Host-side
  `Vm/src/lib.rs SLOT_COUNT` is a separate loader domain, deliberately untouched.
- **Disk write8/write16**: now base-relative via `read/write_register(addr)`
  exactly like write32 (previously double-subtracted base → register sb/sh were
  no-ops at any base; no in-tree guest used them — kernel driver is 32-bit).
  Custom-base test added; wasm re-pin is the only pin movement.
- **`__memcpy` over-read closed test-side**: RAM_END fault-placement cases in
  `runtime_mem_word.vl` (aligned len8/len5/len0 flush at 0x400000); mutant
  extra-word-read traps `cause 5, mtval 0x00400000` (memcpy-mutant.log),
  restored PASS; `mem.s` logic unchanged (it was exact; the blind spot was
  harness observability).
- **K probe closed (no fix needed)**: backing col0 lit 92px vs screenshot col0
  162px scaled (highest per-column ratio at col0 — opposite of a clip signature);
  guest-side already measured unclipped; no page change made.

## Panel outcomes (parallel panel, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (capture/SLOT/Disk/K all verified; notes:
  concurrent `--update-golden` still races on the shared golden file with
  identical content — accepted; per-pid dirs never cleaned — /var/tmp litter).
  R2 **APPROVED** (publish holds, whitelist/no-injection, no secrets; caller
  git/sha items closed by orchestrator logs). Q1 **CHANGES_REQUESTED** on one
  blocking item (`__memcpy` documented-not-fixed) + conditional publish-pushback.
  Q2 **CHANGES_REQUESTED** evidence-only (ls-remote + kernel-sha persists;
  serve-check round-bind).
- **Closure:** RAM_END edge cases + mutant proof; `publish-lsremote.log`,
  `kernel-sha-after.log`, `serve-check-dated.log` persisted. Q1 closure
  **APPROVED** (finding 1 closed; conditions = this EOL + main-only push +
  no-LICENSE disclosure retained). Q2 closure **APPROVED** (F1 provenance note:
  kernel before-value rests on fixer in-session measurement, after-value
  artifact-backed and equal). Fresh whole-tree **APPROVED** conditional on
  this EOL landing (notes: Cargo license declaration vs missing texts =
  founder pick; SLOT_COUNT is kernel-scoped, Vm loader const separate).
  ≥1 APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **Naming thread open**: founder asked for Greco-Roman alternatives to
  "vl-stack" (shortlist: Vulcan, Prometheus, Atlas, Hephaestus, Daedalus, Faber,
  Opus, Minerva, Vesta, Machina, Tekton, Strata — top-ranked Vulcan/Prometheus/
  Atlas presented). No pick yet; repo/display rename only after founder chooses.
- **LICENSE**: Cargo.toml declares `MIT OR Apache-2.0`, no license texts in
  tree (GitHub will show no license). Founder pick: add canonical texts
  (needs copyright holder) or remove declaration.
- Concurrent `--update-golden` runs race on the shared golden output (content
  deterministic today); per-pid capture dirs accumulate under /var/tmp.
- K probe single configuration (1440×1000, dsf=1).
- Doc lag otherwise closed this session (NORTH-STAR stage current).

## Blockers

- None for code. Founder decisions owed: project name, LICENSE texts.

## Next actions (ordered; first is the next session kickoff)

1. **Alignment audit due**: counter is 9; at next session start the audit rule
   fires at ≥10 — if founder wants it a session early, say so. Compare active
   plans vs NORTH-STAR (now current), propose retire/re-prioritise, reset counter.
2. **Founder naming pick** (Greco-Roman shortlist above) → rename sweep:
   `gh repo rename` (redirects preserved) + display-name sweep (page wordmark,
   README titles, docs); internal crate names unchanged unless directed.
3. LICENSE pick (add MIT/Apache texts matching Cargo declaration, or drop it).
4. Founder-pick territory: capture residuals beyond fixed items, deferred
   hardening remainders.

## Uncommitted files

None at close except this session's commit contents; verified with
`git status --porcelain` after committing (then pushed; `origin/main` re-verified
by ls-remote at EOL). `Showcase/dist/` gitignored (0 tracked).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Published public + tag | `gh repo view` + `git ls-remote` (`publish-check.json`, `publish-lsremote.log`) | PUBLIC `ibraramin/vl-stack`, HEAD `c2b7b901…`, tag `a648f817…`; fix commit pushed main-only at EOL (re-verified ls-remote) |
| NORTH-STAR stage edit scoped | read file + git diff | Current stage only (`:24-28`); Goal/Non-goals/Metrics/Sign-off intact (`:6-59`) |
| Capture fixes + concurrency | `--check` + concurrent pair (`capture-conc1/2.log`, fix-gate gate 7) | PASS 26/26 both; golden diff empty |
| SLOT unify byte-identical | sha256 kernel before/after (`kernel-sha-after.log`) | `d78a7c45…` after = fixer-measured before; kernel-scoped (Vm SLOT_COUNT separate) |
| Disk write8/16 + test | `cargo test -p vdev` in gate (`fix-gate.log`) | vdev 42 passed incl. new custom-base test; workspace 574/0/2 |
| __memcpy harness closure | exec test + mutant (`memcpy-edge-test2.log`, `memcpy-mutant.log`) | PASS restored; mutant traps cause 5 mtval `0x00400000`, reverted clean |
| K probe no-clip | `k-probe.py`/`k-probe2.log` | backing col0 lit 92 vs screenshot col0 162 scaled (ratio highest at col0) — no clipping signature |
| Gate 9/9 + pins | task-gate (`fix-gate.log`) | `GATE PASSED (9 command(s))`; fetched 41,159,421/transcript `92d2be68…` unchanged; wasm 953,067 B `c6c43a8f…` (README pin updated) |
| Serving :8001 | curl (`serve-check-dated.log`) | all pages/wasm/app.js 200, LISTEN 0.0.0.0:8001 |
| JSON valid + counter | `publish-update.py` + json load | valid; counter 9; decisions 302 / open_risks 162 / next_actions 71 / artifacts 438 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Alignment audit + naming pick first** (counter 9; Greco-Roman shortlist above).
  Live site: http://127.0.0.1:8001/ (session server; re-serve via
  `bash Showcase/build.sh && python3 -m http.server -d Showcase/dist 8000`).
  Repo: https://github.com/ibraramin/vl-stack
- Do not: force-push ever, move tag `v0.1.0`, change frozen contracts (ABI/OS
  **v1.2**; next change = ADR + bump), edit NORTH-STAR beyond founder direction,
  widen `?app=` beyond `CANONICAL_APPS`, hand-edit `capture.golden`.
- Canonical values: fetched **41,159,421**, transcript `92d2be68…`, wasm
  **953,067 B** `c6c43a8f…`, workspace **574/0/2**, golden PASS; brag assets
  `74b8b018…/a691424e…/92c289c3…`.
- Evidence: `/var/tmp/opencode/publish-check.json`, `publish-lsremote.log`,
  `kernel-sha-after.log`, `serve-check-dated.log`, `k-probe*.log`,
  `memcpy-mutant.log`, `memcpy-edge-test2.log`, `fix-gate.log`,
  `publish-update.py`.
