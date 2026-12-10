# Handoff — Post-v0.1.0 — Bare-pid wait ADR-0004 (wait_gen/pid_gen)

> Regenerated at the END of the bare-pid wait session from `state/handoff/TEMPLATE.md`. It
> supersedes the P3-hardening handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `ea0a6d7` = P1,
> `f7f2db7` = audit+P2, `4911c69` = P3, `12568d2` = P4, `7e50af1` = P5, `f2b1c94` = capture gate,
> `9b6c015` = P4-residuals switch-away, `4a5c051` = P4 #6+#8, `624c913` = P3 hardening, then this
> session's wait_gen commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Session start presented the remaining founder-pick territory after P3 hardening landed:
(1) bare-pid wait ADR, (2) kernel gutter, (3) P3 panel residuals. The founder picked
**1** ("1 Go"); the orchestrator scoped it via 3 parallel explorer lanes + `@oracle`
devil's-advocate, presented options A (append syscalls 21/22) / B (redefine syscall 9) /
C (document-only), and the founder chose **A**. Explicit scope: ADR-0004 + ABI/OS v1.1→v1.2,
syscall 9 semantics unchanged, shell migrates only spawn-then-wait, new same-parent test,
poll probe unknown 21→23, re-pins only for measured drift.

## Phase / status

- Phase: Bare-pid wait ADR-0004 — **GREEN** (gate 9/9 on the final tree; vision PASS;
  panel R1/R2/Q1/Q2 APPROVED + R1/R2 closure re-runs APPROVED + fresh confirmation
  APPROVED, zero blocking — see Panel outcomes).
- Commit: this wait_gen commit (kernel/libv/shell + ADR/specs + tests + pins + EOL set).
- Contracts touched: **ADR-0004** — ABI/OS v1.1 → **v1.2** additive (syscalls 21 `wait_gen`,
  22 `pid_gen`; no new error code, `-7` reused; MEMORY-MAP still v1).
- Machine now (**changed by design**, founder-Option-A plan): fetched **41,165,547**
  (steps 41,165,580; was 40,937,767, +227,780), transcript sha256 `6a3463d8…` /
  FNV `0x3c1e22b53ea71c98`, framebuffer FNV `0xf1dcfcf9a8c42be5`, disk **270 sectors /
  8 files**; workspace **572/0/2**; wasm **951,497 B** sha256 `e733ff58…`;
  `capture.golden` re-pinned (9/26 lines, sha256 `8943f256…`) and PASS.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Oracle challenge accepted:** `@oracle` argued document-only was strongest (the frozen
  ABI never promised incarnation identity; no shipped app can hit the ABA). The founder
  had already picked the ADR route, so the least-bad enforceable shape was chosen.
  Oracle's spawn-`a1` discovery was corrected: V-lang `syscall()` returns only `a0` to
  libv (`docs/specs/LANGUAGE.md:144`), so generation discovery is a `pid_gen` query
  syscall instead — stable while the holder is alive/unreaped (only its parent reaps it).
- **Design:** syscall 21 `wait_gen(pid, gen)` — gen < 1, mismatch, FREE, or non-child →
  `-7 ECHILD` immediately, never blocks; exact match runs the identical
  parent/parent-gen/recorded/reap-or-block flow as `sys_wait` (blocked frames re-execute
  the ECALL on wake, rechecking gen). Syscall 22 `pid_gen(pid)` — holder generation > 0
  or `-7`. Syscall 9 unchanged, documented as binding the current holder implicitly.
  `sched.vl` untouched (existing `PID_GEN` accessors sufficed).
- **Rejected:** redefine syscall 9 `a1` (ADR-0003 precedent + garbage-`a1` skew),
  spawn-`a1` (invisible to libv), packed spawn return (breaks pid ≥ 1/getpid symmetry),
  `ps` extension (breaks the frozen 32-byte record), `spawn_gen` buffer syscall and
  document-only (recorded in ADR-0004).
- **Shell:** only `run_app` migrated (`sys_pid_gen` right after spawn/join, then
  `sys_wait_gen`); the ps-scan `reap_stale` path stays on legacy `sys_wait` (a sampled
  zombie cannot recycle before the shell reaps it; no spawn intervenes). Output strings
  unchanged; the only intended text changes are the boot line (`syscalls: 0-22`) and
  `ls` app sizes from libv growth.
- **Test strengthening (R1 closure):** sleeping fixtures (`genchild7` 20 ticks,
  `genchild9` 40 ticks before their markers) make the blocked path and the
  never-blocks ordering deterministic (MTIME is instruction-derived: 40 ticks =
  2,000,000 instructions vs a <100k-instruction parent path). The fixture captures
  statuses before printing so labels never interleave with child markers mid-block.
  Assertions: `first=7`, `same=1` (pid reuse premise), `stale=-7`, `badgen=-7`,
  `current=9`, `free=-7`, ordering stale < marker < current.
- **Alignment:** counter 8 → 9 at this EOL (last audit 2026-12-10, next due ≥10).
  The change serves north-star metrics 2/5 (an in-machine OS contract made exact without
  faking) — no scope drift, no non-goal breach. `docs/NORTH-STAR.md` still says S1
  (founder-owned lag, flagged, untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1/R2/Q1/Q2 **APPROVED**, zero blocking. Non-blocking residuals:
  R1 (never-blocks not transcript-proven with an instant-exit child; blocked path not
  deterministic; `gen<1`/`pid_gen`-free branches uncovered; no `pid2==pid` assertion);
  R2 (stale current-facing pins in `README.md`/`docs/DEMO.md`/`OS/README.md`/
  `OS/kernel/README.md`, OS.md blocking-list nit, ADR `i32` wording, forbidden-scope
  machine checks requested); Q1 (OS/README disk line stale).
- **Closure:** fixture strengthening + all doc-sync fixes + machine checks
  (`MEMORY-MAP`/`NORTH-STAR` diff exit 0, dist tracked 0, tag `a648f817…`).
  **R1 re-run APPROVED** (all four notes closed; determinism verified structurally),
  **R2 re-run APPROVED**, **fresh whole-tree confirmation APPROVED**. At least one
  APPROVE per family, zero unresolved blocking findings.

## Open risks / known debt

- **Next territory (founder pick only):** kernel gutter (~1px x=0 clip — needs
  ADR/`COLS` decision + drift gate + framebuffer/capture/brag-asset re-pin); P3 panel
  residuals (compile-click re-entrancy guard, exact export-set assert, disk-OOB Node
  case, `copy_in` length cap beyond bounds). Accepted-as-documented unchanged:
  P4 #4 by-design modified-edit discard; #7 meter 99% at exhaustion. Retired at the
  2026-12-10 audit (revisit only on observed failure): regalloc starvation tuning,
  orphan-zombie reparenting.
- **Wait_gen nitpicks (panel-recorded, non-blocking):** the `gen < 1` clause is
  redundant given exact-equality plus the holder-gen ≥ 1 invariant (no mutation can
  isolate it — mutant2 removing equality leaves `badgen=-7` intact via equality);
  out-of-range pid in `wait_gen` does not clear `WAIT_TARGET_GEN` (mirrors `sys_wait`;
  unreachable for a blocked re-executing frame; sched accessors guard pid 0);
  `SLOT_COUNT` vs `MAX_PROCS` bounds coincide at 8 today; `pid_gen` surfaces u32
  generations as `i32` (bound impractical, ADR-0004).
- **Placeholder literals (unchanged):** `index.html` and the app.js fallback still write
  `400,000,000` before the module loads (documented placeholders, repainted from
  `vshow_max_steps`); `screenshot.py` keeps the literal denominator as drift detector.
- **Capture-gate residuals (unchanged):** diff labels are data-line ordinals; golden
  modes still mkdir `titleDir` and wipe the shared `p5-frames` dir; trailing-whitespace
  strip; duplicate dump names would collapse (none exist).
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates the
  v0.1.0 seven-file image without `/edit`; NORTH-STAR still says S1; `OS/README.md`
  stage table is historical. No `LICENSE` exists in-tree (founder-owned choice).

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **founder pick only** — remaining territory:
   kernel gutter, P3 panel residuals (alignment counter now 9, next audit at ≥10).
2. Demo: `docs/DEMO.md` (leads with the GIF/MP4 fallbacks); build
   `bash OS/build.sh && bash Showcase/build.sh`; gate includes
   `node Showcase/test/capture.mjs --check` (Node + dist only; no ffmpeg);
   regenerate brag assets any time with `node Showcase/test/capture.mjs`
   (dist + ffmpeg + DejaVu font) — note brag assets predate this session's guest
   changes and would re-pin on regeneration.

## Uncommitted files

None at close — this session's commit contains the wait_gen change + EOL set; verified
with `git status --porcelain` after committing. `Showcase/dist/` remains
gitignored/untracked (0 tracked files).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full gate on final tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash OS/build.sh" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check"` | GATE PASSED 9/9 exit 0 (`waitgen-gate3.log`); workspace 572/0/2; capture `[golden] PASS — 26 dumped frame hashes match`; compile-panel `halted (exit 0) · 1192 instructions` |
| Exact-gen check is load-bearing | temporary `gen != sched_pid_gen(pid)` → `gen != gen` in `sys_wait_gen` → `cargo test -p vrun --test smoke wait_same_parent_stale_generation_cannot_reap -- --exact --nocapture` | exit 101, `stale=9` (both fixture generations: `waitgen-mutant.log`, `waitgen-mutant2.log`); restores byte-identical (`cmp` clean); strengthened test passes twice (`waitgen-test3.log`, `waitgen-test4.log`) |
| Stale/current/blocked semantics | same test (sleeping `genchild7`/`genchild9` fixtures) | `first=7` (blocked reap), `same=1`, `stale=-7` + `badgen=-7` while child alive with ordering stale < `genchild9 running` marker < `current=9`, `free=-7`; legacy `wait_pid_reuse_cannot_collect_stale_child` + poll probe (`sys23=-4`) still pass |
| Capture re-pin is measured | run1 gate `capture.mjs --check` FAIL → `node Showcase/test/capture.mjs --update-golden` → `--check` | run1 FAIL (`waitgen-gate.log`), regeneration exit 0 (`waitgen-capture-update.log`), golden diff exactly 9/26 lines (boot-2..ls boot text/sizes; plasma tick-phase; paint/snake stable), PASS in gate3 |
| New pins accurate + consistent | smoke parity lines in gate3 log; `sha256sum Showcase/dist/vshow.wasm Showcase/test/capture.golden` | fetched 41,165,547 / steps 41,165,580; transcript `6a3463d880de0e02f308a9e693c14225419972336f6fc049608c67eb225fc331` (FNV `0x3c1e22b53ea71c98`); FB FNV `0xf1dcfcf9a8c42be5`; disk 270/8; wasm 951,497 B `e733ff58…`; golden `8943f256…` — native, wasm, README pins agree |
| Scope/tag/contract integrity | `git diff --exit-code --quiet -- docs/specs/MEMORY-MAP.md docs/NORTH-STAR.md`; `git ls-files Showcase/dist`; `git rev-parse v0.1.0` | exit 0 (frozen files untouched); dist tracked 0; tag `a648f817…` unmoved; diff = wait_gen set only (ABI/OS bumped solely via ADR-0004; syscalls 0–20 unchanged; `MAX_STEPS` untouched) |
| Screenshot gate | `python3 Showcase/test/screenshot.py` capture `/var/tmp/opencode/shots/s8-web.png` | **@vision PASS** — "`syscalls: 0-22 (vbfs + gpu)` is clearly readable in both the canvas and the right-hand UART Terminal panel", `v-os>` prompt present, layout intact, "No defect beyond the known slight left-edge glyph clipping at `x=0`"; inspected capture sha256 `ec9d9f23…` (gate1 bytes; gate3 recapture `6bb70248…`, timing-dependent, wasm identical); full verdict in `/var/tmp/opencode/shots/waitgen-vision.txt` |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (alignment counter now 9, next audit at ≥10):
  remaining territory is the founder-gated list in Open risks.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.2**, syscalls
  0–22 — next change needs a new ADR + bump), edit `docs/NORTH-STAR.md` (founder-owned),
  commit `Showcase/dist/`, raise `MAX_STEPS`, or claim editor persistence / in-V-OS
  compiling. The compile panel remains host-side Rust→wasm in a **halt-mode** session.
  The machine export surface is **thirteen** (`vshow_max_steps` included), compile
  surface **nine**; keep current-facing counts in sync.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve
  `python3 -m http.server -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
  Capture gate: `node Showcase/test/capture.mjs --check` (no ffmpeg);
  brag-assets regen: `node Showcase/test/capture.mjs` (dist + ffmpeg + DejaVu);
  intentional golden re-pin: `node Showcase/test/capture.mjs --update-golden`
  (review the golden diff like a re-pin).
- Canonical values: fetched **41,165,547** (steps 41,165,580); transcript
  `6a3463d8…` / FNV `0x3c1e22b53ea71c98`; framebuffer FNV `0xf1dcfcf9a8c42be5`;
  disk 270 sectors / 8 files; wasm **951,497 B** (`e733ff58…`); workspace **572/0/2**;
  `capture.golden` sha256 `8943f256…`.
- Evidence this session: `/var/tmp/opencode/waitgen-gate3.log` (final 9/9),
  `/var/tmp/opencode/waitgen-gate.log` (run1 capture FAIL pre-re-pin),
  `/var/tmp/opencode/waitgen-capture-update.log`,
  `/var/tmp/opencode/waitgen-mutant{,2}.log`,
  `/var/tmp/opencode/waitgen-test{3,4}.log`,
  `/var/tmp/opencode/shots/waitgen-vision.txt`,
  `/var/tmp/opencode/shots/s8-web.png` (timing-dependent sha).
