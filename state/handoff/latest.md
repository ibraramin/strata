# Handoff — S9 — buffer / hardening + demo runbook

> Regenerated at the END of the S9 session from `state/handoff/TEMPLATE.md`. It supersedes the
> S8 handoff. Project complete; the only open act is the founder-approved `v0.1.0` tag.

## Objective (what this session was asked to deliver)

Spend the buffer deliberately (`docs/sessions/S9-buffer.md`): close cut-list gaps, eliminate
flakes, finish docs, rehearse the demo from a clean clone. **No new features.** If all build
sessions are green and verified, this session is one short hardening pass, not a rebuild.

## Phase / status

- Phase: S9 — **GREEN (project complete)**. DoD gate 7/7 with the brief's exact commands on the
  final tree (`GATE PASSED (7 command(s))`, `/var/tmp/opencode/s9-gate-final.log`, re-run after
  the panel fixes; the pre-panel run is `/var/tmp/opencode/s9-gate.log`). Workspace **531 passed,
  0 failed, 1 ignored** — identical to S8, and no real failure or flake was found, so **no code
  changed**: the S9 diff is docs + state only. Clean-clone build/smoke/screenshots green from a
  real `git clone`. Panel: R1 round-2 / R2 / Q1 / Q2 APPROVED + fresh confirmation APPROVED.
  Tag `v0.1.0` deliberately **not yet applied** — brief task 6 requires founder approval first.
- Commit: `S9: hardening + demo runbook` (hash assigned at commit).
- Contracts touched: **none** — `git diff -- docs/specs docs/NORTH-STAR.md` is empty, and
  `git diff` over every code dir (`Cpu Drivers Gpu Language OS Tools Showcase/vshow
  Showcase/web`) plus `Cargo.toml`/`Cargo.lock` is empty. No new dependencies.

## Decisions made (append-only; the full list is in `state/session-state.json`)

- **Hardening only, zero code fixes.** The full suite, clippy (brief form and `--all-targets`),
  `OS/build.sh`, `Showcase/build.sh` and the Node smoke were all green on the untouched S8 tree
  with hashes identical to S8 (see Verification). There was therefore nothing to fix; the
  session's deliverables are the clean-clone proof, screenshots, docs pass and `docs/DEMO.md`.
- **Clean-clone proof on committed `72d87e0`.** The working tree was clean when the clone ran,
  so the clone is exactly HEAD and exactly the S9 code (the S9 diff is docs-only, verified).
  The clone had no `build/`, `target/` or `Showcase/dist/` (fresh clone; those paths are
  gitignored) and built everything from scratch. One literal deviation: the brief's
  `rm -rf /var/tmp/s9-clone` prefix was permission-denied by the shell harness; the destination
  did not exist, so the plain `git clone "$(git rev-parse --show-toplevel)" /var/tmp/s9-clone`
  yields the identical end state (assessed substantively compliant by Q1 and R1). The exact
  clone-side screenshot command was
  `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/s9-clean-boot.png --plasma-out /var/tmp/opencode/shots/s9-clean-web.png`
  run with cwd `/var/tmp/s9-clone` (the script derives its root from its own path, so it served
  the clone's `Showcase/dist/`).
- **`docs/DEMO.md` is the 60-second runbook**: boot → `ls` → paint → plasma → snake with
  say/show lines, presenter notes (page throttle, focus for keys, always `q` out of a live
  app), and fallbacks (the clean-clone screenshots, then the headless `vrun` equivalent).
- **Docs pass**: README status → S9 complete/frozen + crate-map `vshow`/`DEMO.md` pointers;
  `docs/ROADMAP.md` status header corrected (it still said "S7b complete, next S8");
  `docs/activeContext.md` final state; CHANGELOG `[0.1.0]` release section. Read-code-first;
  the one factual error found (in the new runbook) was caught by the panel and fixed, below.
- **Cut list reviewed and left frozen.** Nothing was ever cut in S1–S8, and every never-cut
  metric is met (browser boot to shell, V-lang→vasm→vCPU path, GPU FILL/LINE, deterministic
  tests, clean-clone quickstart). Brief task 5 is optional and there were no dropped items to
  restore, so all five cut-list items remain recorded and unapplied. Known cut items at close:
  **none** (see ROADMAP cut list for the frozen ordering).
- **Tag held for the founder.** `v0.1.0` is not applied; the agent stops after the closing
  commit and the founder's explicit approval is the trigger (brief task 6).

## Panel fixes applied (round 1 → round 2)

- **R1 blocking (fixed, re-approved):** `docs/DEMO.md` attributed the canonical 220,884,459
  boot-to-`exit` total to boot itself. Corrected to separate boot-to-prompt (~52M fetched at
  the captured prompt+`help` moment; the boot screenshot itself reads 52,483,213) from the
  canonical total. Also fixed R1's non-blocking DEMO notes: `q` moved into the Do column for
  paint/plasma/snake, plasma described as three frames resting for `q` (not indefinitely
  "animated"), and the vtext note corrected (shipped `/README` is 15 lines < 26-row page, so
  it rests until `q`; space advances only multi-page files).
- **R2 non-blocking (fixed):** DEMO fallback now gives the exact `screenshot.py --out …`
  re-capture command (defaults are the `s8-web*.png` names). R2's not-verified git items
  (no-shell lane) were closed by the orchestrator re-running them: docs-only diff,
  `git diff --check` exit 0, `Showcase/dist` untracked (`/var/tmp/opencode/s9-caller-verify.log`).
- **Q1 non-blocking (fixed):** `docs/activeContext.md` typo "swoked" → "smoked"; the
  `rm -rf` clone deviation assessed substantively compliant and recorded here.
- **Q2 non-blocking (closed at EOL):** orchestrator recomputed both screenshot sha256s (below)
  and landed test totals + full hashes in this table; initial absence of `build/`/`target/`/
  `dist/` in the clone is by construction (fresh clone + `.gitignore:2,6,8` + from-scratch
  `Compiling … (/var/tmp/s9-clone/…)` lines), noted here rather than logged.
- After the fixes the **full DoD gate was re-run on the final tree**: 7/7 PASS, 531/0/1.
  Screenshots were **not** re-captured after the DEMO fixes (page/code untouched; DEMO is not
  executed by the gate) — the captured PNGs remain the evidence, shas below.

## Open risks / known debt (all pre-existing; none introduced or worsened by S9)

- **Deferred hardening (by founder decision, not pulled into S9):** console scroll cost
  (GPU blit/text grid), register allocator, word-wise `__memcpy`, `wait` pid generation, FS
  hardening, non-blocking key poll.
- **Parked S8 follow-ups:** native-vs-wasm parity golden (or sharing the loop with `vrun`),
  synthetic `vshow` status-path tests (2/3/4/5), stale-OS check in `Showcase/build.sh`.
- **Tag pending:** `v0.1.0` awaits founder approval (the only open act).
- **Screenshot shas are timing-dependent** (trace/idle/scroll state), so `s9-clean-*.png` are
  session evidence, not byte-stable goldens.
- **Stale-OS hazard (unchanged):** the wasm embeds `build/*`; `Showcase/build.sh` only builds
  the OS when artifacts are absent. Run `bash OS/build.sh` before `bash Showcase/build.sh`
  after any app/kernel change (documented in README, DEMO.md, Showcase/README).

## Blockers

- None for the work. **Founder actions:** (1) approve `git tag v0.1.0` on this commit;
  (2) `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1" (founder-owned;
  agents must not edit it).

## Next actions (ordered; first is the next session kickoff)

1. Founder: approve the tag → `git tag v0.1.0` on the S9 commit. (Agent stopped here.)
2. Only on a founder decision: the deferred hardening list above, each under its own brief.

## Uncommitted files

None at close — the closing commit contains the whole S9 change set (`git show --stat`).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Workspace green, identical totals to S8 | `cargo test --workspace` (gate 1) | 531 passed, 0 failed, 1 ignored (30 `test result:` lines summed; `/var/tmp/opencode/s9-cargo-test.log`, `TEST_EXIT=0`) |
| Clippy clean | `cargo clippy --workspace -- -D warnings`; `cargo clippy --workspace --all-targets -- -D warnings` | both exit 0 (`s9-clippy.log`, `s9-clippy-all.log`, `s9-caller-verify.log` records `clippy-all-exit=0`) |
| OS build unchanged | `bash OS/build.sh` (gate 2) | shader 69 instr/276 B; six apps (shell 26,950 / paint 22,466 / snake 20,314 / plasma 11,154 / vtext 11,104 / gputest 12,286 payloads); `disk.img (7 files, 213 sectors, 109056 bytes)`; kernel 58,617 B (`s9-os-build.log`) |
| Wasm build unchanged | `bash Showcase/build.sh` (gate 3) | `vshow.wasm` 294,080 B, sha256 `d1c1d4312dde869159a9e3aa859be33982a18d6072b570408c7c671b3081cbfb` (clone build; identical to S8's recorded sha); smoke PASS inside the build |
| Node smoke (determinism) | `node Showcase/test/smoke.mjs` (gate 4) | PASS — `instructions=220884459 transcript=6217341e7a311a881fdcfac3af52e7d8256025464ede08f6371f6e7f1befdaaf framebuffer=03b7ea3b6ac0d57df2b9883623216f1f7735ad5a364aacff04034976fdd6b96b`; 12 exports, halt 0, 2/2 byte-identical runs (`s9-smoke.log`) |
| Clean-clone proof | `git clone "$(git rev-parse --show-toplevel)" /var/tmp/s9-clone` at clean `72d87e0`, then in-clone `bash OS/build.sh && bash Showcase/build.sh` | clone log `s9-clone.log`; in-clone builds compile from `/var/tmp/s9-clone/…` from scratch and smoke PASS with identical hashes (`s9-clean-os.log`, `s9-clean-showcase.log`) |
| Clean-clone native transcript | in-clone `cargo run --release -p vrun -- run build/kernel.vbin --disk build/disk.img --headless --max-instr 400000000 --keys "help\nls\ncat /README\nexit\n" --transcript …` | `steps=220884489 fetched=220884459 exit=0`; transcript sha256 `6217341e7a311a881fdcfac3af52e7d8256025464ede08f6371f6e7f1befdaaf` (1477 B) — byte-identical to the wasm module's (`s9-clean-native.log`, `s9-evidence/clean-native-transcript.txt`) |
| Browser boot screenshot (from clone) | in-clone `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/s9-clean-boot.png --plasma-out /var/tmp/opencode/shots/s9-clean-web.png` | `screenshot.py: PASS` (canvas colours=2, non-background=19502); sha256 `34ee6e3acdf2f028ca973aeeb28ad0613826f1fe7b642fe1eaea4b462563e05d` (recomputed by orchestrator); **@vision PASS** (`/var/tmp/opencode/s9-vision.txt`): "Canvas is not blank and is not broken or overlapped … `v-os> help` … No errors, dialogs, broken layout, or overlapping panes are visible" (fetched reads 52,483,213 at capture) |
| Browser plasma screenshot (from clone) | same script → `s9-clean-web.png` | `screenshot.py: PASS` (plasma colours=1176, non-background=305176); sha256 `40f2bdede6b0bf4b9e244ad9c04114ece8306f758a857cbcd6df88fa3028f028` (recomputed); **@vision PASS**: "Canvas is filled edge-to-edge by colorful plasma artwork … `plasma: frame 3 shaded` … No error text, blank canvas, black edge margins, or overlapping layout are visible" |
| DoD gate 7/7, final tree | the brief's exact block via `scripts/gates/task-gate.sh` | `GATE PASSED (7 command(s))`, every step PASS, exit 0 (`/var/tmp/opencode/s9-gate-final.log`; pre-panel run `s9-gate.log`) |
| Docs-only diff; contracts frozen | `git status --porcelain`; `git diff --name-only -- docs/specs docs/NORTH-STAR.md Cpu Drivers Gpu Language OS Tools Showcase/vshow Showcase/web Cargo.toml Cargo.lock`; `git diff --check` | only `CHANGELOG.md`, `README.md`, `docs/ROADMAP.md`, `docs/activeContext.md` modified + `docs/DEMO.md` new (plus this EOL state/handoff); code/specs/Cargo diff empty; `git diff --check` exit 0 (`s9-caller-verify.log`) |
| Cut list | ROADMAP review against never-cut metrics | nothing cut, all never-cut metrics met → cuts frozen/unapplied (recorded here and in CHANGELOG `[0.1.0]`) |
| Tag | `git tag -l` | **no tag applied** — `v0.1.0` pending founder approval (brief task 6) |
| Panel | 4 lanes dispatched in parallel + R1 round-2 re-review + 1 fresh confirmation lane | **R1 round-2 APPROVED, R2 APPROVED, Q1 APPROVED, Q2 APPROVED, fresh APPROVED**; zero unresolved blocking findings |

## Panel outcome (lanes, disjoint scopes)

- **R1 (correctness/determinism) — round 1 CHANGES_REQUESTED → round 2 APPROVED.** Round 1
  verified gate 7/7, the 531/0/1 sum, S8-identical smoke hashes, clone HEAD `72d87e0`, DEMO
  buttons/keys — and blocked on the DEMO boot-figure misattribution. Fixed; round 2 verified
  all four DEMO fixes against source/logs and approved.
- **R2 (contract/security) — APPROVED.** No forbidden strings or secrets in the diff, no
  destructive commands in DEMO.md, `Showcase/dist` untracked (`.gitignore:8`), fallback paths
  verified against `OS/build.sh`/`Showcase/build.sh`/`vrun` sources. Its not-verified git
  items (no-shell lane) were closed by the orchestrator's re-run. Non-blocking re-capture
  wording fix applied.
- **Q1 (verbatim scope) — APPROVED.** Every brief task present with citations; no creep;
  deferred items absent as implemented work; tag/commit holds correctly in place;
  `rm -rf` omission assessed substantively compliant.
- **Q2 (acceptance/evidence) — APPROVED** (pre-panel package). Every requirement mapped to a
  gate line or artifact; 531 total independently summed; EOL items (commit, this handoff,
  sha256 recompute, tag hold) completed/held as recorded above.
- **Fresh confirmation lane — APPROVED.** Whole-tree re-check of the fixes; no new defect;
  cross-doc consistency and docs-only diff confirmed.

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: change the frozen contracts, edit `docs/NORTH-STAR.md`, add apps/features, or pull
  the deferred hardening list forward without a founder decision.
- The exhibit is built by `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a
  build artifact, never commit it. Demo script: `docs/DEMO.md`.
- Project state: complete and frozen. Remaining act: founder approval → `git tag v0.1.0`.
