# Changelog

All notable changes to this project are documented here.
Format: Keep a Changelog. Versioning: 0.x until the showcase is frozen.

## [Unreleased]

### Added — License texts (2026-12-12)

- `LICENSE-MIT` and `LICENSE-APACHE` added (Copyright 2026 Ibrar Amin), matching the
  `MIT OR Apache-2.0` declaration in `Cargo.toml` that previously had no texts in-tree.

### Changed — Frontend polish: performance, architecture revamp, human copy (2026-12-12)

- Performance (`Showcase/web/app.js`): smaller step slices (100k, 10k for plasma) against a 10 ms
  deadline, render every vsync instead of a 60 ms cap, framebuffer hashed through a Uint32 view,
  canvas/DOM writes only on change, trace decode cached, transcript pane appended incrementally.
  Measured in a real browser harness: idle and snake hold a clean 60 fps with zero long tasks.
  Plasma improves 7.8 → 21.5 fps (median frame 116.7 → 66.6 ms) but is **not** 60 fps: each guest
  plasma frame lands one atomic synchronous full-screen SHADE drain (65–94 ms, once per ~300k
  instructions) inside a single wasm step, which page-side slicing cannot split without changing
  the frozen synchronous-submit contract. Recorded as accepted floor with this disclosure;
  an ADR to split the drain was not authorized.
- `architecture.html` fully revamped: Figure 1 is now a relabelled orientation map (toolchain =
  build-time host work; vshow hosts the whole machine) with four spec-verified flow strips under
  it — Boot, Syscall request, GPU submit, and Browser compile drawn as a separate lane explicitly
  outside V-OS — each linked to its section below.
- Copy rewritten in a plainer first-person voice across all six pages and both READMEs:
  em-dashes cut from 105 to 12 across the pages, templated headings varied, self-praising
  "honesty" announcements removed (the locked honesty facts unchanged), stale 573-test counts
  corrected to the canonical 574/0/2, GPU verbs stated consistently (five ring records, PRESENT
  appended by the driver on submit), root README glossary cut in favour of the specs, Showcase
  README given a TL;DR with its fetched-count history kept as an appendix.
- Gate 9/9; pins unchanged (fetched 41,159,421, transcript `92d2be68…`, wasm 953,067 B
  `c6c43a8f…`); contracts and tag untouched.

### Changed — Renamed to Strata; Figure 1 redrawn; Learn page (2026-12-12)

- Display-name rename **VL Stack → Strata** (founder pick; Atlas reserved, Vulcan rejected): page
  wordmarks/titles/meta, root + Showcase READMEs, NORTH-STAR title line only (founder-directed).
  Internal names (`vcpu`, `vlang`, guest `v-os` banner, crates/dirs) unchanged — zero pin churn.
  GitHub repo renamed after push (`vl-stack` → `strata`, redirects preserved); tag `v0.1.0` unmoved.
- Figure 1 (`architecture.html`) redrawn in the shipped lab-bench system (ink rules, offset shadows,
  mono labels, amber connectors) with all 16 diagram labels byte-identical to before; built in
  `variants/default/` first, then adopted cmp-identical to `web/`.
- New `learn.html` — "Build your own": CPU → GPU → Language → OS → Toolchain chapters from this repo's
  S1–S8 history, try-it links into the live exhibit (`?app=…`, `#compile`), Learn in nav on all six
  pages; PACKET honesty invariants and canonical numbers only, nothing invented.
- Gate 9/9 on the final tree; pins unchanged (fetched 41,159,421, transcript `92d2be68…`, wasm
  953,067 B `c6c43a8f…`, workspace 574/0/2); contracts ABI/OS v1.2 untouched. LICENSE still a
  pending founder pick (Cargo declares MIT OR Apache-2.0, no texts in tree).

### Changed — Published to GitHub; NORTH-STAR stage; residual fixes (2026-12-12)

- Repository published: https://github.com/ibraramin/vl-stack (public `main` + `v0.1.0` tag;
  normal pushes only). No `LICENSE` file yet (Cargo metadata declares MIT OR Apache-2.0 —
  texts are a pending founder pick, disclosed here rather than silently defaulted).
- `docs/NORTH-STAR.md` Current stage updated at founder direction (post-v0.1.0; all other
  sections untouched).
- Residual fixes: capture gate (duplicate-dump guard, trimmed golden parsing, named diff
  labels, per-process frames dirs for check modes); kernel `SLOT_COUNT` unified into `MAX_PROCS`
  (kernel image byte-identical); Disk `write8/write16` now address registers relative to the
  instance base like `write32`, with a custom-base test (wasm re-pinned 953,067 B `c6c43a8f…`,
  guest pins unchanged); `__memcpy` word-path over-read made fault-detectable by RAM-end
  placement cases in the exec fixture (mutant-verified). Gate 9/9, workspace 574/0/2.

### Changed — Round-2 `default` adopted as the shipped frontend; width fix (2026-12-12)

- Founder picked the bake-off `default` rendition ("paper lab-bench": warm paper, ink rules,
  hard offset shadows, dark machine panels only) as the shipped site: `Showcase/web/` now serves
  its five pages (index/architecture/language/programs/proof) — `build.sh` packages the multipage
  `dist/` by construction. Shipped `screenshot.py` regression passes unchanged (ids preserved).
- Width fix: the 1180px `.wrap` cap stranded content at 61% of a 1920px viewport (46% at 2560
  CSS-px) — a design cap, not display scaling. `.wrap` is now `min(2048px, 100% - 4rem)` and the
  canvas fills its frame (measured 96.7% @1920, 80% @2560, no overflow). Root + Showcase READMEs
  finalized for the multipage site; brag GIF/MP4 recaptured byte-identical. Gate 9/9; pins
  unchanged (fetched 41,159,421, transcript `92d2be68…`, wasm `dc04526f…`). Tag unmoved.

### Added — Frontend bake-off round 2: ground-up multi-page renditions (2026-12-12)

- Founder-corrected rebuild: nine ground-up multi-page frontends in `Showcase/variants/<name>/`
  (default + anti-slop, avoid-ai, broom, design-studio, frontend-design, hallmark, impeccable,
  taste) from one shared `PACKET.md` (locked facts/honesty invariants; minimum pages index /
  architecture / language / programs with live-launch cards; design and copy free; six variants
  add an invented proof page). Round-1 single-page reskins archived intact at
  `Showcase/variants-round1/`.
- Enabling change: shipped `Showcase/web/app.js` accepts `?app=<paint|snake|plasma|vtext|gputest|edit>`
  deep-link autostart (whitelist-validated, replays the normal run path; unknown values ignored,
  plain page unchanged). New multipage harness `Showcase/test/variants2-shots.py` (PASS 9/9).
- **No winner adopted**: shipped `web/index.html`+`style.css` untouched (only the autostart block
  in `app.js`); variants not copied into `dist/`. Guest pins unchanged (fetched 41,159,421,
  transcript `92d2be68…`, wasm `dc04526f…`); gate 9/9; vision live PASS 9/9. Tag unmoved.

### Added — Frontend bake-off: 9 renditions in `Showcase/variants/` (2026-12-11)

- Founder-requested de-slop bake-off: nine renditions of the showcase page — `default` (no-skill
  redesign) plus anti-slop, avoid-ai, broom, design-studio, frontend-design, hallmark, impeccable
  and taste builds following their vendor manuals (`~/Opencode/Designing/skill-bakeoff/vendor/`),
  each preserving the shipped page's JS id contract and verbatim honesty copy under
  `Showcase/variants/BRIEF.md`. New live evaluation harness `Showcase/test/variants-shots.py`
  (boot + plasma + compile click + overflow per variant; caught and fixed a design-studio
  pane-growth defect).
- **No winner adopted**: shipped `Showcase/web/` is untouched pending founder pick; variants are
  not copied into `dist/`. Guest pins unchanged (fetched 41,159,421, transcript `92d2be68…`,
  wasm `dc04526f…`); gate 9/9; vision PASS 9/9. Tag `v0.1.0` unmoved; contracts untouched.

### Changed — Brag assets regenerated from current build (2026-12-11)

- Founder pick (brag-asset regen) + plan GO: `docs/assets/hero.gif` (85f/8.5s, 479,693 B
  `74b8b018…`), `tour.mp4` (750f/75.0s, 684,094 B `a691424e…`) and `hero-poster.png`
  (326,334 B `92c289c3…`) recaptured via deterministic `Showcase/test/capture.mjs` from the
  ddaca40 build (Dec-10 assets were stale by plasma phase after the loop restructure).
- No code/script/contract change: `capture.golden` untouched (`--check` PASS 26/26), wasm pin
  reproduced (953,083 B `dc04526f…`), guest pins unchanged (fetched 41,159,421, transcript
  `92d2be68…`); README "75-second" verified against post-regen ffprobe (no edit owed).
  Gate 9/9; vision PASS (plasma/paint/snake chapters). Tag `v0.1.0` unmoved.

### Changed — Showcase bug fixes: snake pacing, plasma loop, F2/F4 edit chords, GPU console_clear (2026-12-11)

- Founder-reported browser issues diagnosed first (measurements + research record in handoff):
  paint is a 4-scene gallery by design (keys 1–4), gputest one-shot by design; snake warped
  (15–20k steps/turn, WFI fast-forward), plasma rendered exactly 3 frames in one paint,
  Ctrl+N/S are browser-reserved, budget burned at page speed.
- `Showcase/web/app.js`: snake exhibit governor (~120k steps/s, gated on first `score: 0` so
  spawn/board-init run unpaced), plasma slice cap so paints land between frames, F2/F4 edit
  chords replacing Ctrl+N/S, canvas click-to-focus, clickable New/Dump buttons, per-app hint
  line + pacing caption, progress-based idle activity (polls no longer refresh it).
- `OS/apps/plasma.vl`: loops frames until `q` (poll each frame; exit line prints real count).
- `OS/kernel/console.vl` + `gpu.vl`: `console_clear` gains a GPU FILL fast path
  (`fb_fill_gpu`, CPU `fb_fill` fallback pre-`gpu_init`; boot/canonical unchanged).
- `OS/apps/edit.vl`: footer/help now F2/F4. `screenshot.py` edit segments drive F4.
- Drift re-pinned at founder Option A (sole-cause proven by size-digit substitution):
  plasma 11,890→11,825 B, edit 23,186→23,178 B; fetched 41,159,421, transcript
  `92d2be68…` / FNV `0x423f3b226c18f379`, framebuffer FNV `0xba873e6cb925b2e5`, disk
  270/8, capture golden re-pinned (5 lines), wasm 953,083 B `dc04526f…`. Workspace
  573/0/2; gate 9/9; browser probe + vision PASS. Tag `v0.1.0` unmoved; contracts untouched.

### Changed — P3 panel nitpicks: stale doc, wasm32 test guard, site-word assert, triple-click regression (2026-12-11)

- `Showcase/vshow/src/lib.rs`: `MAX_STEPS` doc no longer claims "~120M" for the canonical
  smoke — it cites the pinned fetched 41,165,547 (asserted in both runners' smokes) / steps
  41,165,580 (cap value unchanged); the host `copy_in_capped` classification test's
  mem_len==0 assert is now skipped on wasm32 (`cfg!` host premise).
- `Showcase/vshow/src/compile.rs`: the unreachable-`TooLarge` comment cites the
  `MAX_SOURCE_BYTES` pre-check by symbol instead of a drift-prone line number.
- `Showcase/test/smoke.mjs`: the kernel-OOB diag assert now also requires the
  `kernel image` site word (mutant-killed); the disk-OOB comment now states the verified
  mechanism (kernel vec allocated before the disk bounds check; the measured
  1,310,720 → 7,340,032 B growth is full-boot allocation after the recovery create).
- `Showcase/test/screenshot.py`: the compile panel gains a committed triple-click
  regression (one instantiation, single `halted (exit 0)` outcome; the in-code comment
  records that the count does not isolate the re-entrancy guard from promise dedupe).
- Wasm-only re-pin: **952,131 B `ed05a357…`** (was `a4899b2a…`, same size; comment/test
  line shifts moved panic-location metadata; founder-ratified after Q1 flagged the plan's
  stop-and-report clause — see handoff). Guest pins unchanged: fetched 41,165,547,
  transcript `6a3463d8…`, framebuffer FNV `0xf1dcfcf9a8c42be5`, disk 270/8, capture
  golden PASS. Workspace 573/0/2; final gate 9/9 (single log); vision PASS. Tag
  `v0.1.0` unmoved; contracts untouched (ABI/OS v1.2).

### Changed — P3 panel residuals: copy_in caps, exact exports, disk-OOB cases, compile re-entrancy guard (2026-12-11)

- `Showcase/vshow/src/lib.rs`: the wasm copy surface now enforces per-site length
  caps before copying — kernel 512 KiB (`vmachine::KERNEL_MAX_PAYLOAD`, referenced
  not duplicated), disk 1 MiB as a deliberate vshow-only input limit (the guest
  contract and native runner allow larger disks; the embedded zero-length path is
  uncapped), compile source at the existing 64 KiB cap passed through
  `copy_in_capped`. Cap violations are classified distinctly from bounds failures
  ("length {len} exceeds maximum {cap}" diagnostics; `-1`/`7` statuses and
  zero-length behavior unchanged), with host classification/boundary tests.
- `Showcase/test/smoke.mjs` + `compile-smoke.mjs`: both Node smokes now pin the
  exact sorted 25-export set (22 pinned functions + `memory` + `__data_end` +
  `__heap_base`) instead of subset checks; smoke gains a disk-OOB negative, in-bounds
  kernel-cap and disk-cap negatives (embedded recovery asserted), and compile-smoke
  gains the oversized-source (65,537 B → status 7) case. Cap-bypass and
  export-omission mutants both killed.
- `Showcase/web/app.js`: the compile panel is guarded against re-entrant runs
  (`compileInFlight` cleared via `finally` on every path) and concurrent
  compile-instance instantiation is deduped behind one promise (discard clears
  both); verified by a triple-click probe (one instantiation, machine terminal
  untouched) — probe limitation recorded in the handoff.
- Wasm-only re-pin: **952,131 B `a4899b2a…`** (internal code shape changed twice
  during the panel closure pass). Guest pins unchanged: fetched 41,165,547,
  transcript `6a3463d8…`, framebuffer FNV `0xf1dcfcf9a8c42be5`, disk 270/8,
  capture golden PASS. Workspace 573/0/2; gate 9/9; vision PASS; parallel panel
  APPROVED. Tag `v0.1.0` unmoved; contracts untouched (ABI/OS v1.2).

### Changed — Alignment audit 2026-12-11: audit-first session, K/P measurements (docs/state only)

- Founder pick audit-first-and-defer over a 1–1 council split (A=P/R1, B=K/R2),
  executed on GO: mandatory alignment audit ran first (10th session since
  2026-12-10; counter reset 10 → 0, EOL 1). All five north-star metrics were met
  at v0.1.0 and remain met; NORTH-STAR's stale "S1" stage line stays flagged
  (founder-owned, untouched).
- K measurement: a native guest frame (`vrun --frame-out`) has 18 lit pixels at
  x=0 — the guest framebuffer is unclipped; the ~1px left-edge clip in browser
  screenshots is canvas fractional-scaling presentation (attribution per the
  earlier P0 crop analysis; the probe measures the guest-unclipped half). The guest gutter
  (ADR + COLS/contract change + re-pins) is therefore deprioritised further.
- P measurement: largest shipped `copy_in` payloads are kernel 72,603 B,
  disk 138,240 B, and compile source pre-capped at 65,536 B; contract maxima are
  higher (the guest accepts VBFS images up to 512 MiB of sectors), so a length
  cap must be chosen against contract bounds or documented as a deliberate new
  limit. Recommendation for the next session: P3 panel residuals
  as default. No code, contract, pin, or tag change (fetched 41,165,547 /
  transcript `6a3463d8…` / FB `0xf1dcfcf9…` / disk 270/8 / wasm 951,497 B
  `e733ff58…` unchanged).

### Added — Bare-pid wait: ADR-0004 `wait_gen`/`pid_gen` syscalls 21/22, ABI/OS v1.2 (2026-12-11)

- `docs/adr/0004-wait-generation-syscalls.md` + additive ABI/OS v1.1→v1.2 bump
  (MEMORY-MAP v1 untouched): syscall 21 `wait_gen(pid, gen)` requires the exact
  generation of the pid's current holder — a generation below 1, a mismatch, a free
  pid, or a non-child returns −7 ECHILD immediately and never blocks, while an exact
  match reaps/blocks exactly like syscall 9 (which is unchanged and binds the current
  holder implicitly). Syscall 22 `pid_gen(pid)` returns the current holder's
  generation (> 0) or −7; no new error code.
- Kernel (`OS/kernel/syscall.vl`): append-only dispatch 21/22 after 20, boot log
  `syscalls: 0-22`; `sched.vl` untouched (existing generation accessors reused).
  `OS/apps/libv.vl` gains `sys_wait_gen`/`sys_pid_gen`; the shell's `run_app` now
  snapshots the generation right after spawn/join and waits generation-exactly, while
  the ps-scan stale-reap path stays on legacy `wait`.
- Tests: new temp-disk `wait_same_parent_stale_generation_cannot_reap` with sleeping
  fixtures proves `first=7` (blocked reap), `same=1` pid reuse, `stale=-7`/`badgen=-7`
  returned immediately (transcript ordering against the child's post-sleep marker),
  `current=9`, and `free=-7`; mutation (generation check disabled) flips stale to 9.
  The poll probe's unknown-syscall check moves 21→23 (`sys23=-4`).
- Measured drift re-pinned: fetched 41,165,547 (+227,780), transcript `6a3463d8…`,
  framebuffer FNV `0xf1dcfcf9a8c42be5`, disk 270 sectors / 8 files, wasm 951,497 B
  `e733ff58…`, capture golden 9/26 lines regenerated and PASS. Tag `v0.1.0` unmoved.

### Added — P3 hardening: bounds-validated wasm copy surface + compile-instance isolation (2026-12-11)

- `Showcase/vshow/src/lib.rs`: the raw-pointer copy helper now validates
  `(ptr, len)` against linear memory before dereferencing (null-with-length,
  `ptr+len` u32 overflow, and out-of-bounds end rejected; zero length keeps its
  existing embedded-image behaviour; host builds fail closed). A bad range in
  `vshow_create` returns `-1` with a diagnostic instead of trapping;
  `vcompile_run` returns status 7 (invalid input) for the same shapes, covered
  by wasm-boundary Node negatives plus a host unit test.
- `Showcase/web/app.js`: the compile panel now runs on a second, lazily
  instantiated compile-only wasm instance (the boot module is retained; the
  instance never boots a machine). A compile-side panic/trap discards only that
  disposable instance — the next run respawns clean — while the machine
  instance, its memory and session are untouched. The JS scratch protocol is
  retained on the compile instance's own memory; no alloc export was added and
  the export surface is unchanged (13 machine + 9 compile).
- Mutation-verified both ways: bypassing the range check traps both Node
  smokes (`memory access out of bounds`); a forced compile panic on the live
  page leaves the machine bootable and the compile panel respawns to
  `halted (exit 0)`. Guest pins unchanged (fetched 40,937,767, transcript
  `7c9f140c…`, framebuffer FNV `0x7c3286993036d665`); wasm re-pinned at
  **945,681 B `812e6963…`** (was 944,402 B `c8918f1c…`).

### Added — P4 residuals #6+#8: budget-meter cap single-sourced from the wasm module (2026-12-11)

- `Showcase/vshow/src/lib.rs` gains a `vshow_max_steps() -> u64` export (machine export
  surface twelve → thirteen) returning `MAX_STEPS`; the status-5 doc wording is corrected
  to "machine-step budget exhausted" (#8 — the cap is enforced on steps, the meter counts
  fetched words). `Showcase/web/app.js` now reads the cap from that export after
  instantiate and derives its percent from it (BigInt `floor(count×100/cap)`), so the
  page no longer duplicates `400_000_000` as shipped logic (#6; the pre-boot literals in
  `index.html`/app.js remain as documented placeholders until the module loads).
- `Showcase/test/smoke.mjs` pins the export surface and the value `400_000_000n`;
  a host test pins `vshow_max_steps() == MAX_STEPS` before any session exists.
  Mutation-verified both ways: returning `MAX_STEPS-1` failed the smoke and showed
  `399,999,999` in the live page meter; restored, the rebuild is byte-identical.
- This supersedes the #6/#8 exclusions recorded under the switch-away entry below.
  #4 (by-design modified-edit discard) and #7 (meter 99% at exhaustion — fetched
  numerator vs step-enforced cap) remain accepted-as-documented. Guest pins are
  unchanged (fetched 40,937,767, transcript `7c9f140c…`, framebuffer FNV
  `0x7c3286993036d665`); the wasm module is re-pinned at **944,402 B `c8918f1c…`**
  (was 944,356 B `ae417b1b…`, +46 B for the new export).

### Added — P4-residuals switch-away hardening: terminal-started apps switch cleanly (2026-12-11)

- Page-only (`Showcase/web/app.js`): the run buttons now track apps started from the
  terminal too (`run <app>`, bare `<app>`, `run /<app>`, extra args — mirroring the shell's
  own parsing), clear the tracked foreground app when it exits back to the shell prompt,
  and gate the edit quit path on its transients: while the Ctrl+S dump is showing nothing
  is sent (≤20 s dismissal poll, fail-safe abort), and an already-pending discard-confirm
  is answered with `y` only instead of an Esc+`y` couplet that would cancel it and insert
  `y` into the editor buffer. Phase C clears a partial prompt line with a bounded settle
  loop that simulates the shell's backspace echoes, and Phase B no longer sends a quit key
  (or polls 20 s) when the shell prompt line itself is foreground.
- `Showcase/test/screenshot.py` gains residual cases (a) manual `run edit` → button switch,
  (b) stale-state after manual quit (asserts `foregroundApp===null`), (b-slash) manual
  `run /edit`, (c1) dump-transient gating with buffer-integrity dumps, (c2) quit-confirm
  `y`-only answer, (d) partial-line Phase-C clear — (a)+(b) share one session, the rest
  each in their own fresh Reset+Boot session.
  `Showcase/README.md` residuals updated. Exclusions unchanged by design: modified-edit
  discard via pre-sent `y` (#4), cap literals (#6), meter 99% (#7), `lib.rs:32` wording (#8).
- No shipped machine/wasm change: canonical pins unchanged (fetched 40,937,767, transcript
  `7c9f140c…`, framebuffer FNV `0x7c3286993036d665`, wasm 944,356 B `ae417b1b…`).

### Added — capture gate golden: brag assets under automated check (2026-12-11)

- `Showcase/test/capture.mjs` gains `--check` / `--update-golden` modes (founder-pick #5,
  the P5 panel's golden-`[dump]` suggestion): `--check` drives the deterministic wasm
  capture exactly as the full regen does, then compares the ordered 26 dumped-frame
  FNV-1a32 hashes (over raw guest RGBA bytes) against the new committed
  `Showcase/test/capture.golden` (sha256 `af946210…`), exiting 1 with a per-line diff on
  any mismatch; `--update-golden` intentionally rewrites the golden. Both modes return
  before any ffmpeg/title-card/GIF/MP4/poster work and never write into `docs/assets/`
  (Node + built `dist/` only — no ffmpeg or DejaVu needed); the default regen path is
  unchanged. Unknown/conflicting arguments exit 2; a missing golden fails before the
  frames directory is wiped.
- Rerun determinism is now measured, not argued: three identical drives (including the
  MTIME-phase-sensitive plasma frames) produce identical dump hashes, and the negative
  proofs are exit-captured — hash-flip, deleted golden line, and missing golden all
  exit 1 with diffs, with the golden restored byte-identical (`cmp`/sha256).
- `Showcase/README.md` lists `capture.golden` in the file tree and documents
  `node Showcase/test/capture.mjs --check` as the canonical capture gate in Tests.
  No shipped code, wasm, assets, or canonical pins changed (fetched 40,937,767,
  transcript `7c9f140c…`, wasm 944,356 B `ae417b1b…`).

### Added — brag assets + professional README pass (2026-12-10)

- New `docs/assets/` brag assets captured deterministically by `Showcase/test/capture.mjs`
  from guest framebuffer frames (real keystrokes to the emulated keyboard; boot/wait time
  trimmed by holding stills, no speed-up, nothing pre-rendered): `hero.gif` (640×480,
  10 fps, 8.5 s), `tour.mp4` (H.264, 75.0 s, chapter title cards over the demo beats:
  boot → ls → paint → plasma → snake → exit) and `hero-poster.png` (plasma frame 3).
- Root `README.md` rewritten to the research-adopted layer-cake outline (plain outcome →
  hero GIF + tour link → Try it → layer cake → six-app demos → repo map → Verify → honest
  limits → docs/contracts), with no badges; `docs/DEMO.md` gains the GIF/MP4 as fallback
  viewing at the top; `Showcase/README.md` re-pins the parity table, documents the
  progress-aware idle throttle as implemented, and lists `capture.mjs`.
- `OS/fs/README` app-list fix (+31 B, now 720 B) re-pins the canonical script by sole-cause
  drift: fetched 40,558,829 → 40,937,767 (+378,938; steps 40,937,800), transcript sha256
  `7c9f140c…`, transcript FNV `0xa4906126db4382c4`, framebuffer FNV `0x7c3286993036d665`,
  wasm 944,356 B sha256 `ae417b1b…` (disk unchanged: 265 sectors / 135,680 B, 8 files).

### Added — showcase capabilities polish: all-app buttons + budget meter (2026-12-10)

- Research-first presentation spec (per viewer type, recorded in the P4 handoff):
  meter shows `N / 400,000,000 · P% used` under the unchanged `instructions fetched`
  label — the numerator is fetched words while the cap is `MAX_STEPS` enforced on
  machine steps (canonical delta 33, disclosed in code/README/trace note) — and the
  six run buttons keep exact `Run <name>` labels in shell-canonical order.
- All six guest apps are now launchable by button (**Run paint/snake/plasma/vtext/
  gputest/edit** after Boot/Reset), joining the machine controls behind the divider.
  Switching away from a button-launched app sends its real quit key: `q` for
  paint/snake/plasma/vtext (gputest self-exits), but Esc+`y` back-to-back for `edit`,
  which consumes `q` as inserted text. A manually typed `run edit` is not tracked, so
  switching away then fails safe (timeout, nothing injected) — documented residual.
- `screenshot.py` P4 segment (fresh Reset+Boot session) asserts button order/labels,
  the meter label + format + percent, and both button switch-aways (edit→paint via
  Esc+y, paint→snake via q). Panel closure: exact BigInt percent math, stale-copy
  fixes (wasm pin, SVG app list, eight-file disk). Page-only change: canonical pins
  and the wasm module are byte-identical to P3 (fetched 40,558,829, wasm 944,356 B).

### Added — browser compile-and-run panel (host-side vlang→wasm32, halt-mode session) (2026-12-10)

- Timeboxed spike passed on the first attempt: the `vlang` library compiles for
  `wasm32-unknown-unknown` unchanged. `Showcase/vshow/src/compile.rs` adds nine additive
  `vcompile_*` exports (distinct status namespace; the twelve machine exports and all parity
  pins are unchanged): host-side Rust `vlang` in the same wasm module compiles a preset
  snippet in halt mode (`rt0-halt` + `mem.s`, no kernel image loaded) and runs it on the
  emulated vCPU. The page panel (preset textarea, status/transcript/diagnostics/asm panes)
  is labelled everywhere as **not** compiling inside V-OS. Fallback interpreter playground
  not built (spike passed). Wasm 944,356 B (frontend+backend linked in).
- Founder-authorized clippy tidy in `backend/regalloc.rs` (5 pre-existing lints,
  behaviour-neutral; goldens/exec unchanged) — workspace clippy `-D warnings` green.
- Closure from panel notes: budget-boundary halt probe (1192 OK / 1191 BUDGET pinned),
  status-3/7 tests, README compile section.

### Added — in-RAM text editor app (`edit`, slot 6); north-star alignment audit (2026-12-10)

- Alignment audit ran first (counter 10 → 0; next due at ≥10): all five north-star metrics
  were already met at v0.1.0, so P2–P5 deepen metrics 2/4/5. Regalloc-starvation tuning and
  orphan-zombie reparenting retired from the active queue (recorded risks only); bare-pid
  wait ambiguity and the kernel x=0 gutter deprioritised to pick-one-only. Founder order
  P2 → P3 → P4 → P5 kept, with the P5 README pulled ahead only if the P3 spike fails.
- New `/edit` V-OS app in V-lang (free slot 6, no ADR/spec/syscall change, no persistence
  claim): loads a sanitized `/README` copy into an 8 KiB RAM buffer (or empty scratch via
  Ctrl+N), modeless insert editing with arrows/backspace/enter, fd2-only screen repaint,
  Ctrl+S dumps the buffer to the terminal labelled "NOT to disk (VBFS read-only)", Esc
  quit-confirm when modified. Browser Ctrl+S/Ctrl+N forwarding added in `app.js`
  (previously dropped as ctrlKey) plus burst-batched key handling; a mid-line insert on
  an 80-column line is now rejected by line length.
- Disk 7 → 8 files (265 sectors); canonical pins re-pinned in sole-cause-verified steps
  (Stage-1 and Fix-A founder-gated; closure guards panel-driven and founder-ratified)
  ending at fetched 40,558,829, transcript sha `1e063461…`, wasm 331,393 B. Screenshot edit segment runs in a fresh Reset session because the
  preceding marathon segments exhaust the exhibit's cumulative 400M step budget by design.

### Fixed — browser showcase: idle-throttle stall, run-button routing, mobile layout (2026-12-10)

- Diagnosed founder-reported showcase breakage with vision over 20 frames + pixel crops:
  guest/browser glyphs are clean single-strike (smear impression is fractional scaling;
  ~1px x=0 clip deferred as its own drift-gated fix). The stall was page-side — the 1s idle
  throttle froze silent apps (paint blocked on a key, snake/plasma sleeping) and run buttons
  injected `run <app>` into the foreground app. Fixes (page-only; machine bytes identical):
  progress-aware idle pause (transcript+framebuffer static), async wait-for-prompt run
  buttons with reset/halt abort and pre-load replay, mobile controls-above-canvas with a
  natural-size scrollable canvas, and a same-session full-app regression sequence in
  `screenshot.py`. Panel (R1/R2/Q1/Q2-re/fresh) APPROVED, vision PASS 11/11 twice.

### Tests/docs — memcpy sentinels, MMIO caveat, `vmachine` + waitgen pins (2026-12-10)

- `runtime_mem_word` fixture gains a 16 B leading-guard sentinel (the `dst_off==0` under-write
  blind spot); a read-only src over-read stays documented as unobservable in the exec harness.
  `__memcpy` MMIO access-width caveat documented (`mem.s` + runtime README; comment/doc only).
  `vmachine` gains mtval/pc-discrimination, loop-top timer-sync (mutant-verified) and masked-`mie`
  tests; the waitgen regression now asserts the reused `pid=2`. Tests/docs/comments only, zero drift.

### Tests — regalloc pins: `s`-pool spill, `s` overflow, shared epilogue (2026-12-10)

- Three `backend_core` pins (27 passed): crossing temps spill at `-44(fp)` when `s0`–`s5` are
  exhausted (7 live across a call), non-crossing overflow into `s0`/`s1` without spills
  (mutant-verified), and a two-`Ret` function restoring each `s` register once via the single
  shared epilogue. Tests only; the starvation-tuning alternative remains unpinned and deferred.

### Tests — poll_key gaps closed: `ad`, accepted-`a` frame, syscall probe (2026-12-10)

- Snake smoke gains: an `ad` run (rejected first `a`, then accepted `d` to the wall), an
  accepted-`a` guest-frame pin against an up-only control (mutant-verified: junkifying `a`
  collapses the frame onto the control), and a syscall-level probe fixture pinning queued
  NUL `0`, empty `-8` EAGAIN, and syscall 21 `-4` EINVAL (probe ends on budget + shell
  `exit 0`; `--keys` preload forbids trailing exit keys). Tests only, smoke suite 9/9.

### Fixed — FS kernel hardening: `.`/`..` reserved-name rejection (2026-12-10)

- `.`/`..` rejected in `fs_init` (panic `fs: reserved name`, like the other FS-table checks); independently, spawn now copies the payload into the slot before PCB creation, so a defensive copy failure returns `-EINVAL` instead of panicking after a PCB leak. Fetched +336 founder-accepted Option A (38,250,086; attribution: 48 fetched per `fs_init` entry × 7 disk files), transcript/framebuffer unchanged; wasm 308,353 B sha256 `6b553806ea5a3494d94105813c3abb0ef6c48d54dc591b43121abc029cf550b2`.

### Fixed — `Disk` instance-base offset + packer-cap committed tests (2026-12-10)

- `Disk::offset` now subtracts `self.base` (was the `DISK_BASE` constant; latent because the
  loader always maps there), pinned by a custom-base unit test using 32-bit accesses. The
  pre-existing `write8`/`write16` relative-word wart is untouched. `diskpack` layout is extracted
  to pure `image_layout` with fabricated-length `MAX_SECTORS` boundary tests; packed bytes
  identical (exact-LBA `disk_pack` pin green), host-side only, zero observable drift.

### Added — two-class register allocation: callee-saved `s0`–`s5` for barrier-crossing intervals (2026-12-09)

- **The temp-only allocator is now two-class** (`Language/vlang/src/backend/regalloc.rs`, emitter
  in `backend/emit.rs`): a single-definition temporary whose live interval spans a
  Call/Syscall/MemCopy barrier takes callee-saved `s0`–`s5` (s-only — it spills rather than
  taking a caller-saved register the barrier would clobber); a non-crossing temporary prefers
  `t3`–`t13` and overflows into `s0`–`s5` only under pressure. Multi-def and `AddrSlot` pins
  stay spilled regardless. A function saves exactly its assigned `s` registers after frame
  setup and restores them on the return epilogue, in slots below the spill slots so
  `ra`/`fp`/arg/spill offsets do not move (`frame = 40 + 4·n_spilled + 4·n_saved_s +
  aggregates`; no contract change — ABI §2 already designated `s0`–`s5` callee-saved).
  `core.ir` is byte-unchanged and the `core.asm` golden regenerated via the updater is
  byte-identical; the `struct_copy` asm FNV was re-pinned. New backend tests pin
  crossing→`s`, short→`t`, exact save/restore sets, and the multi-def/`AddrSlot` spill pins;
  making crossing intervals s-ineligible or dropping the save/restore emission each fail
  their test, and the large-frame MMIO test still passes (its spilled truncate temp is
  loaded through `t2` before the device address; an emit-order swap fails it). Drift
  founder-accepted (option A) before the parity re-pin: per-function save/restore slots grow
  the kernel by +856 B and every app image by +192…+496 B (disk 218 → 220 sectors), so the
  canonical transcript differs in the `disk:` count and `ls` sizes only (`eeaaa1ff…`),
  fetched +217,733 (38,249,750), both runners re-pinned. Wasm module now 307,836 B
  (`ddb4b836…`). The `v0.1.0` tag is unmoved.

### Added — non-blocking `poll_key` syscall 20 + snake self-advance (2026-12-09)

- **ADR-0003 appends syscall 20, `poll_key`** (`OS/kernel/syscall.vl`, `errors.vl`, `libv.vl`;
  ABI/OS contracts bumped v1.0 → v1.1, additive only): returns the queued byte 0–255 or the new
  error −8 `EAGAIN` on an empty queue, never blocks and never touches `DATA` on empty (`kbd_pop`'s
  internal −1 mapped at the syscall layer; both outcomes complete eagerly). Dispatch is appended
  after the frozen 0–19 chain; boot log now reads `syscalls: 0-20`. **Snake** now sleeps then polls
  once per turn: a non-reversal direction key establishes the heading and advances, while empty
  polls, junk keys and reversals keep the heading and self-advance once a heading exists — with no
  heading established (the initial `DIR_RIGHT` reversal guard applies to the first key too) they
  neither establish one nor advance. Apple/tail-vacate/wall/self rules and the frees-before-exit
  paths are unchanged; shell/paint/plasma/vtext keep blocking `read_key`. Three smoke runs pin the
  behaviour: empty-poll walk to the wall (score 0), clean `q` quit, and a no-heading run that must
  never die. Drift founder-accepted before the parity re-pin: every app image +148 B (snake
  +232 B; disk 214 → 218 sectors), canonical transcript `9ecc1704…`, fetched 38,032,017, both
  runners re-pinned. Wasm module now 305,958 B (`082048a4…`). The `v0.1.0` tag is unmoved.

### Added — temp-only register allocator (2026-12-09)

- **The V-lang backend now allocates single-definition temporaries to registers**
  (`Language/vlang/src/backend/regalloc.rs`, post-IR liveness + linear scan at the
  `compile()` seam): caller-saved `t3–t13` only, with multi-def bindings, address-taken
  (`AddrSlot`) values and Call/Syscall/MemCopy-crossing intervals pinned as spills; spill
  slots compact (`frame = 40 + 4·n_spilled + aggregates`), arg-scratch/`LocalSlot` layout
  unchanged, `s0–s5` allocation deferred. `core.ir` is byte-unchanged, `core.asm` was
  regenerated via the golden updater, and all 23 exec fixtures pass unchanged; dropping
  either pin class fails fixtures as expected. Machine observables are neutral by
  construction (`mv`↔`lw/sw` is 1-for-1 — transcript `579cf002…`, fetched 37,933,892 and
  framebuffer FNV identical), so no parity re-pin was needed. The large-frame MMIO
  regression test pins value-before-address ordering against a pressure-spilled truncate
  temp (emit-order mutation fails it). Panel R1/R2/Q1/Q2 + fresh APPROVED. Wasm module now
  303,574 B (`2828cc20…`); workspace 546 passed / 0 failed / 2 ignored; S9 gate 7/7.

### Changed — FS hardening validation (2026-12-09)

- **`fs_init` now rejects ambiguous VBFS images** (`OS/kernel/fs.vl`, additive inside the
  frozen OS §6 layout): duplicate file names, overlapping data extents, `/` in names,
  non-zero bytes after the name NUL, non-zero reserved words (superblock and entry) and
  unknown flag bits each panic `PANIC: fs: …` before the shell spawns. `vrun disk pack`
  now rejects images over the kernel's 2^20-sector limit, so packer-valid means bootable.
  Eight new bad-disk smoke negatives assert exit 1 plus the exact panic string and each
  check is delete-mutation-pinned (the packer cap by a sparse-file mutation). A valid disk
  is unaffected: canonical transcript byte-identical (`579cf002…`), fetched +19,202
  (37,933,892) founder-accepted before the fetched-only parity re-pin. Panel
  R1/R2/Q1/Q2 + fresh APPROVED. Recorded follow-ups: spawn-copy panic after PCB creation,
  `Disk::offset` instance base, kernel `.`/`..` names. The `v0.1.0` tag is unmoved.

### Changed — word-wise `__memcpy` (2026-12-09)

- **`__memcpy` gained an aligned word fast path** (`Language/runtime/mem.s`):
  when `len >= 4` and both pointers are 4-byte aligned it copies with `lw`/`sw`, then falls
  through to the unchanged byte loop for the tail; every other case (short or unaligned)
  uses the byte loop only, so no misaligned word access is ever issued. `len == 0`, return
  value and the no-overlap contract are unchanged. A new `runtime_mem_word` exec fixture
  covers len 0–9 aligned/unaligned/mixed copies with neighbour sentinels, and a
  guard-inversion mutation is pinned to it. Because the runtime is compiled into every
  app, each app image grew 52 B (disk 213 → 214 sectors; the canonical transcript differs
  only in the observable `ls` sizes), fetched +31,766 — founder-accepted before the parity
  goldens were re-pinned (transcript `579cf002…`, fetched 37,914,690 at that point). Panel
  R1/R2/Q1/Q2 + fresh APPROVED. The `v0.1.0` tag is unmoved (`a648f81`).

### Changed — `wait` pid generation (2026-12-09)

- **`sys_wait` now authorises by process incarnation, not bare pid** (`OS/kernel/sched.vl` +
  `OS/kernel/syscall.vl`): generations live in heap arrays parallel to the frozen PCB table
  (`PID_GEN` incremented per spawn, `PARENT_GEN` stamped at spawn, `WAIT_TARGET_GEN` recorded
  when a wait blocks), so a process that reuses a dead parent's pid gets `-ECHILD` on the
  stale child instead of collecting its status. The frozen PCB layout, pid=index+1 numbering,
  ps records and shell=pid 1 are unchanged; no contract change. A regression test
  (`tests/waitgen/` genparent/genchild/genwaiter on an ad-hoc temp disk, so the shipped disk
  is untouched) pins `wait3=-7`; deleting the generation check makes it reap the stale
  status 7. The canonical fetched count moved +2,848 (37,880,076 → 37,882,924; steps
  37,882,952) with transcript (`6217341e…`) and framebuffer (`03b7ea3b…`) byte-identical —
  founder-accepted, parity goldens and current docs updated (same precedent as the
  console-scroll count change). Wasm module now 300,442 B (`937f769d…`). Workspace 545
  passed / 0 failed / 2 ignored; S9 DoD gate re-run 7/7; fresh boot/plasma screenshots
  inspected PASS. The `v0.1.0` tag is unmoved (`a648f81`).

### Added — focused `vmachine` `step_once` unit tests (2026-12-09)

- **The shared runner core's WFI fast-forward, budget precedence, and GPU-drain-error
  outcomes are now unit-pinned** (`Vm/src/lib.rs` `#[cfg(test)]` module only, +277 lines,
  zero shipped-code change — the parity session's R1 follow-up): 9 tests cover the WFI
  fast-forward (deadline reached only via `fast_forward_to_deadline`, `instr_count`
  unchanged), bare-WFI deadlock, budget precedence in both directions (halted/unhandled/
  deadlocked states beat exhausted budgets, while a wakeable suspended machine fast-forwards
  *before* `SliceExhausted` returns), and the GPU drain-error path via a hand-built GPU-only
  bus (exact record and message, submit stays pending). `DeadlockKind::TimerMissing` is
  documented unreachable by construction rather than fake-tested. Three mutation spot-checks
  (budget-first, skip fast-forward, swallow drain error) each fail the targeted tests and
  were undone. Workspace 544 passed / 0 failed / 2 ignored; S9 DoD gate re-run 7/7 with
  transcript/framebuffer hashes and fetched count identical to baseline; wasm module
  unchanged (296,658 B, `b1c80b94…`); fresh boot/plasma screenshots inspected PASS. No spec,
  contract, or shipped-code change; the `v0.1.0` tag is unmoved (`a648f81`).

### Changed — native↔wasm parity golden + shared `vmachine` runner core (2026-12-09)

- **The duplicated vrun/vshow loader, GPU-memory view, GPU drain, and step loop are now one
  shared crate** (`Vm/`, package `vmachine`, no_std+alloc, zero external deps): image
  validate/boot, `GpuMemory`, `drain_gpu`, `step_tag`, and a `step_once` core preserving the
  exact ordering (timer sync → state/WFI handling → caller budget decision → observational
  fetch → step → immediate GPU drain). Wrapper policies stay in the wrappers: vrun keeps CLI,
  `--max-instr` budget, `--trace`-gated fetch, diagnostics/exit codes, PNG frame-out; vshow
  keeps the C ABI, cumulative 400M cap + slice budgets, status-int mapping, trace ring, and
  transcript sync; GPU-drain errors return as data. The dead copies (`loader.rs`, `gpu_mem.rs`,
  `machine.rs`) are deleted.
- **Parity is now pinned in-repo on both sides**: `parity_golden` (native, `Tools/vrun/tests/smoke.rs`)
  and the Node smoke (`Showcase/test/smoke.mjs`) assert identical transcript/framebuffer
  FNV-1a constants and fetched/instr count 37,880,076 on the same canonical script — derived
  and passing on the duplicated code first, then unchanged after extraction. Transcript
  sha256 `6217341e…` and framebuffer sha256 `03b7ea3b…` identical to baseline; wasm module
  now 296,658 B (`b1c80b94…`). S9 DoD gate re-run 7/7 (workspace 535/0/2); fresh boot/plasma
  screenshots inspected PASS. No spec/contract change; the `v0.1.0` tag is unmoved (`a648f81`).

### Changed — GPU console scroll (2026-12-09)

- **Console scroll is one GPU ring submit instead of a 148k-iteration pixel loop**
  (`OS/kernel/console.vl` + `OS/kernel/gpu.vl`): `fb_shift_up` submits SPRITE (640×464 text
  area from VRAM, opaque key — the host snapshots the source, so the overlap is safe) + FILL
  of the exposed 16px band + PRESENT in a single drain, with the previous MMIO pixel loop
  retained verbatim as the pre-`gpu_init` fallback. Measured: canonical script fetched
  220,884,459 → 37,880,076, `hexdump /README` 435,438,137 → 57,987,435 steps, with transcript
  (`6217341e…`) and framebuffer (`03b7ea3b…`) hashes identical to baseline and the wasm
  module now 296,500 B (`00c11a4b…`). S9 DoD gate re-run 7/7 (workspace 534/0/2); fresh
  boot/plasma screenshots inspected PASS. No spec or contract change; the `v0.1.0` tag is
  unmoved (`a648f81`).

### Added — synthetic `vshow` status-path tests (2026-12-09)

- **Terminal status paths 2/3/4/5 pinned by native tests** (`Showcase/vshow/src/lib.rs`
  test module only, no shipped-code change): tiny `vasm`-assembled bare-metal kernels driven
  through `create_from` pin halt-nonzero (2, `li a0, 7; halt`), unhandled trap (3, `ebreak`
  with `mtvec == 0`), and deadlock (4, bare `wfi`) as normal tests, each also pinning the
  post-terminal step no-op; the budget path (5) is an `#[ignore]`d 400M-step tight-loop test
  exercised by an explicit release-profile run (1 passed in 4.86 s, logged). Workspace
  534 passed / 0 failed / 2 ignored; S9 DoD gate re-run 7/7; wasm sha256 unchanged
  (`d1c1d431…`, tests never ship); `Showcase/README.md` Tests section discloses the ignored
  budget test. No Rust logic, spec, or contract change; the `v0.1.0` tag is unmoved.

### Added — stale-OS check in `Showcase/build.sh` (2026-12-09)

- **`Showcase/build.sh` rebuilds a stale OS automatically**: besides the existing
  missing-artifact rebuild, it now runs `bash OS/build.sh` when any non-`.md` input under
  `OS/`, `Language/runtime/`, `Cpu/`, `Drivers/`, `Gpu/`, `Language/vasm/`, `Language/vlang/`,
  `Tools/vrun/` or the root `Cargo.toml`/`Cargo.lock` is strictly newer than
  `build/kernel.vbin` or `build/disk.img` (first stale input logged). Fresh artifacts skip
  the rebuild; docs-only edits never trigger it; running `bash OS/build.sh` first remains
  valid. Verified with logged touch/fresh/missing scenarios (all Node smoke PASS), the S9
  DoD gate re-run 7/7 (531 passed / 0 failed / 1 ignored), wasm sha256 unchanged
  (`d1c1d431…`), and fresh boot/plasma screenshots inspected PASS. No Rust, spec, or
  contract change; the `v0.1.0` tag is unmoved (`a648f81`).

### Fixed — post-tag verification record (2026-12-09)

- **Stale release state corrected**: docs/state still said "`v0.1.0` tag pending
  founder approval" after the founder applied the tag at `a648f81`;
  `docs/activeContext.md`, `docs/ROADMAP.md`, `state/session-state.json` and
  `state/handoff/latest.md` now record the tag as applied (the tag itself is
  unchanged and still points at `a648f81`). The post-tag portfolio/demo-only
  verification re-ran the S9 DoD gate 7/7 on the tagged tree (531 passed /
  0 failed / 1 ignored; smoke transcript `6217341e…`, framebuffer `03b7ea3b…`,
  220,884,459 fetched — identical to S9) and re-inspected
  `s9-clean-boot.png` / `s9-clean-web.png` PASS. No code changed.

## [0.1.0] - 2026-12-09

The complete stack plus the browser exhibit, hardened in S9 (the buffer
session): full gate green from a clean clone, screenshots inspected, docs
finished, demo runbook added. Tag `v0.1.0` is applied on founder approval.

### Added — S9 hardening + demo runbook (2026-12-09)

- **`docs/DEMO.md`**: the 60-second demo script (boot → `ls` → paint →
  plasma → snake), what to say and show, and fallbacks (captured
  clean-clone screenshots, headless `vrun` equivalent) if the demo machine
  misbehaves.
- **Clean-clone proof**: a real `git clone` of the S8 tree (`72d87e0`, no
  `build/`, no `target/`, no `Showcase/dist/`) built and smoked green from
  scratch (`bash OS/build.sh && bash Showcase/build.sh`, Node smoke PASS,
  native transcript sha256 identical to the wasm module's), with browser
  screenshots captured from the clone's own build and inspected PASS
  (`s9-clean-boot.png`, `s9-clean-web.png`).
- **Docs pass**: README status/crate map refreshed to the frozen S9 state,
  `docs/activeContext.md` final state, `docs/ROADMAP.md` status header
  corrected (it still said "S7b complete, next S8"), and this release
  section. No behaviour changed; no failures or flakes were found, so no
  code fixes were needed.
- **Cut list**: reviewed — nothing was ever cut and every never-cut metric
  (browser boot to shell, V-lang→vasm→vCPU path, GPU FILL/LINE,
  deterministic tests, clean-clone quickstart) is met, so all cut-list
  items remain frozen and unapplied.

### Added — S8 browser exhibit (2026-12-09)

- **`Showcase/vshow`** (new workspace member; `cdylib` + `rlib`, `[profile.showcase]` =
  release + `panic = "abort"`): the same machine compiled to `wasm32-unknown-unknown` behind a raw
  C ABI — twelve exports (`vshow_create`, `vshow_step`, `vshow_fb_ptr`/`_len`,
  `vshow_transcript_ptr`/`_len`, `vshow_key`, `vshow_instr_count`, `vshow_trace_ptr`/`_len`,
  `vshow_reset`, `vshow_free`), zero imports, no wasm-bindgen. `build/kernel.vbin` and
  `build/disk.img` are embedded with `include_bytes!`; a failed create leaves its diagnostic in the
  transcript buffer.
- **Step-loop parity with `vrun`**: MTIME synced from `Machine::instr_count` before every step, the
  halted/unhandled-trap/WFI states in the same order, timer fast-forward, the pre-step budget rule,
  the observational fetch for the trace, the CPU step, and the synchronous GPU drain right after a
  `SUBMIT`. The loader's validation, device mapping order and reset state are mirrored in
  `vshow/src/machine.rs`. Evidence: native `vrun` and the wasm module run the canonical script
  `help\nls\ncat /README\nexit\n` to the same transcript sha256 (`6217341e…`) and fetch
  220,884,459 instructions.
- **`Showcase/web/`**: static page with a 1:1 640 × 480 pixelated canvas (the machine's VRAM), a
  UART terminal pane, a whole-line instruction-trace pane, Boot/Reset/Run paint/plasma/snake
  buttons, keystroke passthrough (ASCII, Enter, Backspace, Tab, Escape, arrows), and inline SVG
  architecture docs. No framework, no CDN, no external request after load.
- **`Showcase/test/smoke.mjs`**: Node gate — instantiates with `{}` imports, boots the embedded
  V-OS, feeds the canonical script, asserts the export surface, halt status, prompt and README in
  the transcript, non-background framebuffer pixels, non-zero instruction count, a recorded `halt`
  step, a `goodbye` shutdown, then runs a second instance and asserts byte-identical transcript +
  framebuffer and an identical instruction count (ABI §6).
- **`Showcase/test/screenshot.py`**: Playwright capture of `s8-web.png` and `s8-web-plasma.png`
  with page assertions (prompt, help listing, canvas colours, ≥ 64 plasma colours, no page or
  console errors); fails rather than recording a blank exhibit.
- **`Showcase/build.sh`**: requires/performs `bash OS/build.sh`, checks the wasm target, builds the
  `showcase` profile, assembles `Showcase/dist/`, runs the smoke gate and prints the serve command.

### Changed — S8

- The exhibit pauses stepping after 1 s without console output once the shell has appeared, so
  reading the page does not burn the 400 M-step session budget; any key or button resumes. This is
  a page-level throttle, not a machine change (the step loop is simply not called).
- Root README quickstart/status; `Showcase/README.md` now documents the raw ABI table, status codes,
  the parity evidence, the throttle and the clean-clone commands.

### Fixed — S8

- The canvas is rendered 1:1 (640 × 480 CSS pixels) instead of being resampled by a 638 px column,
  and the trace pane shows whole lines only (no half-clipped top row).

### Added — S7b demo apps + spark pipeline (2026-12-09)

- **paint** (`OS/apps/paint.vl`, slot 1): four deterministic GPU scenes — eight colour bars with
  six nested rectangles, a 64-line centre fan, a four-way sunburst of 96 flat triangles, and a
  procedural 64×64 sprite gallery — one `gpu_submit` + PRESENT per scene, keys `1`–`4`, `q` exits 0.
- **snake** (`OS/apps/snake.vl`, slot 2): a 20×15 board of 32 px cells repainted through the GPU
  ring, timer-paced turns (`sleep`), `w/a/s/d`, a deterministic LCG apple, wall/self hit exits with
  status = score, `q` exits 0.
- **plasma** (`OS/apps/shader.vl` → `build/plasma.spark` → `build/gen/plasma_bytes.vl` →
  `OS/apps/plasma.vl`, slot 3): the fragment shader is compiled at build time with the spark target
  (69 instructions / 276 B) and uploaded through syscall 19; three full-screen 640×480 `SHADE`
  frames with `u0 = tick << 8` and PRESENT per frame, `q` exits 0.
- **vtext** (`OS/apps/vtext.vl`, slot 4): reads `/README` into a heap buffer and paginates 26 text
  rows per page on the framebuffer console (space next page, `q` exits 0).
- **Seven-file disk**: `OS/build.sh` builds the shader + six apps and packs `/shell`, `/paint`,
  `/snake`, `/plasma`, `/vtext`, `/gputest` and `/README` (213 sectors).
- **Shell**: the help text names the app set; bare app names and `run <app>` cover all five apps.
- **Smoke**: OS §10's S7b script (`help\nls\ncat /README\nrun vtext\nq\nexit\n`) with the
  updated help line and the seven-file listing fragments.

### Changed — S7b

- The kernel boot banner says `v-os S7b: boot`; no kernel behaviour changed.
- `OS/fs/README` lists the app set and wraps at 78 columns so `vtext` shows it unwrapped.

### Fixed — S7b

- paint's sprite scene repaints the whole frame before drawing (scenes no longer bleed into each
  other) and lays its sprites out below the terminal header instead of under the text.

### Added — S7a disk, VBFS, GPU driver (2026-12-09)

- **Disk model** (`Drivers/src/disk.rs`): the frozen PIO controller at `0x0070_3000` — LBA/CMD/
  STATUS/SECTOR_COUNT plus the 512-byte DATA window; synchronous commands, out-of-range LBA sets
  the error bit and leaves the window unchanged, reserved commands ignored, no IRQ. Partial images
  are zero-padded to whole sectors; `vrun run --disk FILE` backs it with a host image and a run
  without `--disk` gets a 0-sector device.
- **`vrun disk pack <dir> -o <disk.img>`**: deterministic VBFS builder (OS §6) — 16-byte
  superblock, 64-entry table at sectors 1–4, sector-aligned data from sector 5, files sorted by
  name bytes, `.vbin`-magic files flagged executable, zero-padded tail; rejects >64 files, names
  >15 bytes, `/`/NUL in a name and non-regular files.
- **VBFS kernel driver** (`OS/kernel/fs.vl` + `disk.vl`): `fs_init` copies the table into kernel
  memory, validates every entry and panics on a missing/foreign disk (`PANIC: disk: missing or
  empty`, `PANIC: fs: bad magic`); real `open`/`read`/`close`/`readdir` over absolute `/name` with
  a 16-entry owner-checked descriptor table (fds 3–18), byte-range reads through the sector window,
  `0` = EOF, and `exit` releases the caller's descriptors.
- **Spawn from disk** (`OS/kernel/syscall.vl`): `/name` is looked up in VBFS; the 24-byte header is
  read to a heap scratch and validated (magic/version, `load_addr == slot base`, payload cap, entry
  aligned/inside, `stack_top == base + 64 KiB`, and the file truly holds `24 + size` bytes); the
  PCB is created before the payload is copied straight into the slot, so a full table is `-ENOSPC`
  with no slot written. The S6b embedded app table, `demo`/`crash` and `OS/build/gen/` are gone;
  `/shell` loads from the disk at boot.
- **GPU driver** (`OS/kernel/gpu.vl`): a 128-entry ring in kernel heap with a monotonic HEAD;
  `gpu_submit` copies records + an optional PRESENT and publishes CMD_HEAD/SUBMIT (synchronous
  drain); `gpu_upload_shader` writes a spark program through PROG_SEL/LEN/ADDR/DATA. Apps never
  touch MMIO.
- **Shell** (`OS/apps/shell.vl`): `ls` (readdir + size by read-to-EOF), `cat <file>` and
  `hexdump <file>` added to the S6b command set; `OS/fs/README` ships inside the image and explains
  the stack from inside the machine.
- **`gputest`** (`OS/apps/gputest.vl`, slot 5): uploads a hand-encoded 3-instruction spark program
  (red `PACK`), rejects an invalid slot, submits a deterministic FILL/LINE/TRI/SHADE scene with
  PRESENT through syscall 13, and exits 0; the gate captures its frame.
- **Tests**: 11 disk-device unit tests; `disk pack` CLI tests (sorted image layout, long names,
  65 files, subdirectories, unreadable `--disk`); the committed S7a smoke
  (`tests/boot_smoke.{keys,expect}` + `Tools/vrun/tests/smoke.rs`) now runs
  `help ls cat /README run gputest exit` against `build/disk.img`, and a four-case boot-negative
  test (bad-magic shell, non-slot load address, missing shell, foreign superblock) pins the
  spawn/FS panic paths.
- **Docs**: `OS/README.md` (FS map, driver boundary, syscall table), `OS/kernel/README.md`
  (disk/FS/GPU modules), `Drivers/README.md` (disk registers), `Tools/vrun/README.md` (`disk pack`,
  `--disk`), `Gpu/README.md` (upload flow).

### Added — S6b V-OS syscalls + shell: keyboard, spawn, panic path (2026-12-09)

- **Syscalls 0–19** (`OS/kernel/syscall.vl`), the frozen ABI §3 table: `exit` (ZOMBIE + freed
  slot), `write` (fd 1 mirrored UART+fbcon, fd 2 fbcon only, everything else `-EBADF`), `read_key`
  (blocks in WAITING until keyboard IRQ 1), `yield`, `sleep` (deadline + timer wake), `spawn`
  (embedded images, header-validated like the future FS loader), `wait` (reaps ZOMBIE children,
  `-ECHILD` otherwise), `time`, `alloc`/`free`, `getpid`, `ps` (32-byte records),
  `console_clear`, `meminfo`. Staged deviations are explicit: `open` `-ENOENT`, `read`/`close`
  `-EBADF`, `readdir` 0 (VBFS is S7a), `gpu_submit`/`gpu_upload_shader` `-EINVAL` (driver is S7a).
  Unknown numbers return `-EINVAL`; the trap handler advances `mepc` by 4 (ISA §6).
- **Trap dispatch** (`OS/kernel/trap.vl`) is now a three-cause table: timer IRQ 0, keyboard IRQ 1
  (ack + wake `read_key` waiters) and `ECALL` (cause 11 → `syscall_dispatch`); everything else
  still panics. Blocking syscalls keep `mepc` on the `ecall` so the process re-executes them on
  wake; `sleep` completes eagerly instead.
- **Keyboard** (`Drivers/src/keyboard.rs`, `OS/kernel/kbd.vl`): the `0x0070_2000` model — 256-byte
  queue, STATUS/DATA/COUNT/IRQ_ACK, IRQ line 1, newest-dropped overflow; `vrun run --keys "..."`
  preloads it at boot with `\n`/`\t`/`\r`/`\0`/`\\`/`\xNN` escapes (a usage error otherwise). The
  loader maps the device in every boot; the corpus understands an optional `<name>.keys` companion
  and `tests/conformance/keyboard.s` pins the register semantics.
- **Scheduler** (`OS/kernel/sched.vl`): WAITING/ZOMBIE in use — block, wake (keyboard event, child
  exit, sleep deadline), `exit`/`reap`, slot occupancy from the PCB table, and the S6a switch log
  removed (the shell transcript is the evidence now; it cost ~180 k instructions per line in the
  IRQ).
- **Shell** (`OS/apps/shell.vl`, pid 1, slot 0): `v-os> ` prompt, blocking line input with echo +
  backspace, `help ps clear time echo mem ls run <app> <app> exit`; `ps` dumps `pid state slot
  exit name`, `mem` prints used/free plus an alloc/free round-trip, `run` joins an already-live
  instance instead of failing `-EBUSY`, `exit` prints `goodbye` and `HALT(0)`.
- **`OS/apps/libv.vl`**: the app runtime — wrappers for all 20 syscalls, `puts`/`put_u32`/`put_hex`,
  `strlen`/`streq`, `panic` (message + `EBREAK`). The S6a `lib.vl` (direct UART MMIO) and the
  slot-7 `ticker` app are deleted; its preemption role passes to shell + demo.
- **Embedded apps** (`OS/build.sh`): `shell` (slot 0), `demo` (slot 5, fd-2 banner + `sleep`/
  `yield` lines), `crash` (slot 6, `EBREAK` → the real panic path). Each complete `.vbin` (header
  included) is embedded as a string literal and re-validated at spawn time; the kernel pre-spawns
  shell (pid 1) and demo (pid 2) so `ps` shows both.
- Console: `console_putc_fb` (fd 2) and `console_clear` (syscall 17); byte 8 is backspace (step
  left, blank the cell) so the shell's line editing is visible on screen; `fb_fill`/`fb_shift_up`
  rewritten around address accumulators with a two-word scroll, which took the canonical smoke from
  ~190 M to ~87 M steps and the panic run to ~24 M of its 50 M budget.
- The canonical S6b smoke is committed as `tests/boot_smoke.keys` + `tests/boot_smoke.expect`
  (OS §10) and re-run by `Tools/vrun/tests/smoke.rs`, which builds the kernel through `OS/build.sh`
  and asserts the transcript fragments along with a clean exit.

### Fixed — S6a review round (2026-12-09)

- `vrun lang build --target=spark` rejects `--rt0=kernel` again with a usage error (exit 2, covered
  by `spark_target_usage_errors_exit_two`): S6a made `--rt0=kernel` globally valid, and the spark
  branch had silently ignored it instead of honouring the documented rule.
- `OS/build.sh` enforces the ABI §1 app payload cap (48 KiB − 24) before emitting an embedded image
  and no longer carries the pre-S6a "rt0 lands later" comment.
- `tests/conformance/trap_frame.s` now also proves `sp`, `s0` and a marker GPR survive a timer IRQ
  through the 33-word frame; the kernel/font READMEs no longer assert end-state app or console
  behaviour that S6a does not implement.

### Added — S6a V-OS kernel core: traps, console, heap, scheduler (2026-12-08)

- `Language/runtime/rt0-kernel.s` + `vrun lang build --rt0=kernel`: the kernel entry shim
  (`_start: call kmain`; `HALT 1` if it returns) and the kernel prelude composition
  (`rt0-kernel.s`, `OS/boot/trap.s`, `mem.s`), all embedded with `include_str!` so a kernel build
  is working-directory independent. The `--rt0=kernel` "not implemented yet (S6a)" rejection is
  gone; the CLI test now pins the composed listing (`trap_entry`, `__set_mscratch`, …) and the
  kernel-class header (entry/load 0, stack top `0x000F_0000`).
- `OS/boot/trap.s`: trap entry/exit — swap `sp` with `mscratch` (trap stack top `0x0010_0000`,
  MEMORY-MAP §1), save a 33-word frame (`x0`–`x31`, then `mepc`; identical to OS.md §3
  `saved_frame[33]`), call the V-lang `trap_handler(frame) -> *u32`, restore the returned frame and
  `MRET`; a null return enters the idle `wfi` loop with interrupts enabled. Helpers:
  `__install_trap_vector`, `__set_mscratch`, `__set_mie`, `__disable_irq`, `__get_mcause`,
  `__get_mtval`, `__enter_frame`, `__enter_idle`. Pinned by the new conformance case
  `tests/conformance/trap_frame.s` (3 timer IRQs, frame restored, `HALT(0)`, exit 0).
- Kernel (`OS/kernel/`): `main` (OS.md §2 S6a init order), `console` (UART + fbcon 80×30, scroll,
  1 px cursor; no text-grid buffer — glyphs live in VRAM), `font` (8×16 glyph lookup), `panic`
  (dark-red screen, `PANIC:` on both consoles, `HALT(1)`), `mem` (first-fit 384 KiB heap, 8-byte
  headers with a `0xA5` guard magic, split + coalesce, deterministic self-test), `timer` (10-tick
  slice, ack = MTIMECMP re-arm, low-word carry), `trap` (timer IRQ 0 → ack + schedule; every other
  cause panics), `sched` (heap PCB table, round-robin, first entry, idle).
- `OS/font/font.vl`: the 96-glyph 8×16 console font (ASCII `0x20`–`0x7F`, 16 bytes per glyph,
  bit 0 = leftmost pixel), generated from the public-domain `font8x8_basic` by doubling each row;
  provenance + `gen_font.py` + `OS/font/README.md`.
- `OS/apps/`: `lib.vl` (putc/puts/put_u32/burn) and the two embedded apps — `demo` (slot 5,
  `0x0015_0000`, prints `demo 0..2`, then `HALT(0)` ends the run) and `ticker` (slot 7,
  `0x0017_0000`, `tick <n>`). Both write UART `TX` directly until S6b's syscalls provide fd-1
  mirroring (interim deviation, recorded).
- `OS/build.sh`: anchors the repo root, builds both apps at their slot bases, generates
  `OS/build/gen/embedded.vl` (little-endian header parsed with `od -tu1` + awk, payloads as V-lang
  string literals with escape/size validation), then builds `build/kernel.vbin` with
  `--rt0=kernel --base 0`.
- Docs: `OS/README.md` (actual layout + OS.md §2 stage table + S6a interim deviations),
  `OS/kernel/README.md` (modules, trap frame, scheduler, heap, console, limits), `OS/font/README.md`,
  and the runtime/vrun/vlang README corrections for the kernel prelude.

### Added — S5 vGPU, command ring, spark VM and the spark target (2026-12-08)

- New crate `Gpu/` → `vgpu` (host-I/O-free, `forbid(unsafe_code)`, sole dependency `vcpu`): the framebuffer
  device at `0x0040_0000` (640×480 RGBA, 1,228,800 B) and the GPU register block at `0x0060_0000`
  (control `0x0000`–`0x0FFF`, four 4 KiB spark slots at `0x1000`–`0x4FFF`), implementing
  `vcpu::Device` with byte/half/word register access.
- Command ring: 32-byte records, `TAIL..HEAD` drained in order on `SUBMIT` (synchronous), FRAME_COUNT
  per PRESENT, reserved ops completed and ignored, ring wraparound, a clamped full-ring policy and a
  documented invalid-size/unaligned-base rule. Raster ops FILL, LINE (Bresenham), TRI (integer edge
  functions, top-left rule, winding-normalised, clipped), SPRITE (colour key, all-or-nothing source
  check) and SHADE (clipped rect, one VM run per pixel).
- spark VM (`Gpu/src/vm.rs`): frozen 32-bit encoding, all 18 opcodes with 64-bit intermediates, a
  1024-entry embedded `round(sin(i·2π/1024)·65536)` LUT (`Gpu/src/lut.rs`), integer `isqrt` SQRT and
  the 16.16→8-bit PACK rounding rule; reserved opcodes halt; the 1024-instruction budget is enforced.
- `vlang` spark target (`Language/vlang/src/spark/`): parse-only `vlang::load` (new public loader,
  `analyze` unchanged), a restricted checker for `LANGUAGE.md` §9.1 (one `shade` function, no
  comparisons/control flow/bitwise/pointers/aggregates/globals/imports/syscall/MMIO), fixed-point
  literal range checking, register allocation over `r8`–`r27`, `pack` restricted to the returned
  expression, budget enforcement, span-cited diagnostics, little-endian `Program::to_bytes()` and a
  stable `disassemble` listing.
- `vrun lang build --target=spark -o out.spark` (ABI §5): raw spark words, no header or runtime
  preludes; `--emit=ast|ir|asm` dump the AST, the hex words or the listing; `--base` and
  `--rt0=kernel` are usage errors for spark.
- `vrun run --frame-out FILE.png` (ABI §5): the final VRAM is encoded by a dependency-free,
  byte-stable PNG writer (`Tools/vrun/src/png.rs`: RGBA8, filter 0, stored-deflate zlib, CRC-32 +
  Adler-32) at run end (HALT, budget or error), and the 64-bit FNV-1a of the framebuffer is printed
  for golden tests. The GPU is mapped in every boot; `runner` drains a pending `SUBMIT` through
  `Bus::split_mut` + a RAM/VRAM memory view right after the CPU step that wrote it (spark work never
  advances MTIME).
- `Bus::split_mut(base_a, base_b)` in `vcpu`: an additive accessor returning RAM plus two device
  borrows, for devices that need both at once (the S1 `Memory` doc anticipated it; no bus behaviour
  changed).
- Demo `examples/gpu_demo.vl` + `examples/gpu_shader.vl`: a V-lang program loads the 39 compiled
  spark words through the MMIO window, builds a four-record ring (FILL, SHADE, LINE, PRESENT),
  submits it and checks FRAME_COUNT; the frame is 640×480 plasma with a yellow diagonal, exit 0.
- Tests: `cargo test -p vgpu` 46; `cargo test -p vlang --test spark` 14 (+36 fixtures under
  `tests/spark/`); `Tools/vrun/tests/frames.rs` 4 (compiled words ↔ words embedded in the demo,
  frame determinism, PNG structure, spark CLI usage); 6 PNG encoder tests; one `vcpu` test for
  `split_mut`. Workspace: 486 passed, 1 ignored (golden updater).
- Docs: `Gpu/README.md` (device rules, pinned interpretations, LUT constants), spark section in
  `Language/vlang/README.md`, GPU/frame section in `Tools/vrun/README.md`. `docs/specs/*` untouched.
- Panel round-1 fixes: `spark/check.rs` now flags every non-`shade` function wherever it sits
  (it flagged `functions[1..]`, so `[helper, shade]` blamed `shade`);
  `division_lowers_to_the_signed_div_opcode` pins the exact eight-word `a / b` vector plus the `SUB`
  word for `a - b`; the unreachable `--rt0` branch in `vrun lang build` is gone; `Gpu/README.md`
  states the non-zero-`SUBMIT` rule and the unreadable-record wording, and the spark README notes
  that `--emit=ast` skips the checker.

### Added — S4b V-lang aggregates + execution suite (2026-12-08)

- `Language/vlang/src/backend/{ir,emit}.rs`: the backend now lowers arrays, structs and pointers —
  struct literals (nested, source-order, written field by field into a temporary or directly into the
  destination), local/global/parameter aggregates, field access, `&x`, `*p`, `p[i]` scaled indexing,
  `*p = v` / `p[i] = v` / `p[i].field = v` stores, `u32 ↔ *T` round-trips, typed sub-word
  loads/stores and copy-on-assign (`memcpy` semantics for locals, fields, elements and statics).
  Aggregate parameters/arguments follow ABI §2 (pointer to caller-owned storage); aggregate returns
  remain a clean error.
- IR additions: `AddrSlot`, `AddrLocal`, `Load{ty}`, `Store{ty}`, `MemCopy` and per-function
  `LocalSlot` frame allocations placed after the vreg slots (the S4a frame is byte-identical when a
  function has no aggregates). Recursive layout-aware `sizeof`/`alignof` fixes array-of-struct sizes.
- `Language/runtime/mem.s`: freestanding `__memcpy`, `__memset`, `__strlen`, `__streq`
  (byte-granular, caller-saved registers only, dotted local labels); documented ABI in
  `Language/runtime/README.md`. Aggregate copies call `__memcpy`; `vrun lang build` now prepends
  `rt0-halt.s` **and** `mem.s` (CLI unchanged).
- Tests: `Language/vlang/tests/exec.rs` + 22 data programs under `tests/exec/` (`<name>.vl` +
  exact `<name>.out` + `<name>.exit`, the S2 corpus convention) covering arithmetic edges, control
  flow, recursion, eight arguments, globals, strings, arrays and array parameters, struct literals
  and copies, pointers/`p[i]`, pointer casts, sub-word memory, bools, `sizeof`/`alignof`, nested
  arrays, large copies, linked nodes, static structs and a `--base 0x0015_0000` slot program. The
  suite also runs `examples/fib.vl`, a determinism/hash test (hard-coded aggregate asm FNV) and
  the `__memset`/`__memcpy` ABI; `Language/vlang/tests/backend_core.rs`
  gained aggregate execution coverage and now prepends both runtime preludes.
- `examples/fib.vl`: iterative + recursive Fibonacci, printing `fib(10) = 55` and `rec(10) = 55`
  over the UART and exiting 0.
- Regenerated `tests/backend/core.{asm,ir}` deliberately: local scalar reads now re-canonicalise
  their slot, adding one `sltu` (bool) and shifting the golden's frame by one vreg. No other golden
  changed; all frontend goldens are byte-identical.
- Fixed during self-review: compound assignments through a deref/index/field target resolve the
  target once, so a side-effecting base (`*(next()) += v`, `arr[next_index()] += v`) is not
  evaluated twice; pinned by `compound_assignment_evaluates_the_target_once`.
- Verification: DoD gate 9/9; `cargo test --workspace` = 412 non-doctest tests + 3 doctests
  (415 passed, 1 ignored golden updater); clippy `-D warnings` clean; `docs/specs/`, `Cpu/`,
  `Language/vasm/`, `Drivers/`, `tests/frontend/` and `tests/conformance/` untouched; `vlang` still
  has zero regular dependencies.

### Added — S4a V-lang backend core (2026-12-08)

- `Language/vlang/src/backend/{mod,ir,emit}.rs`: a checked translation unit now lowers to a linear
  IR and then to deterministic vasm. Functions and args per ABI §2 (0–3 in `a0`–`a3`, 4–7 pushed
  arg7→arg4, caller cleans), `fp`-relative spill-all frames (`frame = 40 + 4·nregs`), locals and
  block scopes, `let`/`var`, assignment + compound ops, all scalar unary/binary ops with
  signedness/wrapping and sub-word truncation, casts, short-circuit `&&`/`||`, if/else, while,
  for-range, break/continue, calls and recursion, `const`/`static`/`static mut` globals, deduped
  NUL-terminated string data, and the `syscall`, `mmio_*`, `sizeof`, `alignof`, `unreachable` and
  `HALT` builtins. `compile(unit, checked) -> Compiled { ir, asm }`; `asm` excludes the runtime.
- Frontend API additively exports its existing type tables: `Checked::expr_type(span)` and
  `Checked::type_syntax(span)` (filled from the checker's span-keyed maps). Parser, AST,
  diagnostics and every frontend golden are unchanged; the library stays host-I/O-free and
  zero-regular-dependency (vcpu/vasm/vdev are dev-dependencies of the execution tests).
- Pointers, arrays, structs, aggregate copies and aggregate params/returns are still S4b: they
  return span-cited `backend: … is implemented in S4b` diagnostics, never panics.
- `Language/runtime/rt0-halt.s` (`_start: call main; halt`, a0 = main's status) and
  `Language/runtime/README.md`; `vrun lang build <main.vl> -o <out.vbin> [--base] [--rt0]
  [--emit=ast|ir|asm]` composes runtime + program in one vasm unit and writes the `.vbin`;
  `--emit` prints to stdout without writing an image; `--rt0=kernel` (S6a) and `--target` (S5) are
  rejected with exit 2 rather than faked.
- Tests: `Language/vlang/tests/backend_core.rs` (20 tests, 19 run + 1 `#[ignore]`d golden updater)
  covers golden program-only asm/IR, byte-identical determinism, 4/6/8-argument convention, control
  flow, short-circuit, globals/consts/recursion, string dedupe, casts/sub-word wrap, division,
  bitwise/`!`, mmio + `HALT`, `unreachable`, `sizeof`/`alignof`, void `main`, bool/struct static
  data, clean S4b diagnostics, and a large-frame MMIO regression. It boots `vcpu`+`vdev` directly
  and asserts transcripts/status. `examples/hello.vl` prints `hello from v-lang` and exits 0.
- Fixed during review: `Op::MmioWrite` loaded the device address into `t2` before the value, so a
  value slot outside the 12-bit range clobbered `t2` and the store silently targeted the stack; it
  now loads the value first. The regression test fails on the old order (empty transcript) and
  passes on the fix.
- Verification: DoD gate 6/6; `cargo test -p vlang` = 169 executed (136 lib + 13 frontend + 19
  backend + 1 doctest); workspace 408 non-doctest tests + 3 doctests; clippy `-D warnings` clean.
  `docs/specs/`, `Cpu/`, `Language/vasm/`, `Drivers/` and the frontend goldens are untouched.

### Added — S3 V-lang frontend + golden diagnostics (2026-12-08)

- `Language/vlang` (package `vlang`, workspace member; lib + `vlang` bin; zero dependencies,
  `#![forbid(unsafe_code)]`): a strict, fully-diagnostic frontend for the frozen v1 language —
  lexer with byte spans, recursive-descent parser for the §4 EBNF (precedence climbing, struct
  literals, `sizeof`/`alignof` type forms, attributes, dangling-brace rule, per-statement
  recovery), depth-first import resolution (dedupe by canonical path, cycle + depth errors, one
  global namespace), name resolution, constant folding (`sizeof`/`alignof`, `&static`, cycles,
  §5 wrap/div-by-zero rules), type checking (strict no-implicit-conversion, literal adaptation,
  pointer/array/struct rules, ABI §2 aggregate parameters and aggregate-return rejection),
  struct layout, entry validation for `--rt0=halt|kernel`, and `check`/`emit-ast` with exit codes
  0/1/2.
- The library is host-I/O-free: roots are passed as `SourceText` and `import` resolution goes
  through the injected `SourceProvider`; only `src/main.rs` touches the filesystem. `emit-ast` is
  a canonical dump (files in DFS order, imports by `(importer, path)`, items by name in byte order
  with a `(name, file)` tiebreak) and is byte-identical across runs and processes (FNV hash +
  golden).
- Golden suite `tests/frontend/`: 10 valid programs (`ok/minimal.vl` is the canonical gate
  fixture, plus a diamond import graph and a `#[shader]` function), 39 error fixtures with 37
  `.expected` prefix diagnostics (one line per rendered diagnostic, notes included), and 2 AST
  goldens (single- and multi-file). Unit tests cover the lexer, parser and every sema pass; the
  integration harness also pins exact layouts/constants, import order and dedupe, the depth cap,
  the real filesystem provider, kernel/halt entry rules and CLI exit codes 0/1/2.
- `Language/vlang/README.md` records every silent or ambiguous reading of §2–8 (array lengths
  accept a single `const`, struct definitions require the EBNF's trailing comma, `HALT(status:
  i32)`, parenthesized lvalues rejected — pointer field writes are `p[0].field`, `\"` is
  string-only, aggregate returns rejected, bool comparisons rejected, global arrays
  uninitializable, `emit-ast` is halt-mode only, etc.).
- Brief errata recorded in this session: task 5's "array literals" do not exist in the §4 grammar
  (the syntax is rejected with a golden); the S4a `li via ADDI` erratum still stands (vasm emits
  `LUI`+`ORI`).
- Verification: DoD gate 5/5 (the three brief commands + clippy `-D warnings` + the workspace
  suite); `cargo test -p vlang` = 139 (125 lib + 13 integration + 1 doctest); `cargo test
  --workspace` = 379 (S2 240 + vlang 139); clippy clean; `Cpu/` and `docs/specs/` byte-identical.
- This closes the S3 work-in-progress described in the S2-audit entry below: that snapshot was
  taken mid-session; the final tree is green.

### Changed — S2 audit (2026-12-08)

- S2 verified closed at `c3d6649` rather than rebuilt (the kickoff was one phase stale). A clean
  detached worktree re-ran the brief gate (7/7), the 240-test workspace suite, clippy, the
  `hello, vcpu` transcript byte check and the 9-case corpus; `Cpu/` and `docs/specs/` are untouched
  by that commit.
- Recorded the unfinished S3 frontend burst that was sitting uncommitted in the working tree:
  `Language/vlang` (lexer/AST/parser implemented and unit-tested; sema mid-implementation) and 47
  `tests/frontend` fixtures with no `.expected`/`.ast` goldens. At the 03:58 snapshot the frontend
  suite failed 9/10 while 65 library unit tests passed; by 04:03 the sema stub had been replaced and
  the crate was mid-refactor (14 compile errors). The writer is live. The WIP is left uncommitted for
  the S3 session; workspace-wide test runs are red until then.

### Added — S2 assembler, devmodels and CLI (2026-12-08)

- `Language/vasm` (package `vasm`, workspace member): `no_std` + `alloc`, no `unsafe`, zero deps.
  Two-pass assembler with a layout fixpoint, labels, constant expressions with a documented
  precedence table, all v1 directives (`.org/.align/.byte/.half/.word/.space/.ascii/.asciz/.equ/
  .set/.include/.global`), every pseudo-instruction, and exact `li`/`la` expansion as `LUI`+`ORI`
  (ORI omitted when the low 12 bits are zero — brief erratum honored, ISA §9/ADR-0002).
  `--base` biases labels and `.org`; the header carries final addresses; `.include` resolves only
  through an injected `IncludeResolver` (depth 16, cycles rejected); diagnostics are
  `file:line:col`. `.vbin` encode/decode lives here too.
- Disassembler in `vasm`: every defined encoding renders to text that re-assembles to the identical
  word (property-tested across all formats and CSR forms), branches/jumps print signed byte offsets,
  reserved encodings render as `.word`, trailing bytes as `.byte`.
- `Drivers/` (package `vdev`): `no_std` UART console model (TX transcript sink, STATUS reads `0b01`, CTRL reset
  `0b11`, disabled writes dropped, wide writes transmit the low byte) and timer model (`MTIME` from
  retired CPU instructions divided by the tick size plus a WFI tick offset, `MTIMECMP` halves that
  re-arm on write, level IRQ line 0, `fast_forward_to_deadline` WFI hook that preserves the
  instruction time base) — both implementing `vcpu::Device`.
- `Tools/vrun` (package `vrun`): `asm`/`disasm`/`run`/`test` with `--base`, `--headless`,
  `--max-instr`, `--tick-instrs`, `--trace`, `--transcript`; frozen-but-unimplemented flags
  (`--window`, `--frame-out`, `--keys`, `--disk`) are rejected instead of ignored; `lang`/`disk`
  report usage errors. Loader validates magic/version/length, RAM bounds and the kernel/app/generic
  class caps, then copies into zeroed RAM and sets `pc`/`sp`/`a0`.
- Deterministic run loop: timer synced per retired instruction, machine-step budget, HALT status
  exit codes, unhandled-trap and deadlock diagnostics with pc/steps, transcript capture (also on
  failure), and an instruction trace format.
- Conformance corpus `tests/conformance/` (9 cases: hello, arith, mem, pseudo, trap, uart, csr,
  timer, timer_tick) with exact `.out` transcripts and `.exit` codes; `vrun test` runs them all. `tests/asm/
  hello.s` writes `hello, vcpu\n` and halts 0.
- READMEs for `Language/vasm/`, `Drivers/` and `Tools/vrun/` documenting syntax, semantics and
  contracts; workspace members extended in `Cargo.toml`.

### Fixed — S2 panel round 1 (2026-12-08)

- UART `STATUS` bit 1 is reserved and now reads 0 (`0b01` total) per `MEMORY-MAP.md` §6; the unit
  test, `tests/conformance/uart.s` and the READMEs were corrected together.
- WFI fast-forward no longer falsifies the retired-instruction count: the timer grants a separate
  `tick_offset`, so ticks after a wake still cost `tick_instrs` instructions. Covered by
  `timer::tests::fast_forward_keeps_the_instruction_time_base` and `tests/conformance/timer_tick.s`.
- `li`/`.word` range-check to 32 bits; `.org`/`.align`/`.space` operands must be constant; a
  `label - label` expression evaluates to a constant byte distance (so `.space (end - start)` works);
  expression nesting is bounded at 64 levels; `.align` diagnostics distinguish non-power-of-two from
  the 2^20 limit; `.include` depth and cycles are covered by tests.
- Evidence commands in the handoff use one test filter per invocation; the `--base` and `.include`
  smoke fixtures live in `tests/smoke/`.

### Changed — workspace (S2)

- `Cargo.toml` workspace members now include `Drivers`, `Language/vasm` and `Tools/vrun`;
  `Cargo.lock` records them. `Cpu/` (package `vcpu`) is byte-identical to the S1 close.
- Gate for S2 is 8 commands: the brief's 7 DoD commands plus
  `cargo clippy -p vasm -p vdev -p vrun --all-targets -- -D warnings`.

### Added — S1 vCPU core (`vcpu`, 2026-12-08)

- `Cpu/` crate (package `vcpu`, workspace member): `no_std` + `alloc`, no `unsafe`, no
  dependencies — a deterministic machine core for frozen ISA v1, host-I/O-free.
- Decoder/executor for every format (R/I/U/S/B/J) and every opcode: ALU incl. `MUL`/`DIV`/`REM`
  edge cases, LUI/AUIPC, JAL/JALR, six branches, loads/stores, ECALL/EBREAK/MRET/WFI/HALT, CSR ops.
- Trap engine: `mtvec` direct vectoring with low-bit masking, mepc/mcause/mtval/mstatus sequencing,
  causes 1–7/11, cause 2 for taken misaligned control transfers, cause 1 fetch faults, `mtvec==0`
  unhandled stop.
- Interrupts: sampling between instructions (`mstatus.MIE & mie & mip`), lowest-line priority,
  runner-injected lines OR-ed with device levels; WFI suspend/wake/deadlock state; HALT status `a0`.
- Bus: 4 MiB RAM at 0, `Device` regions with map validation, typed device access, `Memory` trait,
  little-endian 8/16/32-bit accesses, access faults; `TestDevice` write recorder + IRQ lines.
- Public API: `Machine::{step, run_until, gpr/set_gpr/gprs, pc/set_pc, instr_count, state, bus,
  csr/set_csr, set_irq_line, wake_condition}`, deep `Clone` snapshots; `State`, `StepResult`,
  `RunStop`, `RunReport`.
- 168 conformance vectors (alu 42, control 23, memory 23, system 59, bus 21) + 1 doctest;
  `Cpu/README.md` documents the API, the nine pinned interpretations and the commands.
- `Cargo.lock` for the workspace (only `vcpu`).

### Audited — S1 verification pass (2026-12-08)

- Re-verified the S1 brief against ground truth in a fresh session instead of re-implementing it:
  `Cpu/src/*` is byte-identical to `3366e43` (`git diff -- Cpu/src` empty), the DoD gate passes 4/4,
  and the suite is 168 vectors + 1 doctest.
- Added five conformance vectors for clauses the panel found untested: `CSRRC` with `rs1 = r0`,
  the `CSRRSI` set path (`uimm4 != 0`), `CSRRCI` with `uimm4 = 0`, the U-format reserved bit 20 on
  `AUIPC` (previously covered only through `LUI`), and a device mapped exactly at `ram_size()` —
  the RAM→VRAM adjacency `MEMORY-MAP.md` §1 depends on.
- Mutation-checked the adjacency vector: `base < ram.size()` → `<=` panics at
  `Cpu/tests/bus.rs:48` (the `map(..).unwrap()`); the mutation was reverted and the tree verified
  clean.
- Documented the honest limit of the two CSR no-write vectors: v1 CSR writes are value-idempotent
  (`old & !0 == old`), so they pin `rd = old` rather than the suppressed write itself.
- Panel: R1/R2/Q1/Q2 APPROVED, R1 and R2 re-reviewed APPROVED on the new vectors; one fresh
  confirmation lane returned CHANGES_REQUESTED on EOL count drift (docs said 163), fixed here.

### Fixed — S1 panel (2026-12-08)

- `run_until` could spin forever when a guest traps into an `mtvec` outside RAM (fetch fault →
  same `mtvec`, no instruction fetched): the budget now counts machine steps (fetch attempt,
  faulted fetch, interrupt entry, WFI-wake retire), while `RunReport::executed` stays fetch-only.
  Found by the R2 lane, fixed, regression-tested and re-reviewed APPROVED.

### Changed — S0 revision (2026-12-08)

- Contract v1 revised after the 4-lane S0 panel (ADR-0002): `li/la` expand via `LUI`+`ORI`;
  control-transfer alignment traps are cause 2; `EBREAK`+`mtvec==0` stops the runner; `WFI`
  wake/deadlock rules pinned; `HALT` carries a full 32-bit status; `a1` is a secondary result
  register; `--base` biases labels; loader enforces class caps.
- Memory map: kernel stack `0x000E_0000–0x000E_FFFF` (top `0x000F_0000`), separate trap stack
  `0x000F_0000–0x000F_FFFF` (top `0x0010_0000`), heap 384 KiB; tick counts retired CPU instructions.
- ABI: syscalls 16–19 (`readdir`, `console_clear`, `meminfo`, `gpu_upload_shader`), `gpu_submit`
  PRESENT flag, `ps` fixed 32-byte records; absolute `/name` paths; no argv in v1.
- OS: single `_start` from `rt0-kernel.s`, staged init (S6a/S6b/S7a/S7b), fd 1 mirrored to both
  consoles, 8×16 font asset, VBFS `reserved u32`, spawn header/slot validation.
- Language: `sizeof`/`alignof` are grammar special forms; spark v1 is straight-line arithmetic only;
  `PACK` converts 16.16 channels internally; spark math uses 64-bit intermediates with 32-bit store.
- Sessions: S4/S6/S7 split into S4a/S4b, S6a/S6b, S7a/S7b (11 build sessions + S9 buffer);
  every DoD gate made constructible (temp dirs, expected-exit wrapping, fixtures, all app runs).

### Added — S0 (planning, 2026-12-07)

- `docs/NORTH-STAR.md` (draft for founder sign-off) and `docs/ROADMAP.md`.
- Frozen v1 contracts: `docs/specs/ISA.md`, `docs/specs/MEMORY-MAP.md`,
  `docs/specs/ABI.md`, `docs/specs/LANGUAGE.md`, `docs/specs/OS.md`.
- Session briefs S1–S9 in `docs/sessions/`, each with a runnable DoD and kickoff prompt.
- `docs/adr/0001-stack-decisions.md` recording the S0 architecture decisions.
- File-based memory skeleton: `state/session-state.json`, `state/handoff/`,
  `docs/activeContext.md`, `scripts/gates/task-gate.sh`.
- Workspace scaffold: root `Cargo.toml`, area directories with ownership READMEs.
