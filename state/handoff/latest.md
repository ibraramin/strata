# Handoff — Post-v0.1.0 — Showcase P4 (all-app buttons + budget meter)

> Regenerated at the END of the P4 session from `state/handoff/TEMPLATE.md`. It
> supersedes the P3 handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `ea0a6d7` = P1, `f7f2db7` = audit+P2, `4911c69` = P3, then this session's P4 commit).
> The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

P4 capabilities polish (founder order after P3): all-app buttons incl. `edit`, and a
budget meter making the exhibit's cumulative 400M step cap visible — research-led per
the research-first gate. Session start read order completed; alignment counter was 2
(audit due ≥10, not due). Founder GO given at the approval gate on the presented plan
(page-only, no MAX_STEPS raise, P3 alloc-export hardening excluded). Contracts: **none
touched**; `docs/NORTH-STAR.md` untouched; tag unmoved; `Showcase/dist/` not committed.

## Phase / status

- Phase: Showcase P4 — **GREEN** (research-first spec recorded before implementation;
  page-only change; final gate 8/8; panel round 1 R1/R2/Q1 APPROVED + Q2
  evidence-only CHANGES_REQUESTED closed by this EOL record; closure round landed).
- Commit: this P4 commit (web buttons/meter + screenshot segment + README + EOL files).
- Machine now: canonical pins **unchanged** — fetched **40,558,829**, transcript sha256
  `1e063461…` / FNV `0xd48989c5ccb7cf30`, framebuffer FNV `0x027ed1286146cb45`, disk 265
  sectors / 8 files; wasm **944,356 B** sha256 `e1ab5db0453c1fe5c6c5565a2e3396587f7b018304fcd11bebbc9e50ef94c339`
  (byte-identical to P3 close — page-only change); workspace **570/0/2**.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Research-first (recorded before any edit; researcher lane, per viewer type):**
  casual — a bare fetched count is meaningless at this magnitude, percent gives scale,
  but 100% here means a halted machine so wording must be "% used", never progress
  framing; `Run vtext`/`Run edit`/`Run gputest` are opaque as names, but the apps
  self-label in-machine (`vtext` prints its keys; `gputest` announces itself and exits
  0) and buttons must stay exact `Run <name>` 1:1 with the typed `run <app>` command;
  `edit` copy must never promise persistence (VBFS read-only, RAM buffer only).
  Portfolio reviewer — the exact fetched numerator is the determinism selling point
  (rounding destroys auditability); denominator + percent makes the Reset decision
  legible near the cap; button completeness/order must match the shell's own listing.
  Technical peer — terminology trap: the cap is enforced on **steps**
  (`Showcase/vshow/src/lib.rs:66,140`, incl. WFI-wake retires) while the exported
  counter is **fetched words**; the only honest label is "instructions fetched"
  (canonical delta 33; the trace-pane note already explains fetched-vs-steps), and a
  "remaining" figure computed from fetched would overstate the true remainder — so
  used-of-cap framing. The compile panel's separate 10M halt-mode count must never be
  conflated with the V-OS session meter.
  **Spec adopted:** dt stays `instructions fetched`; dd = `N / 400,000,000 · P% used`
  (P = floor(N/4,000,000), capped 100); six buttons labelled `Run <name>` in
  shell-canonical order `paint snake plasma vtext gputest edit` (`OS/apps/shell.vl:108`).
- **Quit-key teardown (explorer-verified per app):** paint/plasma/snake/vtext quit on
  `q`; gputest self-exits; `edit` consumes `q` as inserted text (and becomes modified),
  so switch-away from a button-launched `edit` sends **Esc then `y` back-to-back in one
  synchronous loop** — `edit.vl:411-421` consumes `y` as the discard-confirm when
  modified and consumes it harmlessly when unmodified (bare-Esc path also quits);
  back-to-back is mandatory because edit's poll window is 3 guest ticks
  (`edit.vl:385-393`). The page tracks the button-launched foreground app
  (`foregroundApp` in `app.js`): set only after a confirmed `run <app>` injection,
  cleared in `resetMachine()`. Known residuals (panel R1, all fail-safe — timeout, no
  injection, no corruption): an app started by typing `run edit` manually is untracked;
  conversely a stale tracked `edit` after manual manual launches sends Esc+y to an app
  that ignores both; `edit` in its Ctrl+S dump-wait or quit-confirm state misroutes the
  couplet (Esc consumed by that state, `y` inserted); and the button switch-away
  intentionally discards RAM edits via the pre-sent `y` (the interactive discard-confirm
  is for terminal users; the buffer is RAM-only and labelled as such everywhere).
  Pre-existing narrow Phase-C race noted by R1 (backspace echo `\b` breaks the
  endsWith prompt check after a partial-line clear) — constructed by code trace, not
  reproduced, predates P4; recorded, not fixed here.
- **Meter honesty:** numerator = fetched words (`vshow_instr_count`), denominator =
  `MAX_STEPS` 400,000,000 enforced on steps; "used" framing + the code comment +
  README + trace-pane note disclose the delta (canonical steps−fetched = 33). The meter
  therefore reads 99% (not 100%) when the step budget is exhausted by a WFI-using
  session (P2 measured fetched 399,858,656 at exhaustion) — documented, accepted.
- **Alignment:** counter 2 → 3 at this EOL (last audit 2026-12-10, next due ≥10). P4
  deepens north-star metrics 1/4 (visitor can reach every app; cap visible before
  status 5 kills the session) — no scope drift. NORTH-STAR still says S1 (founder-owned
  lag, flagged, untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 APPROVED, R2 APPROVED, Q1 APPROVED, Q2 CHANGES_REQUESTED
  evidence-only (vision verdict + research findings not yet persisted; wasm sha not
  freshly recomputed in-lane; fixer-stage logs stale vs final gate). Zero blocking code
  findings in any lane; ≥1 APPROVE per family.
- **Closure round (panel-suggested, all non-blocking):** meter percent switched to exact
  BigInt integer math `floor(count / 4_000_000n)` (R1: float formula diverged from the
  documented/tested integer formula at exact counts 116M/228M/232M); screenshot P4
  segment now also asserts the `instructions fetched` dt label (R2) and exercises the
  non-edit `q` teardown via buttons (paint→snake button switch, snake banner wait,
  exit-base +3; R1); stale copy fixed (README wasm pin corrected to current
  944,356 B/`e1ab5db0…`, "machine-step budget" wording, SVG app list completed to all
  six apps + shell, "eight-file disk"). Orchestrator also moved the `foregroundApp`
  declaration above its first use site (TDZ hygiene) before the final gate.
- **Evidence closure for Q2:** `p4-vision.txt` persisted (verdict + final PNG sha);
  parent-run `sha256sum` confirms `p4-buttons-meter.png` =
  `e42a5a09…` (final gate capture) and `Showcase/dist/vshow.wasm` =
  `e1ab5db0…`/944,356 B; research findings recorded in Decisions above and in
  session-state; fixer-stage `p4-*.log` values superseded — the final gate logs
  (`p4-gate-final.log`, `p4-gate-final2.log` on the closure tree) are the record.
  Affected-lane re-reviews (Q2 evidence, R1/R2 closure delta) + fresh confirmation
  dispatched on the final tree; outcomes appended in session-state before close.

## Open risks / known debt

- **Next territory (founder order):** P5 research-led brag assets (GIF/video) +
  professional README/repo, incl. the `OS/fs/README` app-list update under its own
  drift gate. Still excluded without a founder pick: P3 alloc-export hardening,
  bare-pid wait ADR, orphan reparenting, regalloc starvation tuning, kernel gutter.
- **P4 residuals (panel-noted, non-blocking, fail-safe):** manual-terminal `run edit`
  switch-away timeout (documented in code + README); stale `foregroundApp` in the
  opposite direction (Esc+y ignored by the real foreground app → 20 s timeout, nothing
  injected); `edit` dump-wait/quit-confirm transient states misroute the couplet (stray
  `y` inserted into the RAM buffer); button switch-away from a modified `edit` discards
  via pre-sent `y` without the interactive confirm screen; pre-existing Phase-C
  backspace-echo prompt-confirm race (constructed, not reproduced, predates P4);
  `SESSION_CAP` (app.js) and the screenshot's 400,000,000 literals duplicate `MAX_STEPS`
  across the wasm boundary with no export keeping them in sync (a future cap change must
  update all three — the dt-label assertion now guards the honesty label, not the number).
- **P3 residuals (unchanged, panel-noted):** JS scratch-write pattern assumes dlmalloc
  sbrk behaviour (bounded ≤64 KiB source, ≤2 leaked pages/run); `copy_in` trusts JS
  ptr/len; `panic=abort` on hostile compiler input traps the shared instance. The
  alloc-export hardening candidate remains founder-gated.
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates the
  v0.1.0 seven-file image without `/edit`; NORTH-STAR still says S1. Neither touched
  (frozen / founder-owned). The architecture SVG sits below the fold in the P4 capture
  (@vision N/A there) — its completed app list was fit-checked arithmetically, not
  visually verified in the final capture.

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **P5** (founder order; alignment counter now 3, next audit
   at ≥10): research-led brag GIF/video + professional README/repo pass (incl.
   `OS/fs/README` app-list update under its own drift gate).
2. Demo: `docs/DEMO.md`; build `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — the P4 commit contains the web buttons/meter + screenshot segment +
closure fixes + README/docs + this EOL set; verified with `git status --porcelain`
after committing. `Showcase/dist/` remains gitignored/untracked (0 tracked files).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full gate on final (closure) tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "python3 Showcase/test/screenshot.py" "git diff --check" "git diff --exit-code --quiet -- docs/specs docs/NORTH-STAR.md"` | GATE PASSED 8/8 (`p4-gate-final2.log`); workspace **570/0/2** (32 test-result lines, 2 ignored) |
| Existing exhibit/parity unchanged | `node Showcase/test/smoke.mjs` (in gate) | PASS both runs: fetched 40,558,829, transcript sha `1e063461…`, FB FNV `0x027ed1286146cb45`; wasm 944,356 B sha `e1ab5db0453c1fe5c6c5565a2e3396587f7b018304fcd11bebbc9e50ef94c339` (parent sha256sum) |
| Buttons/meter/edit-switch in browser | `python3 Showcase/test/screenshot.py` (gate 6) | PASS: `p4-meter: '21,996,857 / 400,000,000 · 5% used'`, six-button order/label + dt-label assertions, `edit: exited…` + `paint: 4 scenes` via button switch, paint→snake button-q switch + snake banner, `p4-paint: canvas colours=10` |
| Visual quality | final capture + @vision | PASS 4/4 + diagram N/A (below fold); png sha256 `e42a5a0925ccb00512d05dd09668af18b64a4fc74b49d4e211788a5c3e495793` (`p4-vision.txt`) |
| Scope/tag/contract integrity | gate 7+8 + parent checks | `git diff --check` PASS; specs/NORTH-STAR diff 0 lines; tag `a648f817…`; `git ls-files Showcase/dist` = 0; `MAX_STEPS` still 400,000,000 (`lib.rs:66`) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **P5 next** (founder order; audit counter now 3, next audit at ≥10): brag assets +
  professional README/repo, research-led.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls 0–20),
  edit `docs/NORTH-STAR.md` (founder-owned), commit `Showcase/dist/`, raise `MAX_STEPS`,
  or claim editor persistence / in-V-OS compiling. The compile panel remains host-side
  Rust→wasm in a **halt-mode** session.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve `python3 -m http.server
  -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
- Canonical values now: fetched **40,558,829**; transcript `1e063461…` / FNV `0xd48989c5ccb7cf30`;
  framebuffer FNV `0x027ed1286146cb45`; disk 265 sectors / 8 files; wasm **944,356 B**
  (`e1ab5db0…`); workspace **570/0/2**.
- Evidence this session: `/var/tmp/opencode/p4-{gate-final,gate-final2,closure-*}.log`,
  `p4-vision.txt`, shots `/var/tmp/opencode/shots/p4-buttons-meter.png`.
