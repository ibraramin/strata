# Handoff — Post-v0.1.0 — Founder-pick #5 (capture gate golden)

> Regenerated at the END of the founder-pick #5 session from `state/handoff/TEMPLATE.md`. It
> supersedes the P5 handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `ea0a6d7` = P1, `f7f2db7` = audit+P2, `4911c69` = P3, `12568d2` = P4, `7e50af1` = P5,
> then this session's capture-gate commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder-pick territory after Showcase P2–P5: (1) P3 alloc-export hardening
(founder-gated); (2) P4 residuals; (3) bare-pid wait ADR; (4) kernel gutter;
(5) `capture.mjs` not gate-wired (R1 golden-`[dump]` suggestion). Founder delegated
the choice — "Pick whatever works best" — and then GO'd the presented plan for #5:
add `--check`/`--update-golden` modes to `Showcase/test/capture.mjs` comparing the
ordered dumped-frame hashes against a committed golden, regenerate via
`--update-golden`, return before any ffmpeg/assets work, document the canonical
gate command in `Showcase/README.md`. Contracts: **none touched**;
`docs/NORTH-STAR.md` untouched; tag unmoved; `Showcase/dist/` not committed;
`MAX_STEPS` unchanged.

## Phase / status

- Phase: Founder-pick #5 — **GREEN** (capture gate-wired; rerun determinism measured;
  negatives exit-captured; final gate 9/9 on the final tree; panel round 1 +
  closure + fresh confirmation APPROVED, zero blocking).
- Commit: this capture-gate commit (capture.mjs modes + capture.golden +
  Showcase README docs + EOL files).
- Machine now: **unchanged by this session** — fetched **40,937,767**
  (steps 40,937,800), transcript sha256 `7c9f140c…` / FNV `0xa4906126db4382c4`,
  framebuffer FNV `0x7c3286993036d665`, disk **265 sectors / 8 files**;
  wasm **944,356 B** sha256 `ae417b1b…`; workspace **570/0/2**.
- Golden: `Showcase/test/capture.golden` sha256
  `af9462104e1cc90348303897fc310406cbd0adcbe851b877655b42e5499b9da8` (26 dumps).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Pick rationale (founder-delegated choice):** #5 closes the known P5 silent-
  regression hole (a holds/settle regression in `capture.mjs` would previously be
  caught only by re-inspecting assets) at zero shipped-code risk. Rejected for this
  session: #1 founder-gated security redesign of the JS/wasm scratch protocol;
  #2 P4 bundle (unrelated fail-safes + cap-literal dedup forcing a wasm re-hash for
  dormant risk, `MAX_STEPS` frozen); #3 ADR-gated bare-pid wait; #4 kernel gutter
  (highest visible impact, but framebuffer drift needs its own founder drift gate).
- **Golden design:** `--check` runs the identical deterministic drive, then compares
  the ordered `dumped` name→FNV-1a32 sequence (hash over raw RGBA guest bytes, not
  PNG bytes) against `capture.golden`; mismatch prints a per-line expected/actual
  diff and exits 1; `--update-golden` rewrites the golden intentionally. Both modes
  return after `[done]` and **before** any ffmpeg/title-card/GIF/MP4/poster work;
  `docs/assets` is only `mkdir`'d in regen mode, so golden modes never write it.
  Unknown/conflicting argv exits 2 with usage; missing golden throws before the
  frames wipe. Default no-arg regen path is behaviorally unchanged (mode-guarded).
- **Determinism measured (closes the P5 argued-not-measured residual):**
  `--update-golden` + `--check` ×3 produced byte-identical drives
  (`steppedSlicesTotal=77,170,000`, `instr_count=77,058,208`), including plasma1
  `0x5b3313d7` / plasma2 `0x16b47f54` / plasma3 `0x413dc7a2` — the MTIME-phase
  plasma hashes are rerun-stable under the fixed capture script, so the full
  26-dump golden (no subsetting) is sound. Evidence: `capture5-{update,check1,
  check2,check3}.log`, `capture6-check-final.log`, gate 6 in `capture6-gate.log`.
- **Negatives (orchestrator-run, exit codes captured in-log):** hash-flip tamper
  (`capture6-negative-hash.log`, diff + `exit=1`), deleted golden data line
  (`capture6-negative-delete.log`, shift + `+ extra` diff + `exit=1` — also closes
  R1's missing/extra-branch suggestion), missing golden
  (`capture6-missing-golden.log`, `exit=1`), bogus/conflicting args
  (`capture5-argv-proof.log`, both exit 2). Every tamper restored from the
  pre-tamper backup: sha256 + `cmp` identical (`capture6-restore.log`,
  corroborated by `capture5-restore-proof.log`), final `--check` PASS exit 0.
- **Closure round:** R2 nitpick fixes (README tree gains the `capture.golden` line;
  header reworded to "Node stdlib only; no npm deps" — both comment/docs-only, drive
  hashes unchanged), final gate re-run 9/9 on the closure tree
  (`capture6-gate.log`). Recorded nitpicks accepted: diff labels are data-line
  ordinals, not golden file lines (missing/extra lines carry no index); golden
  modes still `mkdirSync(titleDir)` (harmless empty dir) and wipe/repopulate the
  shared `p5-frames` dir (a concurrent regen/check would clobber its PNGs in
  flight — in-memory hashes unaffected); `readGoldenLines` strips only trailing
  whitespace; duplicate dump names would collapse in the `dumped` Map (none
  exist); README tree column spacing one char off; Node ≥18 (capture) vs ≥20
  (smoke) docs wording.
- **Alignment:** counter 4 → 5 at this EOL (last audit 2026-12-10, next due ≥10).
  The capture gate serves north-star metrics 4/5 (exhibit evidence cannot silently
  regress; nothing-faked — the gate pins the actual guest frames) — no scope drift,
  no non-goal breach. `docs/NORTH-STAR.md` still says S1 (founder-owned lag,
  flagged, untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 APPROVED, R2 APPROVED, Q1 APPROVED, Q2 CHANGES_REQUESTED
  (evidence-only: tamper exit code and restore sha/cmp were prose-only claims).
  Zero blocking findings in any lane. (The first dispatch failed on an expired
  provider key caused by a model override on the launch; relaunched with agent
  presets — recorded, produced no verdicts.)
- **Closure round:** exit-captured negatives + restore-proof logs (above) and the
  two R2 nitpick fixes. Re-reviews: **R2 APPROVED, Q2 APPROVED** (every round-1
  gap mapped to an artifact), **fresh whole-tree confirmation APPROVED**. Final
  gate re-run after closure edits: 9/9 (`capture6-gate.log`).

## Open risks / known debt

- **Next territory (founder pick only):** P3 alloc-export hardening (founder-gated:
  JS scratch-write/sbrk assumption; `copy_in` trusts JS ptr/len; `panic=abort` on
  hostile compiler input traps the shared instance), P4 residuals (fail-safe
  switch-away timeouts incl. manual-terminal `run edit`, stale-`foregroundApp`,
  edit dump-wait/quit-confirm transients, button switch-away discard via pre-sent
  `y`, pre-existing Phase-C backspace-echo race — constructed, not reproduced;
  `SESSION_CAP` app.js + screenshot 400,000,000 literals duplicating `MAX_STEPS`;
  meter reads 99% at step-budget exhaustion, documented; cosmetic `lib.rs:32`
  wording — forces wasm re-hash), bare-pid wait ADR (same-incarnation waits remain
  API-inherent after wait-gen), kernel gutter (~1px x=0 clip, visible in asset
  frames, page-mitigated). Regalloc starvation tuning + orphan-zombie reparenting
  retired at the 2026-12-10 audit (recorded risks only, revisit on observed
  failure).
- **Capture-gate residuals (panel-noted, non-blocking):** diff labels use data-line
  ordinals (not file lines; missing/extra entries unindexed); golden modes still
  create `titleDir` and wipe the shared `p5-frames` directory (concurrent
  check/regen would clobber in-flight PNGs; basename wipe guard unchanged);
  `readGoldenLines` strips only trailing whitespace (golden is machine-generated);
  a repeated dump name would silently collapse in the `dumped` Map (none exist);
  README tree spacing one char off; full default regen was not re-run this session
  (mode-guarded by inspection + R1/R3 review; the encode path is untouched) —
  golden regeneration after any intentional capture-script/wasm change is via
  `--update-golden` and must be reviewed like a re-pin.
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates the
  v0.1.0 seven-file image without `/edit`; NORTH-STAR still says S1. Neither
  touched (frozen / founder-owned). No `LICENSE` exists in-tree (founder-owned
  choice, flagged in P5 research, not picked here).

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **founder pick only** — remaining territory: P3
   alloc-export hardening (founder-gated), P4 residuals, bare-pid wait ADR,
   kernel gutter (alignment counter now 5, next audit at ≥10).
2. Demo: `docs/DEMO.md` (leads with the GIF/MP4 fallbacks); build
   `bash OS/build.sh && bash Showcase/build.sh`; gate includes
   `node Showcase/test/capture.mjs --check` (Node + dist only; no ffmpeg);
   regenerate brag assets any time with `node Showcase/test/capture.mjs`
   (dist + ffmpeg + DejaVu font).

## Uncommitted files

None at close — this session's commit contains the capture golden modes +
`capture.golden` + Showcase/README docs + EOL set; verified with
`git status --porcelain` after committing. `Showcase/dist/` remains
gitignored/untracked (0 tracked files); capture frames live in
`/var/tmp/opencode/p5-frames` (wiped per run, basename-guarded).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full gate on final (closure) tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check" "git diff --exit-code --quiet -- docs/specs docs/NORTH-STAR.md"` | GATE PASSED 9/9, exit 0 (`capture6-gate.log`); 32 test-result lines, 2 ignored (workspace 570/0/2); gate 6 `[golden] PASS — 26 dumped frame hashes match` |
| Golden rerun-determinism (incl. plasma) | `node Showcase/test/capture.mjs --update-golden`, then `--check` ×3 | All PASS; 3 drives byte-identical (stepped 77,170,000, instr 77,058,208); plasma `0x5b3313d7/0x16b47f54/0x413dc7a2` stable (`capture5-{update,check1,check2,check3}.log`) |
| Negatives fail loudly with captured exits | hash-flip / delete-line / missing-golden / `--bogus` / `--check --update-golden` | exit 1 + per-line diff ×3 (`capture6-negative-{hash,delete}.log`, `capture6-missing-golden.log`); bogus/conflict exit 2 (`capture5-argv-proof.log`) |
| Restore byte-identical after tamper proofs | `sha256sum` + `cmp` golden vs pre-tamper backup | Both `af9462104e1cc90348303897fc310406cbd0adcbe851b877655b42e5499b9da8`, `cmp: identical` (`capture6-restore.log`, `capture5-restore-proof.log`); final `--check` PASS exit 0 (`capture6-check-final.log`) |
| Scope/tag/contract integrity | `git status --porcelain`, gate 8+9, `git diff --stat` | Only `Showcase/test/capture.mjs`, `Showcase/test/capture.golden` (new), `Showcase/README.md`; specs/NORTH-STAR diff empty; tag `a648f817…` unmoved; `MAX_STEPS` still 400,000,000; no `docs/assets`, Rust, OS, or wasm change |
| Screenshot gate | N/A — no visual/page/asset change this session | Frame evidence is the pinned 26 guest-FB hashes + `--check` PASS; `screenshot.py` PASS as gate 7 regression on the unchanged page |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (alignment counter now 5, next audit at ≥10):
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
- Evidence this session: `/var/tmp/opencode/capture5-{build,update,check1,check2,
  check3,negative,bogus,conflict}.log`, `capture5-{gate,argv-proof,restore-proof}.log`,
  `capture6-{gate,check-final,negative-hash,negative-delete,missing-golden,restore}.log`.
