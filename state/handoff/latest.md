# Handoff — Post-v0.1.0 — Showcase P3 (browser compile-and-run spike + panel)

> Regenerated at the END of the P3 session from `state/handoff/TEMPLATE.md`. It
> supersedes the Alignment-audit + P2 handoff as the current entry point; earlier records are
> preserved in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `ea0a6d7` = P1, `f7f2db7` = audit+P2, then this session's P3 commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

P3, spike first: timeboxed `vlang`→wasm32 spike (preset snippet, labelled halt-mode
emulated-vCPU session — never “inside V-OS”; fallback = in-machine interpreter playground),
then — only after a stop-and-report gate — the browser panel. Founder approvals during
execution: Stage-1 spike-only approved; Stage-2 GO + commit approved; regalloc clippy tidy
separately authorized. Contracts: **none touched**; `docs/NORTH-STAR.md` untouched; tag unmoved;
`Showcase/dist/` not committed; no editor-persistence claim (editor untouched entirely).

## Phase / status

- Phase: Showcase P3 — **GREEN** (spike PASS first attempt; panel landed; closure round;
  final gate 8/8; panel + re-reviews + fresh confirmation APPROVED, zero blocking).
- Commit: this P3 commit (compile harness + panel + smokes/screenshot segment + regalloc
  tidy + README/docs + EOL files).
- Machine now: canonical pins **unchanged** — fetched **40,558,829**, transcript sha256
  `1e063461…` / FNV `0xd48989c5ccb7cf30`, framebuffer FNV `0x027ed1286146cb45`, disk 265
  sectors / 8 files; wasm **944,356 B** sha256 `e1ab5db0453c1fe5c6c5565a2e3396587f7b018304fcd11bebbc9e50ef94c339`
  (was 331,393 B at P2: +612,963 B for the linked frontend+backend); workspace **570/0/2**.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Stage-1 spike PASS (stop-and-report honoured):** the `vlang` library compiles and runs on
  `wasm32-unknown-unknown`/`panic=abort` as-is — zero fix attempts, no `Language/` change
  (lib path is BTree-only/host-I/O-free; only `main.rs` touches fs/env). Harness lives in
  `Showcase/vshow/src/compile.rs`, mirroring `Tools/vrun/src/lang.rs` halt pipeline:
  `analyze(Rt0::Halt)` with a rejecting imports provider → `backend::compile` →
  `rt0-halt.s`+`mem.s` prelude → `assemble_named` → `vmachine::boot` with **no kernel image**
  (empty disk) → `step_once` loop (10M-step budget, 64 KiB source cap). Fallback interpreter
  playground correctly **not** built (spike passed). Spike reported to the founder before any
  panel work; Stage 2 proceeded only on explicit GO.
- **ABI:** 9 new `vcompile_*` exports in a **distinct status namespace** (0 ok, 1 frontend/
  backend, 2 asm, 3 halt-nonzero, 4 trap, 5 budget, 6 deadlock, 7 invalid-input, −1 internal),
  documented in `compile.rs`, `lib.rs` crate docs, `app.js` comment/maps, and
  `Showcase/README.md`. The existing 12 `vshow_*` exports, statuses and parity pins are
  byte-unchanged (subset-checked by `smoke.mjs`; new exports additive).
- **Stage-2 panel:** preset fib snippet preloaded in an editable textarea (byte-identical to
  the native-test/Node-smoke preset) → Compile & run → status line, UART transcript,
  diagnostics, generated-assembly panes. Honesty copy is verbatim-consistent everywhere:
  host-side Rust compiler compiled to wasm running in the tab; result runs on the emulated
  vCPU in a halt-mode session; **not compiling inside V-OS — no kernel, shell, syscall or
  disk filesystem, and nothing is saved.** Typing in the textarea never reaches the guest
  keyboard (`#compile` guard); the compile run never disturbs the V-OS session.
- **Regalloc clippy tidy (separate founder authorization):** 5 pre-existing clippy-1.92 lints
  in `Language/vlang/src/backend/regalloc.rs` only (type-complexity alias, 2×
  needless-range-loop, collapsible-if let-chain, manual-contains) — mechanical,
  behaviour-neutral; golden asm/IR + exec fixtures unchanged; workspace clippy now green
  (the tidy surfaced because `vshow` now depends on `vlang`, and also failed `-p vlang` alone).
- **Closure round (panel-suggested, all non-blocking):** final-state budget-boundary probe
  (halt retiring on the last budgeted step reports OK/3/4, not BUDGET; pinned at PRESET
  1192 OK / 1191 BUDGET), status-3 native test, budget test tightened to
  `instr_count == 100_000`, compile-smoke invalid-UTF-8 → status 7, panel wording
  “instructions fetched” → “instructions”, stale “twelve functions” copy fixed in
  `index.html`/`smoke.mjs`/`README.md` + README compile section, and two one-word/comment
  nitpicks (README below→above; boundary-test comment citation). Comment-only edits verified
  wasm-sha-identical.
- **Alignment:** counter 1 → 2 at this EOL (audit 2026-12-10, next due ≥10). P3 brushes the
  “no self-hosted compiler” non-goal and stays compliant exactly as labelled. NORTH-STAR
  still says S1 (founder-owned lag, flagged, untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 APPROVED, R2 APPROVED, Q1 APPROVED, Q2 CHANGES_REQUESTED evidence-only
  (specs/NORTH-STAR diffs, vision verdict + png sha, screenshot run log, wasm sha unpersisted)
  — closed by `p3-evidence.log`, `p3-vision.txt`, the logged screenshot re-run
  (`p3-screenshot.log`), and gate 8 (`git diff --exit-code --quiet -- docs/specs
  docs/NORTH-STAR.md`) added to the final gate.
- **Re-reviews after closure:** R1 APPROVE (probe guarded, boundary/budget/status tests pin
  claims), R2 APPROVED (README section accurate vs `compile.rs` constants; evidence bundle
  verified), Q2 APPROVED (all six gaps closed on persisted artifacts; EOL judged
  acceptable-to-close-on-commit with post-commit specs-diff vs parent `f7f2db7` — recorded
  below), plus a **fresh whole-tree confirmation lane APPROVED**. Zero unresolved blocking
  findings; at least one APPROVE per family.

## Open risks / known debt

- **Next territory (founder-approved order):** P4 capabilities polish (all-app buttons incl.
  `edit`, budget meter making the 400M cap visible; research-led), then P5 brag GIF/video +
  professional README/repo (includes the `OS/fs/README` app-list update under its own drift
  gate). Still excluded without a founder pick: bare-pid wait ADR, orphan reparenting,
  regalloc starvation tuning, kernel left-margin gutter.
- **P3 residuals (panel-noted, non-blocking):** JS scratch-write pattern assumes dlmalloc sbrk
  never extends into externally grown pages (unverified vs allocator source; bounded ≤64 KiB
  source, ≤2 leaked pages/run, grow-failure shown as error — a module alloc/free export would
  harden it, P4 candidate); `copy_in` trusts JS ptr/len (ptr+len unchecked vs memory size —
  unreachable from the shipped page, same contract as pre-existing `vshow_create`);
  `panic=abort` means a compiler panic on hostile input traps the shared instance;
  output buffers bounded only implicitly (transcript ≈1 byte/step over the 10M budget);
  a WFI retiring on the last budgeted step reports BUDGET not DEADLOCK (unreachable — V-lang
  has no `wfi`); no native-vs-wasm compiler-output cross-target golden (run-to-run
  determinism pinned per target; BTree-only lib path is the parity argument).
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates the v0.1.0
  seven-file image without `/edit`; NORTH-STAR still says S1. Neither touched (frozen /
  founder-owned).

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **P4 capabilities polish** (founder order; alignment counter now 2,
   next audit at ≥10): all-app buttons incl. `edit` + a budget meter making the exhibit's
   cumulative 400M step cap visible (the product answer to P2's Option-A reset segment).
   Research-led per the research-first gate. Candidate hardening from P3 panel notes may be
   folded in only if founder-approved (module alloc export for the scratch pattern).
2. Then P5 research-led brag assets + professional README/repo. Demo: `docs/DEMO.md`; build
   `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — the P3 commit contains the compile harness + panel + smokes/screenshot
segment + regalloc tidy + README/docs + this EOL set; verified with `git status --porcelain`
after committing. `Showcase/dist/` remains gitignored/untracked (0 tracked files);
`Showcase/test/__pycache__/` removed before commit.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Spike: vlang→wasm32 + halt run in Node | `node Showcase/test/compile-smoke.mjs` | PASS 17 checks: status 0, transcript exact `fib(10)=55\n`, 1192 instr, asm has `_start:`/`call main`, run 2 byte-identical, type-error→1 diag `snippet.vl:2:27…`, invalid UTF-8→7 (`p3-gate-final.log` gate 5) |
| Native compile tests incl. boundary | `cargo test -p vshow` | 16 passed / 0 failed / 1 ignored (7 compile tests: preset+determinism, type-error, import, budget==100_000, trap, halt-nonzero, 1192/1191 boundary) |
| Full gate incl. clippy + specs-diff | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "test -s …p3-compile-panel.png" "git diff --check" "git diff --exit-code --quiet -- docs/specs docs/NORTH-STAR.md"` | GATE PASSED 8/8 (`p3-gate-final.log`); workspace **570/0/2** (563 + 5 spike + 2 closure tests) |
| Existing exhibit/parity unchanged | `node Showcase/test/smoke.mjs` (in gate) | PASS: fetched 40,558,829, transcript sha `1e063461…`, FB FNV `0x027ed1286146cb45` — identical to P2 pins; 12 machine exports subset-checked |
| Regalloc tidy behaviour-neutral | `cargo test -p vlang` (pre-gate) + workspace gate | vlang suite green incl. `golden_asm_and_ir` + exec fixtures; canonical OS pins unchanged above; clippy exit 0 |
| Browser panel end-to-end | `python3 Showcase/test/screenshot.py` | PASS exit 0 (`p3-screenshot.log`): compile segment clicks run → `halted (exit 0) · 1192 instructions`, transcript/diag/asm asserted, type-error probe asserted + preset restored |
| Visual quality | panel capture + @vision (2 rounds) | PASS 7/7 both rounds; final png sha256 `d6326c3380d7164962454ce1e0d9ca13091e5ae4e6ce540865e04d150609bf6d` (`p3-vision.txt`); pre-closure capture `5dcf458a…` also PASS |
| Scope/tag/contract integrity | evidence bundle (gate 8 + `p3-evidence.log`) | `git diff -- docs/specs` = 0 lines, `docs/NORTH-STAR.md` = 0 lines; tag `a648f817…`; `git ls-files Showcase/dist` = 0; post-commit specs-diff vs P3 parent `f7f2db7` empty (tag-relative includes the legitimate pre-P3 ADR-0003 bump) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **P4 next** (founder order; audit counter now 2, next audit at ≥10): capabilities polish —
  all-app buttons incl. `edit`, budget meter for the 400M cumulative cap.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls 0–20 —
  further change needs a new ADR + bump; MEMORY-MAP still v1), edit `docs/NORTH-STAR.md`
  (founder-owned), commit `Showcase/dist/`, or claim editor persistence / in-V-OS compiling.
  The compile panel is host-side Rust→wasm driving a **halt-mode** session — keep that label.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve `python3 -m http.server
  -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
- Canonical values now: fetched **40,558,829**; transcript `1e063461…` / FNV `0xd48989c5ccb7cf30`;
  framebuffer FNV `0x027ed1286146cb45`; disk 265 sectors / 8 files; wasm **944,356 B**
  (`e1ab5db0…`); workspace **570/0/2**.
- Evidence this session: `/var/tmp/opencode/p3-{gate-final,gate,spike-verify,screenshot,evidence}.log`,
  `p3-vision.txt`, `p3-eol-state.py`, shots `/var/tmp/opencode/shots/p3-compile-panel.png`.
