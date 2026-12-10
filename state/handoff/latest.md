# Handoff — Post-v0.1.0 — P3 alloc-export hardening

> Regenerated at the END of the P3-hardening session from `state/handoff/TEMPLATE.md`. It
> supersedes the P4-residuals #6+#8 handoff as the current entry point; earlier records
> are preserved in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `ea0a6d7` = P1, `f7f2db7` = audit+P2, `4911c69` = P3, `12568d2` = P4, `7e50af1` = P5,
> `f2b1c94` = capture gate, `9b6c015` = P4-residuals switch-away, `4a5c051` = P4 #6+#8,
> then this session's P3-hardening commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Session start presented the remaining founder-pick territory after P4 #6+#8 landed:
(1) P3 alloc-export hardening (founder-gated: JS scratch/sbrk, `copy_in` ptr/len,
`panic=abort` shared-instance isolation — second instance vs unwind open);
(2) bare-pid wait ADR; (3) kernel gutter. The founder delegated — "Whatever you
think is best" — and the orchestrator picked **#1 P3** (the only item with a live
failure mode), scoped it via 3 parallel explorer lanes, presented a plan
(second compile-only instance + Rust bounds validation; unwind and alloc-export
alternatives rejected with reasons), and the founder GO'd it. Explicit exclusions:
JS scratch protocol retained (no alloc export this slice), no new exports,
no Cargo profile change, contracts/tag/`MAX_STEPS` untouched.

## Phase / status

- Phase: P3 hardening — **GREEN** (gate 9/9 on the final tree; vision PASS;
  panel round 1 R1/R2/Q1 APPROVED + Q2 evidence-closure APPROVED + fresh
  confirmation APPROVED, zero blocking — see Panel outcomes).
- Commit: this P3-hardening commit (6 Showcase files + EOL set).
- Machine now: guest **unchanged** — fetched **40,937,767** (steps 40,937,800),
  transcript sha256 `7c9f140c…` / FNV `0xa4906126db4382c4`, framebuffer FNV
  `0x7c3286993036d665`, disk **265 sectors / 8 files**; workspace **571/0/2**;
  `capture.golden` sha256 `af946210…` unchanged and PASS.
- Wasm **changed by design** (the GO'd re-pin): **945,681 B** sha256
  `812e6963…` (was 944,402 B `c8918f1c…` — validation + instance plumbing).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Pick rationale:** #2 rejected — ADR + generation crossing the ABI for a harm
  no shipped app can hit. #3 rejected — largest blast radius (ADR/`COLS`
  decision + framebuffer/capture/brag-asset re-pin) for a ~1px cosmetic clip.
  #1 chosen: a compile-path panic or bad JS pointer could kill/corrupt the
  shared machine instance — the only live failure mode in the territory.
- **Isolation decision:** second wasm instance (compile-only, lazily spawned
  from the retained boot `Module`) over `panic=unwind`+`catch_unwind` (wasm32
  unwind limited; size cost the profile comment at `Cargo.toml:27-29`
  explicitly avoided; poisoned-state risk after mid-mutation panic) and over
  JS-validation-only (cannot replicate sema/backend panic paths). State was
  already per-instance (thread-locals `lib.rs:83-88`, `compile.rs:65-76`;
  compile builds its own local `Machine`), so containment is structural.
- **Implementation:** `Showcase/vshow/src/lib.rs` — `checked_range` (len 0
  preserves existing empty behaviour; non-zero rejects null ptr, u32-domain
  `ptr+len` overflow, end beyond linear memory; `end == mem_len` accepted),
  `linear_mem_len()` via `memory_size(0)` on wasm32 and fail-closed 0 on host
  (verified: no host caller passes a real non-zero raw pointer), `copy_in`
  returns `Option`; `vshow_create` None → session cleared, diag, `-1`; host
  unit test `checked_range_validates_bounds`. `compile.rs` — `vcompile_run`
  None → status 7 + diag (64 KiB cap order unchanged). `app.js` — boot retains
  `result.module`; `ensureCompileInstance()` lazily instantiates a separate
  compile-only instance (never `vshow_create`); scratch grow/copy and all
  `vcompile_*` reads target it; catch discards it for clean respawn.
  **Orchestrator fix during mutation probe:** `WebAssembly.instantiate(Module)`
  resolves to the Instance itself — the fixer's `{instance}` destructure gave
  `undefined`, which would have left the in-browser compile panel dead (Node
  smokes cannot catch `app.js`); fixed at `app.js:709-711` with comment.
  Tests: `compile-smoke.mjs` OOB/overflow/null → 7 + recovery run;
  `smoke.mjs` bad kernel image → -1 + recovery on a fresh instance; README
  re-pin + validation/isolation prose (export counts unchanged: 13 + 9).
- **Mutation evidence (both directions):** A) `checked_range` temporarily
  bypassed → `RuntimeError: memory access out of bounds` in build smoke,
  `compile-smoke.mjs`, `smoke.mjs` (exits 1/1/1); restored, rebuild reproduced
  `812e6963…` exactly. B) forced compile panic (`PANIC_MUTANT` →
  `panic!`) → live page diag `unreachable`, machine Reset+Boot+help OK after
  the panic, compile respawn `halted (exit 0) · 1192` with `fib(10)=55`
  (probe2 recorded the instantiate-shape failure before the fix; probe3 PASS
  after); restored, sha reproduced exactly again.
- **Alignment:** counter 7 → 8 at this EOL (last audit 2026-12-10, next due ≥10).
  The change serves north-star metrics 1/4/5 (the exhibit cannot be killed by
  a compile-panel panic or a bad pointer) — no scope drift, no non-goal breach.
  `docs/NORTH-STAR.md` still says S1 (founder-owned lag, flagged, untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 APPROVED, R2 APPROVE (wording as returned), Q1 APPROVED,
  Q2 CHANGES_REQUESTED evidence-only — stale Dec-session `p3-vision.txt` /
  `p3-evidence.log` artifacts (name collision with the Dec-10 P3 session)
  plus unpersisted sha/exit codes. Non-blocking notes recorded below.
- **Closure:** command-generated `p3hard-evidence.log` (wasm sha/size, PNG
  sha verified vs gate line, workspace 571/0/2 summed from gate log, mutant
  exits, probe texts) + `shots/p3hard-vision.txt` tied to the current PNG.
  **Q2 closure re-review APPROVED** (both blocking items resolved) + **fresh
  whole-tree confirmation APPROVED** (its one doc nit — README "instantiates
  the module once" — fixed pre-commit). At least one APPROVE per family,
  zero unresolved blocking findings.

## Open risks / known debt

- **Next territory (founder pick only):** bare-pid wait ADR (same-incarnation
  waits remain API-inherent after wait-gen; no shipped app can hit it; needs
  generation crossing the ABI); kernel gutter (~1px x=0 clip — fix needs
  ADR/`COLS` decision + drift gate + framebuffer/capture/brag-asset re-pin).
  Regalloc starvation tuning + orphan-zombie reparenting retired at the
  2026-12-10 audit (recorded risks only, revisit on observed failure).
- **Accepted P4 residuals (recorded, deliberate, unchanged):** #4 by-design
  modified-edit discard via pre-sent `y`; #7 meter reads 99% at step-budget
  exhaustion (fetched numerator vs step-enforced cap; status label carries it).
- **P3 panel residuals (new, non-blocking; revisit on next Showcase touch):**
  compile click has no re-entrancy guard — double-click during instantiate
  spawns two compile instances, benign last-writer-wins (R1); Node
  export-surface checks are subset asserts — exact-set assert would catch a
  stray extra export (R2); `vshow_create` Node negatives cover kernel-OOB
  only — disk-OOB and oversized-source Node cases absent (shapes covered by
  host unit test + compile-side wasm cases) (R1/R2); `copy_in` has no length
  cap beyond memory bounds — an in-bounds huge range from the trusted
  same-origin page could OOM-abort instead of `-1` (pre-existing, R2).
- **Placeholder literals (unchanged):** `index.html` and the app.js fallback
  still write `400,000,000` before the module loads (documented placeholders,
  repainted from `vshow_max_steps` at instantiate); `screenshot.py` keeps the
  literal denominator as the intentional drift detector.
- **Capture-gate residuals (unchanged, panel-noted earlier):** diff labels are
  data-line ordinals; golden modes still mkdir `titleDir` and wipe the shared
  `p5-frames` dir; trailing-whitespace-only strip; duplicate dump names would
  collapse (none exist).
- **Historical count records (unchanged, correct):** earlier CHANGELOG entries,
  session-state decisions, and activeContext narratives keep their historical
  wasm pins/counts — append-only history, superseded by this session's entries.
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates
  the v0.1.0 seven-file image without `/edit`; NORTH-STAR still says S1. Neither
  touched (frozen / founder-owned). No `LICENSE` exists in-tree (founder-owned
  choice).

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **founder pick only** — remaining territory:
   bare-pid wait ADR, kernel gutter (alignment counter now 8, next audit at ≥10).
2. Demo: `docs/DEMO.md` (leads with the GIF/MP4 fallbacks); build
   `bash OS/build.sh && bash Showcase/build.sh`; gate includes
   `node Showcase/test/capture.mjs --check` (Node + dist only; no ffmpeg);
   regenerate brag assets any time with `node Showcase/test/capture.mjs`
   (dist + ffmpeg + DejaVu font).

## Uncommitted files

None at close — this session's commit contains the P3-hardening change + EOL
set; verified with `git status --porcelain` after committing.
`Showcase/dist/` remains gitignored/untracked (0 tracked files).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full gate on final tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check" "git diff --exit-code --quiet -- docs/specs docs/NORTH-STAR.md"` | GATE PASSED 9/9 exit 0 (`p3-gate.log`); workspace 571/0/2 (32 test-result lines); capture `[golden] PASS — 26 dumped frame hashes match`; compile-panel `halted (exit 0) · 1192 instructions` |
| Validation is load-bearing | temporary `checked_range` bypass → `bash Showcase/build.sh`; `node Showcase/test/compile-smoke.mjs`; `node Showcase/test/smoke.mjs` | BUILD_EXIT:1, COMPILE_EXIT:1, SMOKE_EXIT:1 — all `RuntimeError: memory access out of bounds` (`p3-mutantA-*.log`); restored rebuild reproduced wasm sha `812e6963…` exactly |
| Compile panic is contained + respawns | temporary `PANIC_MUTANT` panic in compile path → `python3 /var/tmp/opencode/p3-panic-probe.py` (Playwright page probe) | diag `unreachable`; machine Reset+Boot+help OK; respawn `halted (exit 0) · 1192`, transcript `fib(10)=55` (`p3-mutantB-probe3.log` PROBE PASS; probe2 = pre-fix instantiate-shape failure); restored sha reproduced exactly |
| Guest pins unchanged, wasm re-pin accurate | smoke parity lines in gate log; `sha256sum Showcase/dist/vshow.wasm` | fetched 40,937,767 / transcript `7c9f140c…` / FB FNV `0x7c3286993036d665` identical; wasm 945,681 B `812e6963767debc00c4b0cdf3473783dbef7838ac06a93311867b07ce9218b42` = README pin (`p3hard-evidence.log`) |
| Scope/tag/contract integrity | gate 8+9, `git rev-parse v0.1.0`, `git ls-files Showcase/dist` | specs/NORTH-STAR diff empty; tag `a648f817…` unmoved; dist tracked 0; diff exactly 6 Showcase files (+EOL); no new exports (13+9), profile unchanged |
| Screenshot gate | `python3 Showcase/test/screenshot.py` capture `/var/tmp/opencode/shots/p3-compile-panel.png` | **@vision PASS 3/3** — status `halted (exit 0) · 1192 instructions`, `fib(10)=55`, `_start` asm, layout intact; png sha256 `b40ae799…`; verdict in `/var/tmp/opencode/shots/p3hard-vision.txt` |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (alignment counter now 8, next audit at ≥10):
  remaining territory is the founder-gated list in Open risks.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls
  0–20), edit `docs/NORTH-STAR.md` (founder-owned), commit `Showcase/dist/`, raise
  `MAX_STEPS`, or claim editor persistence / in-V-OS compiling. The compile panel
  remains host-side Rust→wasm in a **halt-mode** session. The machine export surface
  is **thirteen** (`vshow_max_steps` included), compile surface **nine**; keep
  current-facing counts in sync.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve
  `python3 -m http.server -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
  Capture gate: `node Showcase/test/capture.mjs --check` (no ffmpeg);
  brag-assets regen: `node Showcase/test/capture.mjs` (dist + ffmpeg + DejaVu);
  intentional golden re-pin: `node Showcase/test/capture.mjs --update-golden`
  (review the golden diff like a re-pin).
- Canonical values: fetched **40,937,767** (steps 40,937,800); transcript
  `7c9f140c…` / FNV `0xa4906126db4382c4`; framebuffer FNV `0x7c3286993036d665`;
  disk 265 sectors / 8 files; wasm **945,681 B** (`812e6963…`); workspace **571/0/2**;
  `capture.golden` sha256 `af946210…`.
- Evidence this session: `/var/tmp/opencode/p3-gate.log`,
  `/var/tmp/opencode/p3hard-evidence.log`,
  `/var/tmp/opencode/p3-mutantA-{build,compile,smoke}.log`,
  `/var/tmp/opencode/p3-mutantB-probe{,2,3}.log` + `/var/tmp/opencode/p3-panic-probe.py`,
  `/var/tmp/opencode/p3-restore{A,B}-build.log`,
  `/var/tmp/opencode/shots/p3hard-vision.txt`,
  `/var/tmp/opencode/shots/p3-compile-panel.png` (sha `b40ae799…`).
  Caution: bare `p3-*` filenames in `/var/tmp/opencode/` and `shots/p3-vision.txt`
  are stale artifacts of the Dec-10 P3 compile-panel session — cite `p3hard-*`.
