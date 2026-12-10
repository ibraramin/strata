# Handoff — Post-v0.1.0 — Alignment audit 2026-12-11 (audit-first, K/P measurements)

> Regenerated at the END of the audit-first session from `state/handoff/TEMPLATE.md`. It
> supersedes the bare-pid wait handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `c1b8809` = wait_gen ADR-0004, then this session's audit commit). The `v0.1.0` tag is
> unchanged.

## Objective (what this session was asked to deliver)

Session start presented the two remaining founder-pick territories: (K) kernel gutter
(~1px x=0 clip, needs ADR/COLS + re-pins) and (P) P3 panel residuals (compile
re-entrancy guard, exact export-set assert, disk-OOB Node case, `copy_in` length cap).
Council was dispatched (`councillor-primary-a` = P/R1, `councillor-secondary-b` = K/R2;
synthesis = audit-first-then-P-default). The founder picked **audit-first, defer K-vs-P**,
GO'd the presented audit plan, then pre-approved autonomous proceed with the orchestrator's
recommendation while asleep. Deliverables: mandatory alignment audit (counter 9, due ≥10)
+ read-only K and P measurements + a re-pick packet. No implementation this session.

## Phase / status

- Phase: Alignment audit 2026-12-11 — **GREEN** (docs/state only; gate below; panel below).
- Commit: this audit commit (state + activeContext + CHANGELOG + this handoff only).
- Contracts touched: **none** (ABI/OS stay v1.2, MEMORY-MAP v1, NORTH-STAR untouched).
- Machine pins **unchanged**: fetched 41,165,547 / transcript `6a3463d8…` / FB FNV
  `0xf1dcfcf9a8c42be5` / disk 270 sectors / 8 files / wasm 951,497 B `e733ff58…` /
  capture golden `8943f256…` / workspace 572/0/2 (no code changed; capture check PASS).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Audit (counter 9 → reset 10 → 0 → EOL 1; last_alignment_audit 2026-12-11):** goal
  restated; phase reached = post-v0.1.0 hardening through wait_gen. All five north-star
  metrics met at v0.1.0 and still met — remaining territory is polish, not gap closure.
  Drift flags: NORTH-STAR still says S1 (founder-owned, flagged not edited); ROADMAP
  status accurate (S9 complete, cut list never applied); OS.md 80×30 accurate vs
  `COLS=80`. Stay retired: regalloc starvation, orphan reparenting. Stay
  accepted-as-documented: P4 #4/#7.
- **K measurement (guest route deprioritised further):** native guest frame has lit
  pixels at x=0 (18; rows 4–9, 20–27, 48–49, 60–61) — the guest FB is **not** clipped.
  The ~1px clip exists only under browser canvas fractional scaling (attribution rests
  on the earlier P0 crop analysis, not on this probe, which measures only the
  guest-unclipped half — R1 panel nitpick accepted). Spending an ADR +
  frozen-contract change + full re-pin set on a presentation artifact is
  disproportionate; an optional page-side integer-scale/inset probe is the R1
  alternative, only on founder call. This substantially meets council B's flip condition.
- **P measurement (cap now evidence-bounded):** legit `copy_in` maxima — kernel
  72,603 B (contract cap 512 KiB), disk 138,240 B (270 sectors; guest sector cap applies
  post-copy), compile source pre-capped 65,536 B before `copy_in`. **R1 closure
  correction:** these are *shipped* maxima, not contract maxima — the guest accepts
  VBFS disks up to `FS_MAX_SECTORS` = 0x100000 sectors (512 MiB) and the kernel
  contract allows 512 KiB, so a 1 MiB cap would cover shipped payloads (disk 7.4×
  headroom; kernel 2× its contract cap) but reject contract-valid larger disks
  (a valid 2 MiB packed disk boots today). The cap must be chosen against contract
  bounds, per-site, or documented as a deliberate new shipped-image limit.
- **Recommendation for next session:** founder re-pick with this evidence; default = P
  (R1, wasm-only re-pin); K-guest only if founder re-elevates despite the measurement,
  or a page-side scaling probe bundled into P if approved.

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R2 **APPROVED**, Q1 **APPROVED**; R1 **CHANGES_REQUESTED** (1 major:
  `copy_in` envelope overstated shipped maxima as contract maxima; + nitpicks on
  scaling attribution, counter convention, headroom wording) and Q2
  **CHANGES_REQUESTED** (evidence-only: panel outcomes unrecorded, `audit-gate.log`
  missing from artifacts, kernel size unlogged). Zero unresolved after closure below.
- **Closure:** envelope restated vs contract bounds in handoff/state/activeContext/
  CHANGELOG; scaling attribution softened to P0 crops; headroom wording fixed
  (kernel 2× contract cap / 14× measured); sizes persisted to
  `/var/tmp/opencode/audit-payloads.log`; `audit-gate.log` added to artifacts;
  R2's shell-unavailable items direct-verified by orchestrator (diff = 4 docs/state
  files, specs/NORTH-STAR untouched, dist tracked 0, tag `a648f81…`, wasm 951,497 B).
- **Closure re-runs + fresh:** R1 **APPROVED** (envelope closed; CHANGELOG scaling
  caveat added), Q2 **APPROVED** (evidence chain closed; final gate log registered),
  fresh whole-tree confirmation **APPROVED**. ≥1 APPROVE per family, zero unresolved
  blocking findings. Final DoD gate on the closure tree: PASS 2/2
  (`/var/tmp/opencode/audit-gate2.log`).

## Open risks / known debt

- **K-vs-P re-pick pending founder** (next fresh session; audit recommends P).
- `copy_in` cap threshold unchosen (bounded by measurement, see above); compile
  re-entrancy race, subset export asserts, missing disk-OOB Node case remain open
  until P lands.
- Doc lag unchanged: NORTH-STAR says S1; `OS.md` enumerates the v0.1.0 seven-file
  image without `/edit`; `OS/README.md` stage table historical. No `LICENSE` in-tree.
- Capture-gate residuals unchanged (diff labels are data-line ordinals; golden modes
  mkdir `titleDir`; trailing-whitespace strip; duplicate dump names would collapse).

## Blockers

- None. Founder action only if desired: edit NORTH-STAR "Current stage" (founder-owned).

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **founder re-pick K vs P** with this audit as evidence
   (default P). Alignment counter now 1 (next audit ≥10, last 2026-12-11).
2. Demo: `docs/DEMO.md`; build `bash OS/build.sh && bash Showcase/build.sh`; gate
   includes `node Showcase/test/capture.mjs --check` (Node + dist only).

## Uncommitted files

None at close — this session's commit contains the audit docs/state set; verified with
`git status --porcelain` after committing. `Showcase/dist/` remains gitignored.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| K clip is presentation-only (guest FB unclipped) | `./target/debug/vrun run build/kernel.vbin --disk build/disk.img --keys 'help\nexit\n' --frame-out /var/tmp/opencode/audit-k-native.png` + PIL probe `/var/tmp/opencode/audit-k-probe.log` | Native 640×480 frame: x=0 lit=18 (rows 4–9, 20–27, 48–49, 60–61), x=1..6 lit 34/30/22/22/30/10, x=7 lit=0, x=632..639 lit=0 (boot-only frame; 10M-step budget exhausted after boot lines) |
| P shipped maxima measured | `stat -c '%s %n' build/kernel.vbin build/disk.img Showcase/dist/vshow.wasm` → `/var/tmp/opencode/audit-payloads.log` (+ `MAX_SOURCE_BYTES` at `Showcase/vshow/src/compile.rs:42`, pre-copy check `:289`; `checked_range` at `Showcase/vshow/src/lib.rs:257`; guest `FS_MAX_SECTORS` at `OS/kernel/fs.vl:26`) | kernel 72,603 B; disk 138,240 B (270 sectors); wasm 951,497 B; source cap 65,536 B — shipped maxima only; contract maxima higher (disk 512 MiB sectors), cap choice deferred (R1 closure) |
| Audit-session DoD gate | `bash scripts/gates/task-gate.sh "git diff --check" "node Showcase/test/capture.mjs --check"` | PASS 2/2 exit 0 on final tree (`/var/tmp/opencode/audit-gate2.log`; round-1 run `/var/tmp/opencode/audit-gate.log` also PASS) |
| Zero code/pin/contract drift | `git status --porcelain` (pre-commit) + `git diff --stat` + `sha256sum Showcase/dist/vshow.wasm` | docs/state files only; wasm sha prefix `e733ff58…` unchanged; no `docs/specs/`, code, or pin files touched |
| JSON state valid + counter reset | `python3 -c json.load(state/session-state.json)` (in `/var/tmp/opencode/audit-update.py` run + comma fix) | valid; `sessions_since_alignment_audit=1`, `last_alignment_audit=2026-12-11`; decisions 278 / open_risks 151 / next_actions 56 / artifacts 415 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder re-pick next** (counter 1): K vs P with audit evidence above; default P.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.2** — next change
  needs a new ADR + bump), edit `docs/NORTH-STAR.md` (founder-owned), commit
  `Showcase/dist/`, raise `MAX_STEPS`, or claim editor persistence / in-V-OS compiling.
- Canonical values (unchanged): fetched **41,165,547** (steps 41,165,580); transcript
  `6a3463d8…` / FNV `0x3c1e22b53ea71c98`; FB FNV `0xf1dcfcf9a8c42be5`; disk 270/8;
  wasm **951,497 B** (`e733ff58…`); workspace **572/0/2**; golden `8943f256…`.
- Evidence this session: `/var/tmp/opencode/audit-k-probe.log`,
  `/var/tmp/opencode/audit-k-native.png`, `/var/tmp/opencode/audit-gate.log`,
  `/var/tmp/opencode/audit-gate2.log`, `/var/tmp/opencode/audit-payloads.log`,
  `/var/tmp/opencode/audit-update.py`.
