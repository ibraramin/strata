# Handoff — S8 — browser exhibit (`vshow` + `Showcase/`)

> Regenerated at the END of the S8 session from `state/handoff/TEMPLATE.md`. It supersedes the
> S7b handoff; the next session starts at `docs/sessions/S9-buffer.md`.

## Objective (what this session was asked to deliver)

Package the whole machine as a static browser exhibit (`docs/sessions/S8-showcase.md`): compile the
same Rust machine to `wasm32-unknown-unknown`, expose it through a raw C ABI with **no
wasm-bindgen**, and ship a plain HTML page (screen, terminal, trace, architecture docs) that boots
V-OS to `v-os>` in a real browser — plus a Node smoke gate and an inspected screenshot.

## Phase / status

- Phase: S8 — **GREEN**. DoD gate 9/9 with the brief's exact commands on the final tree
  (`/var/tmp/opencode/s8-gate-final2.log`: `GATE PASSED (9 command(s))`, every step `PASS`, exit 0).
  Workspace **531 passed, 0 failed, 1 ignored**. `vshow.wasm` 294,080 B with zero imports. Node
  smoke: `instructions=220884459`, transcript sha256 `6217341e…daaf`, framebuffer `03b7ea3b…b96b`.
  Native `vrun` and the wasm module produce **byte-identical transcripts** for the canonical script
  and the same fetched count. Screenshots captured via Playwright (automated path) and inspected:
  **PASS** both. Clean-checkout build green. Panel **4/4 APPROVED**.
- Commit: `S8: wasm exhibit + static showcase` (hash assigned at commit).
- Contracts touched: **none** — `git diff -- docs/specs docs/NORTH-STAR.md` is empty and the machine
  crates are untouched (`git diff -- Cpu Drivers Gpu Language/vasm Language/vlang/src` empty). No
  new external dependencies; `Cargo.lock` gained only the `vshow` workspace package.

## Decisions made (append-only; the full list is in `state/session-state.json`)

- **`Showcase/vshow` is a new workspace member** (`cdylib` + `rlib`) built with a new
  `[profile.showcase]` = release + `panic = "abort"`. Native profiles are untouched; the `rlib`
  exists so `cargo test --workspace` can compile and run the crate's native tests.
- **The ABI is exactly the brief's twelve functions** — create, step, fb ptr/len, transcript
  ptr/len, key, instr count, trace ptr/len, reset, free. The module also exports `memory` and the
  usual `__data_end`/`__heap_base` linker symbols (documented as outside the C ABI). `create(0,0,0,0)`
  boots the compile-time embedded `build/kernel.vbin` + `build/disk.img`; a non-zero length copies
  that one image from wasm linear memory.
- **The step loop is a deliberate mirror of `vrun`'s runner**: MTIME synced from
  `Machine::instr_count` before every step, Halted→UnhandledTrap→Suspended ordering, `mie` bit 0 +
  `Timer::can_assert` fast-forward, the cumulative `MAX_STEPS = 400_000_000` checked before the
  per-call slice budget, the observational fetch, the CPU step, and the synchronous GPU drain right
  after the step that wrote `SUBMIT`. The loader validation/mapping/reset and the `GpuMemory` view
  are mirrored in `vshow/src/machine.rs`. Parity evidence: native and wasm both produce transcript
  sha256 `6217341e…` and fetch `220,884,459` words.
- **Status codes**: 0 running, 1 halt-0, 2 halt-nonzero, 3 unhandled trap, 4 deadlock, 5 step
  budget, −1 no-session/boot error. A post-terminal `vshow_step` is a no-op with the stored code.
- **The trace is a 32-entry raw ring formatted on demand** — stepping never pays for formatting; the
  page displays the last ten whole lines (same columns as `vrun --trace`). A trace step can run
  slightly ahead of the fetched meter because a WFI wake-up retires without a fetch; the page
  caption says so.
- **The page severs nothing from the machine**: `Showcase/web` is plain HTML/CSS/JS with a 1:1
  640 × 480 pixelated canvas (VRAM bytes), a UART transcript pane, a trace pane, Boot/Reset/Run
  paint/plasma/snake buttons, keyboard passthrough and inline SVG docs. The only request after load
  is same-origin `vshow.wasm`; no CDN, framework or WASI.
- **The page pauses stepping after 1 s without console output once the shell has appeared**, so
  reading the exhibit does not burn the 400 M-step session budget (any key/button resumes). It is a
  page-level throttle: the machine state and virtual time are untouched, and boot is never throttled
  (the gate is `sawPrompt`). The shell explicitly ignores wall-clock time.
- **`Showcase/build.sh`** performs `OS/build.sh` only when artifacts are missing (not when stale),
  checks the wasm target and Node, builds the showcase profile, copies `vshow.wasm` + `web/` into
  `Showcase/dist/` (gitignored), runs the smoke gate and prints the serve command.
- **Screenshots are automated**: `Showcase/test/screenshot.py` (Playwright, headless Chromium)
  serves `dist/` on loopback, boots, types `help`, asserts the prompt/help/canvas, captures
  `s8-web.png`, runs `plasma`, asserts a full-frame shader, captures `s8-web-plasma.png`, and fails
  on any page/console error. The manual path was not used.

## Open risks / known debt

- **Loop/boot duplication.** `vshow` mirrors `Tools/vrun/src/{runner,loader,gpu_mem}.rs` because
  `vrun` is a binary crate. Parity is proven today but a future `runner.rs` change must be mirrored.
  S9 candidates: share the loop via a small library, or pin a native-vs-wasm golden.
- **Thin in-repo tests.** Native tests pin boot, one step and the trace ring; status paths 2/3/4/5
  and parity are covered by the gate smoke and this handoff's evidence, not by unit tests (S9:
  synthetic small-image status tests).
- **400 M-step session cap.** A very long interactive session can exhaust it (the page reports
  "step budget reached"; Reset recovers). The idle throttle keeps it practical.
- **Idle throttle trade-off.** A hypothetical app that computes silently for > 1 s after the shell
  prompt would be paused mid-computation; none of the shipped apps do (they print per scene/frame/
  page or wait on input).
- **Steps vs fetched.** Trace steps include WFI/interrupt-entry retires (canonical: 30 more than
  fetched); the caption explains it. `vrun --trace` remains the full trace.
- **Screenshot shas are timing-dependent** (trace/idle/scroll state), so they are session evidence,
  not byte-stable goldens.
- **Stale-OS hazard.** The wasm embeds `build/*`; `Showcase/build.sh` only builds the OS when the
  artifacts are absent. After an app/kernel change, run `bash OS/build.sh` first (documented in both
  files and the README).
- **Pre-existing cosmetics** (machine output, not the page): the 80-column console starts at pixel
  x=0, so the first glyph column touches the canvas edge; plasma's overlay text is machine-drawn
  over a bright shader.
- **No `file://`** — the page fetches `vshow.wasm`, so a static HTTP server is required.

## Blockers

- None.
- **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
  founder-owned and must not be edited by agents.

## Next actions (ordered)

1. Start a **fresh** session with the S9 kickoff prompt from `docs/sessions/S9-buffer.md`; read this
   handoff first.
2. S9: hardening — console scroll cost (GPU blit/text grid), register allocator, word-wise
   `__memcpy`, `wait` pid generation, FS hardening, a non-blocking key poll if needed.
3. Parked S8 follow-ups: native-vs-wasm parity golden (or share the loop), synthetic `vshow`
   status-path tests, a stale-OS check in `Showcase/build.sh`.

## Uncommitted files

None at close — the closing commit contains the whole S8 change set (`git show --stat`).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Prerequisites | `rustup target list --installed`; `node --version`; `python3 --version`; `playwright --version`; `rustc --version`; `cargo --version` | `wasm32-unknown-unknown` (added this session, std only); Node `v26.14.0`; Python `3.14.10`; Playwright `1.64.0` (headless Chromium launch verified); rustc/cargo `1.92.0` |
| DoD gate, 9/9, final tree | the brief's exact block (`/var/tmp/opencode/s8-gate-cmd.sh`) | `GATE PASSED (9 command(s))`, every step `PASS`, exit 0 (`/var/tmp/opencode/s8-gate-final2.log`); re-run after the panel doc/comment fixes; earlier run `s8-gate-final.log` |
| OS build (gate 4) | `bash OS/build.sh` | shader 69 instr/276 B; six apps (shell 26,950 / paint 22,466 / snake 20,314 / plasma 11,154 / vtext 11,104 / gputest 12,286 payloads); `disk.img (7 files, 213 sectors, 109056 bytes)`; kernel 58,617 B |
| wasm build (gate 5) | `bash Showcase/build.sh` | `vshow.wasm` 294,080 B; dist = wasm + index.html + style.css + app.js; smoke PASS |
| Node smoke (gate 6) | `node Showcase/test/smoke.mjs` | `smoke: PASS — instructions=220884459 transcript=6217341e7a311a881fdcfac3af52e7d8256025464ede08f6371f6e7f1befdaaf framebuffer=03b7ea3b6ac0d57df2b9883623216f1f7735ad5a364aacff04034976fdd6b96b`; 12-export surface, halt 0, prompt+README, 34,744 off-background pixels, trace `halt` step, `goodbye`, 2/2 determinism |
| Workspace (gate 7) | `cargo test --workspace` | 531 passed, 0 failed, 1 ignored (vshow contributes 6) |
| Artifacts (gates 8–9) | `test -s Showcase/dist/vshow.wasm`; `test -s /var/tmp/opencode/shots/s8-web.png` | both PASS |
| Machine parity | native `vrun run build/kernel.vbin --disk build/disk.img --headless --max-instr 400000000 --keys "help\nls\ncat /README\nexit\n" --transcript …/native.txt` vs the wasm module driven by `…/dump.mjs` | transcripts **byte-identical**, both sha256 `6217341e7a311a881fdcfac3af52e7d8256025464ede08f6371f6e7f1befdaaf`; native `steps=220884489 fetched=220884459 exit=0`; wasm `create=0 status=1 instr=220884459 transcript=1477 fb=1228800` (`/var/tmp/opencode/s8-evidence/final/`) |
| Browser boot screenshot | `python3 Showcase/test/screenshot.py` → `s8-web.png` | sha256 `2f71f3a50601d80342d5fb199cb743b21657afafdd57c4262c0eb0d040ad46bf`; **@vision PASS** (final artifact; verbatim in `/var/tmp/opencode/s8-vision.txt`): "square canvas corners … booted V-OS console … `v-os> help` … trace lines whole with the caption visible … no overlapping or broken layout" |
| Browser plasma screenshot | same script → `s8-web-plasma.png` | sha256 `76b6d92f8d6f88719a709ab1eee49ab78bcc9433aefa19fe45b4c18be4dd960d`; **@vision PASS**: "colorful plasma fills the square 640×480 canvas edge-to-edge with no blank areas or cropped edges … frames 1/2/3" |
| Canvas is 1:1 | Playwright evaluate `getBoundingClientRect` vs bitmap | `rect [640,480]`, bitmap `[640,480]`, DPR 1 (fixed after the first pass found a 638×478.5 resample) |
| Clean-checkout build | rsync of the tracked+new tree without `build/`, `target/`, `Showcase/dist/`; `bash OS/build.sh && bash Showcase/build.sh` | both exit 0; final-tree log `/var/tmp/opencode/s8-clean-showcase-final.log` shows `index.html` 9499 and `smoke: PASS — instructions=220884459 transcript=6217341e…`; `/var/tmp/opencode/s8-clean-os-final.log` reproduces 7 files/213 sectors |
| Contracts frozen | `git diff -- docs/specs docs/NORTH-STAR.md`; `git diff -- Cpu Drivers Gpu Language/vasm Language/vlang/src` | both empty |
| No new dependencies | `git diff -- Cargo.toml Cargo.lock` | only the `vshow` workspace member and `[profile.showcase]`; no external crates |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings`; `cargo clippy -p vshow --target wasm32-unknown-unknown --profile showcase -- -D warnings` | both exit 0 (`s8-clippy.log`, `s8-clippy-wasm.log`) |
| Panel | 4 lanes dispatched in parallel (R1/R2/Q1/Q2) | **R1 APPROVED, R2 APPROVED, Q1 APPROVED, Q2 APPROVED**; zero blocking findings |

## Panel outcome (4 lanes, disjoint scopes)

**Round 1** (all four lanes in parallel against the final tree):

- **R1 (wasm machine parity) — APPROVED.** Verified the step loop, WFI fast-forward, budget
  precedence, trace columns, boot mapping/reset, `GpuMemory`/drain and the unconditional
  observational fetch line-by-line against `vrun`; read both transcripts in full and confirmed
  identity. Non-blocking: pin a native-vs-wasm golden or add synthetic status-path tests (S9); two
  exactness nits (the unreachable timer-missing branch mapped to error instead of deadlock, and a
  misleading trace-fetch comment) — **both fixed**.
- **R2 (ABI / no-network / determinism / contracts) — APPROVED.** Verified the twelve exports and
  their wasm types against the brief and README, zero imports (instantiate with `{}`), no external
  URLs in the page, per-instance determinism, no host I/O in the crate, no new dependencies, the
  custom profile cannot affect native profiles, `dist/` gitignored, no forbidden strings. Doc nits:
  the smoke header said "thirteen", the `memory`/linker exports and the per-image embedded fallback
  were undocumented — **all fixed**.
- **Q1 (verbatim scope) — APPROVED.** Every task 1–8 present with `file:line` citations; out-of-scope
  absent (no new apps/features/deployment/S9 work); no `docs/specs/` or `docs/NORTH-STAR.md` edits;
  S8 serves north-star metrics #1/#4/#5. Same stale "thirteen" comment — **fixed**.
- **Q2 (DoD/evidence/screenshot) — APPROVED.** Re-walked all nine gate commands in the log, summed
  the 30 `test result:` lines to 531/0/1, checked the smoke assertions and both determinism runs,
  the automated screenshot path, the recorded sha256s and the final vision PASS, the exact ABI table
  and the clean-clone commands. Minors: handoff versions (recorded here), the clean-checkout log
  predating the last CSS/HTML copy (re-ran on the final tree: `s8-clean-*-final.log`), the stale
  comment (fixed).

**After the fixes** the full gate was re-run: `GATE PASSED (9 command(s))`, workspace 531/0/1,
smoke hashes unchanged (`6217341e…` / `03b7ea3b…`), and the screenshots were re-captured from the
final dist (new timing-dependent shas above, re-inspected **PASS**). Zero unresolved blocking
findings across the four families.

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S9-buffer.md`.
- Do not: change the frozen contracts, edit `docs/NORTH-STAR.md`, add apps/features, or pull S9
  hardening into S8's tree (it is closed and committed).
- The browser exhibit is built by `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is
  a build artifact, never commit it.
