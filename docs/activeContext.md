# Active context — VL Stack

## Current

- **Frontend polish: perf + architecture revamp + human copy (2026-12-12):** alignment audit ran first (counter
  10→0, EOL 1). Perf (`web/app.js`): 100k slices/10 ms deadline, per-vsync render, Uint32 fb hash, skip-unchanged
  canvas/DOM, trace cache, delta-append transcript. Measured: idle 60.3 fps + snake 60.2 fps clean (0 long tasks);
  **plasma 7.8→21.5 fps — NOT 60fps**: proven floor is one atomic 65–94 ms synchronous SHADE drain per guest frame
  (~300k instr cadence, `perf-plasma-breakdown.log`); founder accepted floor + disclosure, ADR split-drain not
  authorized. Architecture revamp: Figure 1 relabelled (build-time toolchain / vshow hosts whole machine) + four
  spec-verified flow strips (Boot/Syscall/GPU/Browser-compile-outside lane). Human copy pass all pages + READMEs
  (em-dashes 105→12 across pages, 573→574, GPU verbs unified, glossary cut, Showcase TL;DR). Gate 9/9 final,
  pins unchanged; `screenshot.py` unchanged PASS; vision PASS ×3. Panel R1/R2 APPROVED, Q1/Q2 conditional
  discharged (EOL disclosure + founder waiver), closures on final tree.
- **Strata rename + Figure 1 + Learn (2026-12-12):** founder pick **Strata** (Atlas reserved, Vulcan rejected) —
  display-only sweep (wordmarks/titles/meta, root + Showcase READMEs, NORTH-STAR title line only; internal
  `vcpu`/`vlang`/`v-os` unchanged). Designer lane redrew Figure 1 in `variants/default/` (lab-bench, 16/16 labels
  byte-identical to HEAD) and built `learn.html` (CPU→GPU→Language→OS→Toolchain from S1–S8 history, try-it
  `?app=`/`#compile`, canonical numbers only); adopted cmp-identical to `web/` (6 pages now). `variants2-shots
  --variant default` PASS pre/post rename (overflow 0); gate 9/9 final tree pins unchanged (41,159,421/
  `92d2be68…`/953,067 `c6c43a8f…`/574/0/2); `screenshot.py` unchanged PASS; vision PASS top+fullpage
  (architecture `e42074ca…`, learn `98544635…`). Panel R1 APPROVED + R2/Q1/Q2 closure APPROVED + fresh APPROVED
  (README six-page fixes + discharge logs). Counter **10** — alignment audit DUE next session start. LICENSE
  still founder pick. EOL: commit + push `main` only, then `gh repo rename strata`.
- **Published + residuals fixed (2026-12-12):** public repo **github.com/ibraramin/vl-stack** created,
  `main`+`v0.1.0` pushed (fix commit pushed main-only at EOL; **no LICENSE file** — Cargo.toml declares
  MIT OR Apache-2.0, texts owed founder pick). NORTH-STAR Current stage edited at founder direction
  (post-v0.1.0; rest untouched). Fixes: capture.mjs (dup-dump throw, trim, named diff labels, per-pid
  check frames; concurrent PASS), SLOT_COUNT→MAX_PROCS kernel byte-identical, Disk write8/16 base fix
  + test (wasm re-pin 953,067 `c6c43a8f…`, workspace 574/0/2), __memcpy over-read closed via RAM_END
  fault-placement cases (mutant traps mtval 0x400000), K probe no-clip (no fix needed). Gate 9/9;
  panel R1/R2 APPROVED + Q1/Q2 closure APPROVED + fresh APPROVED-cond-EOL. Counter **9** — alignment
  audit due next session start (≥10 rule / founder call). Naming thread open (Greco-Roman shortlist
  in handoff). Site served :8001 during session (200s persisted).
- **Round-2 `default` ADOPTED as shipped frontend (2026-12-12):** founder picked default ("leagues better")
  + width fix + final README/package + brag redo. Width cause was a design cap, not display scaling:
  `.wrap min(1180px,…)` = 61% of 1920px viewport → fixed to `min(2048px,100%-4rem)` + `#screen width:100%`
  (measured shipped dist: 96.7%@1920, 80%@2560, canvas fills frame). Default's upgrade isolated:
  packet freedom vs round-1 lock, one lab-bench material system, dark-only machine surfaces, ch-capped
  prose on fluid grids, real IA (Proof page, fact strip). Adoption: 5 pages+css cmp-identical to
  `variants/default/`; `screenshot.py` PASS with zero edits; gate 9/9 pins unchanged
  (41,159,421/`92d2be68…`/`dc04526f…`); brag recapture byte-identical; READMEs finalized multipage;
  panel R1/R2/Q1/Q2-closure/fresh APPROVED. Counter **8**. Burst closed — next session fresh, founder pick only.
- **Frontend bake-off ROUND 2 built, none adopted (2026-12-12):** founder corrected round 1 (ground-up
  multi-page, not a reskin) + decisions (multi-page files, live-launch cards, facts locked/copy free,
  archive round 1). Round 1 → `variants-round1/` (R100 renames); shared enabling change shipped
  `app.js` `?app=` autostart (whitelist, pending-run replay; probe+vision PASS); `PACKET.md` = same
  starting point (locked facts/honesty/minimum pages index+architecture+language+programs, design free,
  6/9 invented proof). 9 fresh designer lanes built disjoint folders; byte-identical app.js/wasm copies
  removed in reconcile. `variants2-shots.py` **PASS 9/9** (exact id=, preset, ?app= click-through, link
  crawl, live boot/plasma/compile, overflow ≤1 all pages); vision live-sheet **PASS 9/9** (pre-boot
  caveats recorded: design-studio contrast, hero-first fold). Shipped `web/` html+css untouched, gate 9/9
  pins unchanged (41,159,421/`92d2be68…`/`dc04526f…`). Panel R1/R2/Q1 APPROVED + Q2 closure + fresh APPROVED.
  Counter **7**. Next: founder picks a winner; adoption separate+gated.
- **Frontend bake-off built, none adopted (2026-12-11):** founder asked to de-slop the frontend with 9 renditions
  (default + anti-slop/avoid-ai/broom/design-studio/frontend-design/hallmark/impeccable/taste; skills located at
  `~/Opencode/Designing/skill-bakeoff/vendor/`). `Showcase/variants/BRIEF.md` locks anatomy + verbatim honesty copy +
  full JS id contract; 9 parallel designer lanes built their folders manual-first (conflicts brief-wins, logged).
  Reconcile sweep: ids/preset byte-identical/honesty present/zero external in all 9. Extended harness
  (`Showcase/test/variants-shots.py`: boot+plasma+live compile click+mobile post-boot overflow) caught a real
  design-studio pane-growth defect ("#compile-run never stable") — lane-fixed with definite pane heights, re-verified;
  harness3 **PASS 9/9**. Vision rounds 1–3 **PASS 9/9** (framing FAILs closed by recapture; avoid-ai≈default flagged
  near-duplicate as bake-off data; minors: hallmark 390 trace half-cut, taste below-fold controls, fd internal SVG
  scroller — fix-on-adoption). Shipped `Showcase/web/` **untouched, no winner adopted**; gate 9/9 pins unchanged
  (fetched 41,159,421, `dc04526f…`). Panel R1/R2/Q1 APPROVED + Q2 closure APPROVED + fresh APPROVED. Counter **6**.
  Next: founder picks a winner (browse `/var/tmp/opencode/variant-sites/<name>/` or contact sheet), adoption is separate.
- **Brag assets regenerated (2026-12-11):** founder pick (brag regen) + plan GO: baseline logged,
  `Showcase/build.sh` reproduced wasm 953,083 B `dc04526f…` exactly, then deterministic
  `capture.mjs` regen completed first-try (plasma distinct 3/3; no driver fix, stop-clause not
  triggered): hero.gif 85f/8.5s **479,693 B `74b8b018…`**, tour.mp4 750f/75.0s **684,094 B
  `a691424e…`**, hero-poster.png **326,334 B `92c289c3…`** (was 378,820/604,537/328,289 B from Dec 10).
  Capture `--check` PASS 26/26 golden untouched; README "75-second" verified vs post-regen ffprobe
  75.000000 → conditional edit correctly not taken; guest pins unchanged (fetched **41,159,421**,
  transcript `92d2be68…`); workspace **573/0/2**; gate **9/9** single log; vision PASS x4 chapters
  (poster/gif plasma, paint @30s, snake @58/62s after @68s Exit-card timestamp miss); panel
  R1/R2/Q1 APPROVED + Q2 closure APPROVED + fresh APPROVED. Alignment counter **5**. Next is founder pick only.
- **Showcase bug fixes landed (2026-12-11):** founder-reported paint/snake/plasma/gputest/edit/budget issues
  diagnosed+measured+researched first (snake turn 15–20k steps warped by WFI fast-forward; plasma exactly
  3 frames; Ctrl+N/S browser-reserved; budget burned at page speed), then fixed: page-side snake governor
  ~120k steps/s **gated on first `score: 0`** (banner-gate froze init — probe-caught, fixed), plasma
  loops until `q`, kernel `console_clear` GPU FILL fast path (`fb_fill_gpu`, CPU fallback pre-init —
  per-frame CPU clear was ~9M steps), edit F2/F4 + clickable New/Dump buttons + canvas click-focus,
  hint line + pacing caption, progress-based idle activity. Paint/gputest are by-design (4-scene gallery
  keys 1–4; one-shot) — hint text only. Founder Option-A drift (sole-cause substitution-proven):
  plasma 11890→11825 B, edit 23186→23178 B, fetched **41,159,421**, transcript `92d2be68…` /
  FNV `0x423f3b226c18f379`, FB `0xba873e6cb925b2e5`, disk 270/8, capture golden re-pinned 5 lines x2,
  wasm **953,083 B `dc04526f…`**; workspace **573/0/2**; browser probe PASS (snake wall-death 2.9s paced,
  plasma 85 frames/6s, edit F2/F4/button dump); gate **9/9** single log; vision PASS x3.
  Alignment counter **4**. Next is founder pick only.
- **P3 panel nitpicks landed (2026-12-11):** founder pick (tidy-up) + plan GO + Q1 ratification:
  all 5 recorded nitpicks closed — `MAX_STEPS` doc "~120M" → pinned fetched 41,165,547 (asserted both
  smokes) / steps 41,165,580; host classification test wasm32-guarded (`cfg!` mem_len premise);
  `compile.rs` `:289` cite → symbol anchor; `smoke.mjs` kernel-OOB site-word assert (mutant-killed,
  exactly 1 FAIL) + disk-OOB comment corrected twice per R1 code-order arithmetic (kernel vec before
  disk check; measured boot growth is post-recovery); `screenshot.py` committed triple-click compile
  regression (count==1 + halted exit 0; dedupe-isolation limitation in-code). Wasm sha moved
  `a4899b2a…` → **`ed05a357…`** at identical 952,131 B (line-shift panic metadata; byte-stable
  rebuilds); plan's stop-and-report clause was not honored before the README re-pin — Q1
  CHANGES_REQUESTED on process, **founder RATIFIED** (recorded in handoff/state/CHANGELOG).
  Guest pins unchanged (41,165,547 / `6a3463d8…` / FB `0xf1dcfcf9…` / disk 270/8 / golden PASS);
  workspace **573/0/2**; final single-log gate **9/9** (`p3nit-gate-final.log`, restart-split first
  run superseded); vision PASS (png `c7e3b37e…`, identical across captures); panel round 1 R1/R2
  APPROVED + Q1/Q2 CHANGES_REQUESTED closable → closure re-runs R1/Q1/Q2 + fresh **APPROVED**. Alignment counter **3**.
  Next is founder pick only (capture-gate residuals, K page probe, deferred-hardening list).
- **P3 panel residuals landed (2026-12-11):** founder re-pick P + GO + autonomous
  proceed pre-approved (asleep): `copy_in` per-site caps (kernel =
  `vmachine::KERNEL_MAX_PAYLOAD` 512 KiB referenced, disk 1 MiB deliberate
  vshow-only limit documented, source 64 KiB existing; `CopyInError`
  TooLarge/OutOfBounds with distinct "exceeds maximum" diags, -1/7 unchanged,
  zero-len preserved), exact sorted 25-export asserts in both Node smokes,
  disk-OOB (+16 MiB ptr) + in-bounds kernel/disk-cap + oversized-source Node
  negatives, `app.js` `compileInFlight` guard + instantiate-promise dedupe.
  Mutants killed (cap-bypass → 3 FAILs; export-omission → FAIL); double-click
  probe PASS (1 instantiation on triple-click; limitation recorded — does not
  isolate the flag from promise dedupe). Wasm-only re-pin
  **952,131 B `a4899b2a…`**; guest pins unchanged (41,165,547 / `6a3463d8…` /
  FB `0xf1dcfcf9…` / disk 270/8 / capture golden PASS); workspace **573/0/2**;
  gate **9/9** final tree; vision PASS ×2; panel R1/R2/Q1/Q2 + closure re-runs
  (explicit compile.rs arms, host classification test) + fresh APPROVED.
  Alignment counter **2**. Next is founder pick only (K deprioritised; P3
  nitpicks optional).
- **Alignment audit landed (2026-12-11):** founder pick audit-first-defer (council 1–1:
  A=P/R1, B=K/R2; synthesis audit-first-then-P-default) + GO, autonomous proceed
  pre-approved: audit ran first (10th session since 2026-12-10; counter reset 10 → 0,
  EOL 1; last_alignment_audit 2026-12-11). Metrics 1–5 met at v0.1.0 and still met;
  NORTH-STAR S1 lag flagged untouched; ROADMAP accurate, cut list never applied.
  K measurement: native guest FB (`vrun --frame-out`, `/var/tmp/opencode/audit-k-probe.log`)
  x=0 lit=18 — guest unclipped; the ~1px clip is browser canvas fractional-scaling
  presentation (P0-crop attribution; probe measures guest half), so the guest ADR/COLS
  route is disproportionate (deprioritised further; optional page-side probe only on
  founder call). P measurement: shipped `copy_in` maxima kernel 72,603 B / disk
  138,240 B / source pre-capped 65,536 B — contract maxima are higher (disk guest
  accepts 512 MiB of sectors), so a cap must be chosen vs contract bounds or as a
  deliberate new limit (R1 closure). Recommendation: P3 panel residuals as the
  next-session default; K-vs-P re-pick at fresh session. Zero code/pin/contract/tag change.
- **Bare-pid wait ADR-0004 landed (2026-12-11):** founder pick 1 + Option A GO
  (oracle devil's-advocate: document-only strongest, spawn-`a1` unworkable since
  `syscall()` returns only `a0`): append-only syscall 21 `wait_gen` (exact generation;
  mismatch/gen<1 → −7 immediately, never blocks; blocked frames re-execute the ECALL
  rechecking gen) + 22 `pid_gen` snapshot query; syscall 9 unchanged binding the current
  holder; ABI/OS v1.1→v1.2 via ADR-0004 (MEMORY-MAP v1 untouched); shell `run_app`
  migrated to `pid_gen`+`wait_gen`, ps-scan reap stays legacy `wait`. Sleeping-fixture
  same-parent test proves `stale=-7` before the child marker and `current=9` after it
  (block path deterministic), plus `same=1`/`badgen=-7`/`free=-7`; poll probe unknown
  moved 21→23. Drift measured +227,780: fetched **41,165,547**, transcript `6a3463d8…` /
  FB `0xf1dcfcf9…`, disk 270/8, wasm 951,497 B `e733ff58…`, capture golden 9/26 lines
  re-pinned; workspace **572/0/2**; gate3 **9/9**; vision PASS; panel R1/R2/Q1/Q2
  APPROVED + R1/R2 closure re-runs APPROVED + fresh APPROVED. Alignment counter **9**.
  Next is founder pick only (kernel gutter; P3 panel residuals).
- **P3 alloc-export hardening landed (2026-12-11):** founder delegated the pick
  ("Whatever you think is best" among P3 hardening / bare-pid ADR / kernel gutter)
  and GO'd the presented plan: picked P3 (only live failure mode). `checked_range`
  bounds-validates `copy_in` (null/u32-overflow/OOB; zero-len preserved; host
  fail-closed) → `vshow_create` -1, `vcompile_run` status 7; `app.js` compile panel
  runs on a second lazily-instantiated compile-only instance (trap discards +
  respawns; machine untouched; scratch retained, no alloc export). Orchestrator
  probe caught + fixed an `instantiate(Module)` result-shape bug (`app.js:709-711`)
  that Node smokes cannot see. Mutants: validation bypass → RuntimeError traps
  exit 1; forced compile panic → contained, machine survived, compile respawned;
  both restores reproduced wasm **945,681 B `812e6963…`** (the only canonical
  change). Guest pins unchanged (40,937,767 / `7c9f140c…` / FB `0x7c3286993036d665`
  / disk 265/8); workspace **571/0/2**; gate **9/9** (`p3-gate.log`); vision PASS
  (`p3hard-vision.txt`, png `b40ae799…`); panel R1/R2/Q1 APPROVED + Q2 closure
  APPROVED + fresh APPROVED. #4/#7 still accepted-as-documented. Alignment counter
  **8**. Next is founder pick only (bare-pid wait ADR, kernel gutter).
- **P4 residuals #6+#8 cap-export landed (2026-12-11):** founder delegated the pick
  ("Choose whatever you think is best" among P3 alloc hardening / P4 residuals /
  bare-pid ADR / kernel gutter) and GO'd the presented plan: picked #6+#8 only.
  `vshow_max_steps()` export in `Showcase/vshow/src/lib.rs` (session-independent,
  returns `MAX_STEPS`; surface twelve→thirteen) + status-5 wording "machine-step
  budget"; `app.js` meter sources `SESSION_CAP` from the export post-instantiate
  (percent BigInt `floor(count*100/cap)`, pre-boot literals documented placeholders);
  `smoke.mjs` pins `400_000_000n` (named FAIL if missing, closure), host test pins
  pre-session value (closure); README/index.html counts + wasm re-pin **944,402 B
  `c8918f1c…`** (+46 B, the only canonical change). Guest pins unchanged
  (40,937,767 / `7c9f140c…` / FB `0x7c3286993036d665` / disk 265/8); workspace
  **570/0/2**; mutant `MAX_STEPS-1` failed smoke + live meter probe, restored
  byte-identical; gate **9/9** (`p6-gate1.log`) + closure re-verification; vision
  PASS (meter `82,973,448 / 400,000,000 · 20% used`, png `7d39be56…`); panel
  R1/R2/Q1/Q2 APPROVED + closure re-reviews + fresh APPROVED. #4/#7
  accepted-as-documented. Alignment counter **7**. Next is founder pick only
  (P3 alloc-export hardening founder-gated, bare-pid wait ADR, kernel gutter).
- **P4-residuals switch-away hardening landed (2026-12-11):** founder delegated the pick
  ("Pick one yourself" among P3-hardening / P4-residuals / bare-pid ADR / kernel gutter;
  3 explorer lanes scoped all four — gutter needs ADR+COLS 80→79+re-pin, bare-pid ADR+
  syscall 21 for unreachable harm, P3 moves wasm hash) and GO'd the recommended scope:
  P4 items 1+2+3+5 page-only (`Showcase/web/app.js` manual-run tracking incl. `run /<app>`,
  stale `foregroundApp` clear, edit dump/quit-confirm gating via fb-sample settle +
  physical-Esc mirror, Phase-C settle loop + Phase-B shell-foreground skip; `screenshot.py`
  cases (a)/(b) shared, (b-slash)/(c1)/(c2)/(d) fresh each). Gate1 FAIL (d) budget
  exhaustion → skip fix; R1 busy-spin major → closure yield fix; final gate **9/9**
  (`p4res-gate4.log`, tightest c1 58%); panel R2/Q1 APPROVED + R1/Q2 closure; vision PASS
  (`p4-residual-paint.png` c0ba11fc…). Zero wasm/kernel change — canonical pins unchanged
  (40,937,767 / `7c9f140c…` / FB `0x7c3286993036d665` / wasm 944,356 B `ae417b1b…`);
  workspace **570/0/2**. Alignment counter **6**. Next is founder pick only (P3
  alloc-export hardening founder-gated, P4 residuals #4/#6/#7/#8, bare-pid wait ADR,
  kernel gutter).
- **Founder-pick #5 capture gate golden landed (2026-12-11):** founder delegated the post-P5
  pick ("Pick whatever works best" among items 1–5) and GO'd the #5 plan: `Showcase/test/capture.mjs`
  gains `--check`/`--update-golden` modes comparing the ordered 26 dumped-frame FNV-1a32 hashes
  (raw guest RGBA) against committed `Showcase/test/capture.golden` (sha256 `af946210…`), returning
  before any ffmpeg/assets work; `Showcase/README.md` documents `--check` as the canonical gate
  command. Rerun determinism **measured** (3 identical drives incl. plasma hashes — closes the P5
  argued-not-measured residual); negatives exit-captured (hash-flip/delete-line/missing-golden
  exit 1, bogus/conflict exit 2, restore `cmp`/sha identical). Zero shipped-code change — canonical
  pins unchanged (40,937,767 / `7c9f140c…` / FB `0x7c3286993036d665` / wasm 944,356 B `ae417b1b…`);
  workspace **570/0/2**; final gate 9/9 (`capture6-gate.log`); panel R1/R2/Q1 APPROVED + Q2
  CHANGES_REQUESTED evidence-only → closure R2/Q2 APPROVED + fresh confirmation APPROVED.
  Alignment counter **5**. Next is founder pick only (P3 alloc-export hardening founder-gated,
  P4 residuals, bare-pid wait ADR, kernel gutter).
- **Showcase P5 brag assets + professional README landed (2026-12-10):** research-first
  spec recorded before implementation (casual GIF-first; portfolio layer-cake README;
  technical-peer parity tables); deterministic `Showcase/test/capture.mjs` (Node wasm,
  guest-FB frames, anchor-driven, settle-step fix for the paint label-before-submit
  race found by @vision) generates `docs/assets/hero.gif` (8.5s), `tour.mp4` (75s
  chaptered, title cards), `hero-poster.png`; root README rewritten layer-cake with
  honest limits/no badges; `OS/fs/README` /edit fix under its own drift gate
  (sole-cause verified, fetched 40,558,829 → **40,937,767**, transcript `7c9f140c…` /
  FNV `0xa4906126db4382c4`, FB `0x7c3286993036d665`, disk 265/8 unchanged, wasm
  944,356 B `ae417b1b…`); workspace **570/0/2**; final gate 10/10
  (`p5-gate-final.log`); panel R1/R2/Q1/Q2 + closure re-reviews + fresh APPROVED;
  vision PASS incl paint3/paint4 content match (`p5-vision.txt`). Alignment counter
  **4**. P2–P5 showcase goals complete; next is founder pick only. Residuals:
  capture.mjs manual-only (no gate golden), frames-dir guard basename edge.
- **Showcase P4 capabilities polish landed (2026-12-10):** research-first spec recorded
  before implementation (casual: percent scale with "used" valence; portfolio reviewer:
  exact fetched numerator preserved for determinism auditability; technical peer: dt stays
  "instructions fetched" — cap enforced on steps, canonical delta 33 — used-of-cap framing,
  compile panel never conflated). Page-only 4 files: six `Run <name>` buttons in
  shell-canonical order (paint/snake/plasma/vtext/gputest/edit, `shell.vl:108`), budget
  meter `N / 400,000,000 · P% used` (exact BigInt `floor(N/4,000,000)` after closure),
  `foregroundApp`-tracked teardown (edit: Esc+`y` back-to-back per `edit.vl:411-421`;
  others `q`; gputest self-exits). Screenshot P4 segment pins button order, dt label,
  meter format/percent, edit→paint and paint→snake button switches. Closure: BigInt
  percent, q-branch coverage, stale-copy fixes (README wasm pin, SVG app list, eight-file).
  Canonical pins + wasm byte-identical (40,558,829 / `1e063461…` / FB `0x027ed128…` /
  944,356 B `e1ab5db0…`); workspace **570/0/2**; final gate 8/8 (`p4-gate-final2.log`);
  vision PASS 4/4 + diagram N/A (`p4-vision.txt`, png `e42a5a09…`); panel R1/R2/Q1
  APPROVED, Q2 evidence-only gaps closed in EOL record. Alignment counter **3**. Next:
  P5 brag GIF/video + professional README/repo (research-led). Residuals fail-safe:
  manual `run edit` untracked switch-away timeout, stale-foreground opposite direction,
  dump-wait transients, pre-existing Phase-C backspace race (constructed, not reproduced).
- **Showcase P3 browser compile-and-run landed (2026-12-10):** timeboxed `vlang`→wasm32 spike
  PASSED first attempt (no frontend change; lib is BTree-only/host-I/O-free) — reported at a
  stop-gate, then founder GO for the panel. Host-side Rust `vlang` linked into the `vshow` wasm
  module (`Showcase/vshow/src/compile.rs`, 9 additive `vcompile_*` exports in a distinct status
  namespace; existing 12 machine exports + parity pins unchanged: fetched 40,558,829 / transcript
  `1e063461…` / FB `0x027ed128…`) compiles the preset fib snippet in halt mode (rt0-halt+mem.s,
  NO kernel image) and runs it on the emulated vCPU via `vmachine::boot`; page panel shows
  status/transcript/diag/asm with the verbatim honesty label (host-side, halt-mode, NOT inside
  V-OS, nothing saved). Founder-authorized regalloc clippy tidy (5 pre-existing lints,
  behaviour-neutral, goldens unchanged) makes workspace clippy green. Closure: budget-boundary
  probe (1192 OK / 1191 BUDGET pinned), status-3/7 tests, README compile section. Wasm
  944,356 B `e1ab5db0…` (+612,963 B linked frontend+backend); workspace **570/0/2**; gate 8/8;
  vision PASS 7/7 twice (final png `d6326c33…`); panel R1/R2/Q1 + Q2/R1/R2 re-reviews + fresh
  APPROVED. Alignment counter **2**. Next: P4 capabilities polish (all-app buttons incl. edit,
  budget meter); fallback interpreter playground correctly not built (spike passed).
- (P3 hardening) Founder-delegated pick + GO: second-instance isolation chosen over
  unwind (wasm32 unwind limits + profile size cost + poisoned-state risk) and over
  JS-validation-only; `copy_in` bounds validation landed host-tested + wasm-boundary
  Node negatives; forced-panic page probe caught an `instantiate(Module)` shape bug
  in `app.js` invisible to Node smokes — page-level probes are required evidence for
  page-only instance plumbing. Panel residuals (re-entrancy guard, exact export-set
  assert, disk-OOB Node case) recorded non-blocking in handoff open risks.
- **Alignment audit + Showcase P2 editor landed (2026-12-10):** audit ran FIRST (counter
  10 → 0 at session start; all 5 north-star metrics already met at v0.1.0 so P2–P5 deepen
  metrics 2/4/5; regalloc-starvation + orphan-reparenting retired from the active queue,
  bare-pid wait + kernel gutter deprioritised pick-one-only; NORTH-STAR "S1" lag flagged,
  founder-owned). P2: in-RAM `edit` app in V-OS/V-lang at free slot 6 (`OS/apps/edit.vl`;
  fd2-only repaint, sanitized `/README` copy load, Ctrl+S dump-to-terminal with NOT-to-disk
  labelling, Ctrl+N scratch, Esc quit-confirm, burst-batched key drain; no ADR, no
  persistence claim, specs untouched). Drift in four measured sole-cause steps (Stage-1 + Fix-A
  founder-gated; closure guards panel-driven, founder-ratified 2026-12-10): fetched
  38,250,086 → 40,495,615 → 40,515,395 → 40,519,531 → **40,558,829**, transcript
  `1e063461…` / FB FNV `0x027ed128…`, disk 265 sectors / 8 files, wasm 331,393 B `035d2b8e…`. Fix A: `app.js` Ctrl+S→19/Ctrl+N→14 forwarding (previously
  null-on-ctrlKey, dump unreachable in browser) + editor burst-batching; screenshot edit
  segment runs fresh after Reset (preceding marathon segments burn ~399.9M of the 400M cap;
  founder Option A, MAX_STEPS raise rejected). Closure: 80-col line-length guard + backspace-join guard +
  S1–S4 native replays (Ctrl+N both confirms, arrows/backspace-join, both guard regressions).
  Panel round 1 R1/R2 APPROVE, Q1/Q2 gaps closed in closure + affected-lane re-reviews;
  final gate 7/7, workspace 563/0/2; vision content PASS (legibility FAIL-marginal =
  pre-existing x=0 clip/smear known defect). Alignment counter **1** at this EOL. Next:
  P3 timeboxed vlang→wasm compile-and-run spike (founder order; fallback = in-machine
  interpreter playground, honestly labelled).
- **Showcase P0+P1 landed (2026-12-10):** founder reported the localhost showcase "bit broken"
  and set the next goals (inspect everything with vision, then text editor, compile-and-run,
  more capabilities, brag video/GIF + professional README/repo). P0: 20 frames vision-inspected
  + pixel crops prove guest/browser glyphs clean single-strike (smear = fractional scaling;
  ~1px x=0 clip real, kernel fix deferred); stall locus = 1s idle throttle freezing silent
  apps + run buttons injecting into foreground apps; research-first presentation findings
  recorded. P1 (page-only, 3 files): progress-aware idle throttle (transcript+framebuffer
  static; supersedes approved prompt-only rule after a 399M-budget gate failure, Q1-ratified),
  async run-button wait-for-prompt (600ms/60s grace, q-drain, backspace-clear, generation
  abort, pre-load replay, blur/focus), mobile controls-above-canvas with natural-size canvas,
  screenshot.py same-session full-sequence regression. Gates: smoke hashes identical
  (38,250,086 / `eeaaa1ff…` / wasm `6b553806…`), sequence + race scripts PASS, vision PASS
  11/11 twice incl. final anchor; panel R1/R2/Q1 + Q2-re + fresh APPROVED. Alignment counter reset by the
  **2026-12-10 audit (10 → 0)** before P2: metrics 1–5 already met at v0.1.0, P2–P5 deepen
  metrics 2/4/5; regalloc-starvation + orphan-reparenting retired from the active queue,
  bare-pid wait + kernel gutter deprioritised pick-one-only. Remaining approved goals in order:
  P2 in-RAM editor, P3 wasm compile-and-run spike, P4 polish, P5 assets/README.
- **Post-v0.1.0 follow-ups burst landed (2026-12-10):** founder picked all remaining territory,
  worked sequentially as five commit+panel tasks. ① FS host-side (`50c9075`): `Disk::offset` uses
  `self.base` (+ custom-base pin; the write8/16 relative-word wart is pre-existing and untouched)
  and diskpack layout extracted to pure `image_layout` with committed `MAX_SECTORS` boundary tests
  (packed bytes identical). ② FS kernel (`668af09`): `fs_init` panics on `.`/`..` entries and
  spawn copies the payload before PCB creation (`-EINVAL` not panic; failure arm defensive/
  unreachable on a validated disk); fetched +336 (48/entry × 7 files) founder-Option-A, re-pinned
  **38,250,086** (steps 38,250,115), transcript/FB unchanged. ③ Poll tests (`a1f2fe3`): `ad` run,
  accepted-`a` frame pin vs up-only control (mutant-verified), NUL/EAGAIN/syscall-21 probe fixture;
  snake.vl restored net-zero. ④ Regalloc pins (`4f8cd4c`): crossing-spill at `-44(fp)`, `s`-overflow,
  two-`Ret` shared epilogue (overflow mutant-verified; starvation tuning still deferred/unpinned).
  ⑤ Adjacent tests/docs (`ab9d12c`): `__memcpy` leading-guard sentinel (src over-read residual
  documented), MMIO caveat docs, `vmachine` mtval/sync/masked-mie tests, waitgen `pid=2` assert.
  Final S9 gate 7/7, workspace **563/0/2**, wasm 308,353 B `6b553806…`; vision PASS/PASS/PASS
  (boot with known smear, plasma, snake guest frame). Panels per task APPROVED zero blocking.
  Tag `v0.1.0` still `a648f81`; contracts untouched (ABI/OS v1.1). Alignment counter **9**
  (audit due at ≥10, within ~1–2 sessions, before executing picked work at that point).
- **Post-v0.1.0 burst 2 landed (2026-12-10):** founder picks 1+2 as two commit+panel tasks.
  ① poll_key (`9e91d44`): ADR-0003 appends syscall 20 (byte or −8 `EAGAIN`, eager, never
  blocks, empty never touches DATA); ABI/OS contracts v1.0→v1.1 additive (MEMORY-MAP still
  v1); snake sleeps+polls and self-advances once a heading exists (unconditional reversal
  guard — R1 major fixed), shell stays blocking; smoke Runs A/B/C pin walk/quit/no-heading.
  Drift founder-Option-A (libv wholesale +148 B/app, disk 218, intermediate fetched
  38,032,017). ② regalloc s0–s5 (`fd57b25`): two-class pools — crossing intervals take
  `s0–s5` only-then-spill, locals prefer `t3–t13` then overflow `s`; save-only-assigned below
  spill slots (`frame = 40 + 4·n_spilled + 4·n_saved_s + aggregates`); `core.ir`/`core.asm`
  byte-identical (sha `6cf96ffd…`), `struct_copy` FNV re-pinned, mutations pinned. Drift
  founder-Option-A: fetched +217,733, disk 220 sectors, transcript `eeaaa1ff…`. Final S9 gate
  7/7, workspace **551/0/2**, fetched **38,249,750** (steps 38,249,779), wasm 307,836 B
  `ddb4b836…`; vision PASS (keypoll snake frame; regalloc2 boot/plasma). Panels per task
  APPROVED zero blocking. Tag `v0.1.0` still `a648f81`. Remaining territory: FS follow-ups +
  recorded test-strength follow-ups, founder pick required. Alignment counter 8 (audit ≥10).
- **Post-v0.1.0 hardening burst 1–3 landed (2026-12-09):** founder pick-one "1-3" implemented
  as three commit+panel tasks. ① word-wise `__memcpy` (`dbb71ac`): aligned `lw/sw` fast path +
  byte fallback in `Language/runtime/mem.s` only; new `runtime_mem_word` exec fixture; every app
  image +52 B → disk 214 sectors, transcript `579cf002…` (sizes-only diff, baseline-reproduced),
  fetched +31,766 founder-accepted pre-re-pin. ② FS hardening (`c1b815f`): additive `fs_init`
  panics (duplicate names, overlapping extents, `/` in names, post-NUL garbage, reserved words,
  unknown flags) inside frozen OS §6 + packer 2^20-sector cap; 8 mutation-pinned bad-disk
  negatives; transcript byte-identical, fetched +19,202 founder-accepted fetched-only re-pin.
  ③ register allocator (`159d51f`): temp-only linear scan (`backend/regalloc.rs`) to `t3–t13`,
  multi-def/AddrSlot/barrier-crossers pinned, spill compaction, `core.ir` unchanged, exec
  fixtures unchanged; observables neutral (no re-pin). Final S9 gate 7/7, workspace 546/0/2,
  fetched **37,933,892** (steps 37,933,920), wasm 303,574 B `2828cc20…`; fresh screenshots
  inspected (plasma PASS; boot comparative PASS — pre-existing canvas smearing artifact,
  guest framebuffer hash-identical). Panels per task APPROVED zero blocking (+fresh lanes).
  Tag `v0.1.0` still at `a648f81`. Remaining deferred pick-one item: non-blocking key poll (ADR).
- **Post-v0.1.0 wait pid generation landed (2026-12-09):** founder pick-one implemented
  internal-only — `PID_GEN`/`PARENT_GEN`/`WAIT_TARGET_GEN` heap arrays parallel to the frozen
  PCB (`OS/kernel/sched.vl`), `sys_wait` authorises by parent pid + parent generation (+
  recorded blocked-target generation); pid numbering/ps/shell=1 unchanged. Regression test
  (`tests/waitgen/` + ad-hoc temp disk) proves a waiter reusing a dead parent's pid gets
  `-ECHILD`, not the stale status (mutation `wait3=7` killed). Fetched count drifted +2,848
  (37,880,076 → **37,882,924**, steps 37,882,952) with transcript `6217341e…`/framebuffer
  `03b7ea3b…` byte-identical — founder accepted the drift, parity goldens + current docs
  updated; wasm now 300,442 B sha `937f769d…`. S9 gate 7/7, workspace 545/0/2; fresh
  `waitgen-*.png` @vision PASS/PASS. Panel R1/R2/Q1/Q2 APPROVED (Q2 after clippy-pin
  re-review), zero blocking. Tag `v0.1.0` still at `a648f81`.
- **Post-v0.1.0 focused `vmachine` `step_once` unit tests landed (2026-12-09):** founder
  pick-one (the parity-session R1 follow-up) implemented test-only — 9 in-crate
  `#[cfg(test)]` tests appended to `Vm/src/lib.rs` (+277 lines, single hunk, zero shipped-code
  change) pinning WFI fast-forward, budget precedence (incl. wakeable-Suspended fast-forwards
  before `SliceExhausted` returns), and GPU drain-error via a hand-built GPU-only bus;
  `TimerMissing` documented unreachable-by-construction (no fake test). Mutations M1–M3 each
  killed and undone; S9 gate 7/7, workspace 544/0/2, transcript `6217341e…`/framebuffer
  `03b7ea3b…`/fetched `37880076` identical, wasm unchanged 296,658 B sha `b1c80b94…`; fresh
  `step-tests-*.png` @vision PASS/PASS. Panel R1/R2/Q1/Q2 APPROVED, zero blocking (R1
  suggestions recorded as follow-ups). Tag `v0.1.0` still at `a648f81`.
- **Post-v0.1.0 parity golden + shared `vmachine` core landed (2026-12-09):** founder pick-one
  implemented golden-first — native `parity_golden` and the Node smoke now pin identical
  transcript/framebuffer FNV-1a constants and fetched/instr count 37,880,076 on the same
  canonical script (derived and passing on the duplicated code, then unchanged after
  extraction) — then the duplicated loader/GpuMemory/drain/step-loop moved into one shared
  host-I/O-free crate `Vm/` (`vmachine`); vrun/vshow keep only wrapper policies (budgets,
  trace-fetch gating, diagnostics/status mapping). Dead copies deleted. Transcript
  `6217341e…`/framebuffer `03b7ea3b…` identical to baseline; S9 gate 7/7, workspace 535/0/2,
  wasm 296,658 B sha `b1c80b94…`; fresh `parity-check-*.png` @vision PASS/PASS. Tag `v0.1.0`
  still at `a648f81`. Panel round 1: R1/R2/Q1 APPROVED (Q1 on re-verify with git evidence);
  Q2 evidence re-run closed at reconciliation (see handoff).
- **Post-v0.1.0 console-scroll optimisation landed (2026-12-09):** founder pick-one implemented —
  `fb_shift_up` now submits one GPU ring record pair (SPRITE 640×464 opaque from VRAM + FILL bottom
  band + PRESENT) with the old CPU pixel loop retained as the pre-`gpu_init` fallback. Canonical
  script fetched dropped 220,884,459 → 37,880,076 with transcript/framebuffer hashes identical to
  baseline; `hexdump /README` dropped 435,438,137 → 57,987,435 steps. S9 gate 7/7, workspace
  534/0/2, wasm 296,500 B sha `00c11a4b…`. Fresh `scroll-check-*.png` @vision PASS/PASS. Panel:
  R2/Q2 APPROVED under a founder-approved lighter panel (R1/Q1 lanes hit provider quota twice).
  Tag `v0.1.0` still at `a648f81`.
- **Post-v0.1.0 `vshow` status-path tests landed (2026-12-09):** founder pick-one implemented
  as native tests only — synthetic `vasm`-assembled images driven through `create_from` pin
  terminal statuses 2 (halt-nonzero), 3 (unhandled trap) and 4 (deadlock) as normal tests in
  `Showcase/vshow/src/lib.rs`, plus status 5 (budget) as an `#[ignore]`d test with a logged
  release evidence run (1 passed in 4.86 s). S9 gate 7/7, workspace 534/0/2, wasm/smoke
  hashes identical to baseline (tests never ship), fresh `status-check-*.png` @vision PASS,
  panel R1/R2/Q1/Q2 APPROVED. Tag `v0.1.0` still at `a648f81`.
- **Post-v0.1.0 stale-OS check landed (2026-12-09):** founder pick-one implemented —
  `Showcase/build.sh` now runs `bash OS/build.sh` itself when the artifacts are missing **or
  stale** (any non-`.md` input under `OS/`, `Language/runtime/`, `Cpu/`, `Drivers/`, `Gpu/`,
  `Language/vasm/`, `Language/vlang/`, `Tools/vrun/` or root `Cargo.toml`/`Cargo.lock` strictly
  newer than `build/kernel.vbin`/`build/disk.img`, via `find -newer`, first hit logged); fresh
  artifacts skip the rebuild and docs-only edits never trigger it. Verified with logged
  scenarios (touch app, touch runtime, fresh re-run, missing disk — all smoke PASS), S9 gate
  7/7, workspace 531/0/1, wasm/smoke hashes identical to baseline, fresh
  `stale-check-boot.png`/`stale-check-web.png` @vision PASS. Tag `v0.1.0` still at `a648f81`.
- **S9 complete: project frozen and tagged `v0.1.0` at `a648f81`** (founder applied
  the tag after the S9 commit). Post-tag portfolio/demo verification (2026-12-09):
  the S9 DoD gate re-ran 7/7 on the tagged tree with hashes identical to S9, and the
  S9 screenshots re-inspected PASS — no code changed.
  Hardening only — no code changes were needed (full suite, clippy, OS/Showcase
  builds and the Node smoke all green with hashes identical to S8), a real
  `git clone` of `72d87e0` built/smoked/screenshot green from scratch, docs
  accuracy pass done, and `docs/DEMO.md` (60-second runbook) added. Cut list
  reviewed: nothing was ever cut, all never-cut metrics met, cuts frozen.
- **S8: the machine boots in a browser.** `Showcase/vshow` is the same `vcpu` + `vdev` +
  `vgpu` machine compiled to `wasm32-unknown-unknown` behind a raw C ABI (twelve function exports,
  zero imports, no wasm-bindgen; `build/kernel.vbin` + `build/disk.img` embedded with
  `include_bytes!`). `Showcase/web/` is a plain static page: a 1:1 640 × 480 pixelated canvas (the
  machine's VRAM), UART terminal, instruction-trace pane, Boot/Reset/Run buttons, keyboard
  passthrough, inline SVG architecture docs. No CDN, no framework, no network after load.
- **Parity**: vshow's loop mirrors `vrun`'s (timer sync from `Machine::instr_count`, WFI
  fast-forward, budget rule, synchronous GPU drain). Native and wasm runs of
  `help\nls\ncat /README\nexit\n` produce byte-identical transcripts (sha256 `eeaaa1ff…` current:
  `579cf002…` after word-wise `__memcpy` +52 B/app, `9ecc1704…` after poll_key, `6217341e…`
  before memcpy) and the same fetched count (`38,250,086` current: `220,884,459` pre-scroll →
  `37,880,076` console-scroll → +2,848 wait pid generation → +31,766 memcpy → +19,202 FS
  hardening → regalloc neutral → +98,125 poll_key → +217,733 regalloc s0–s5 → +336 FS
  reserved-name follow-ups).
- **Gates (S8)**: DoD 9/9 on the final tree; workspace 531 passed + 1 ignored; smoke PASS (12 exports,
  halt 0, prompt/README, 34,744 off-background pixels, 2/2 determinism); clippy clean (host +
  wasm); clean-checkout build green; screenshots inspected **PASS** (automated Playwright);
  panel R1/R2/Q1/Q2 **APPROVED**.
- **Gates (S9)**: workspace 531 passed / 0 failed / 1 ignored; clippy clean; OS+Showcase builds
  green; smoke hashes unchanged (`6217341e…` / `03b7ea3b…`, 220,884,459 fetched); clean-clone
  build + native transcript identical; `s9-clean-boot.png`/`s9-clean-web.png` inspected **PASS**.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S2) `vasm`/`vdev` stay `no_std` + `alloc`, zero deps; `.include` only through `IncludeResolver`.
- (S2) `li`/`la` = `LUI`+`ORI`; layout is a size fixpoint.
- (S3) `vlang` library is I/O-free; imports via injected `SourceProvider`; deterministic dumps.
- (S4a) Spill-all codegen (`frame = 40 + 4·nregs`), ABI §2 calls, typed sub-word accesses.
- (S4b) Aggregates are memory-only; copy-on-assign via `__memcpy`; typed loads/stores.
- (S5) vgpu is two devices (`Vram` + `Gpu`); `Bus::split_mut` is the runner hook; SUBMIT drains
  synchronously; spark work never advances MTIME.
- (S6a) Trap frame = 33 words (`x0`–`x31` + `mepc`) matching OS §3 `saved_frame[33]`.
- (S6b) Syscalls write `frame[4]` and advance `frame[32]` by 4; `read_key`/`wait` re-execute on wake.
- (S7a) `vdev::Disk` is a synchronous PIO model; `vrun disk pack` writes OS §6; `fs_init` validates
  before the shell exists; one 16-entry fd table (3–18); GPU ring/upload behind syscalls.
- (S7b) plasma's shader is compiled at build time to spark and generated into
  `build/gen/plasma_bytes.vl`; `u0 = tick << 8`; paint/snake/vtext run from the seven-file disk.
- (S8) `vshow` is a workspace member (`cdylib` + `rlib`) built with `[profile.showcase]` (release +
  panic=abort); native profiles untouched; the module imports nothing and was 294,080 B at S8
  (296,500 B since the console-scroll kernel change).
- (S8) The ABI is exactly the brief's twelve exports; `memory` + linker symbols are documented as
  non-ABI; `create(0,0,0,0)` uses the embedded images, non-zero lengths copy from wasm memory.
- (S8) The step loop is a deliberate line-for-line mirror of `vrun`'s runner (timer sync → state
  checks → WFI fast-forward → 400 M-step cap → per-call budget → fetch → step → GPU drain); parity
  is proven by identical transcript sha and fetched count.
- (S8) Status 0 running / 1 halt-0 / 2 halt-nonzero / 3 trap / 4 deadlock / 5 budget / −1 error;
  post-terminal step is a no-op. Trace is a 32-entry raw ring formatted on demand (page shows 10).
- (S8) The page is plain HTML/CSS/JS, 1:1 640 × 480 canvas, no external requests; it pauses stepping
  after 1 s without console output once the shell appears (page-level only, machine state untouched).
- (S8, updated post-v0.1.0) `Showcase/build.sh` performs `OS/build.sh` when artifacts are absent
  **or stale** (non-`.md` OS-build input strictly newer than an artifact); running
  `bash OS/build.sh` first remains valid and simply makes the Showcase build take the fresh
  path. `Showcase/dist/` is gitignored.
- (S8) Screenshots are taken by `Showcase/test/screenshot.py` (Playwright headless Chromium, the
  automated path) and must be re-inspected after page changes; shas are timing-dependent.
- (S9) Hardening only: no failures/flakes found, so no code changed — the S9
  diff is docs (`DEMO.md`, README/ROADMAP/CHANGELOG/activeContext) + state.
  Clean-clone proof ran on committed `72d87e0` (code-identical tree).
- (S9) Demo runbook is `docs/DEMO.md`; its fallback screenshots are the
  clean-clone captures under `/var/tmp/opencode/shots/` (not in the repo).
- (Post-tag) Founder applied `v0.1.0` at `a648f81`; the portfolio/demo-only
  verification re-ran the S9 gate green with identical hashes and re-inspected
  both S9 screenshots PASS. Deferred/parked items remain unpulled pending a
  founder pick-one; the tag is not moved.
- (Stale-OS) Founder pick-one landed: `Showcase/build.sh` auto-rebuilds a missing-or-stale OS
  (timestamp check, `*.md` excluded, first stale input logged); no wasm/Rust/spec change, all
  baseline hashes identical. Remaining deferred/parked items still need a founder pick-one.
- (Scroll) Founder pick-one landed: console scroll is one GPU submit (SPRITE blit of the text
  area up one row + FILL of the exposed band + PRESENT) instead of a 148k-iteration MMIO pixel
  loop; the CPU loop remains as the pre-`gpu_init` fallback. Output hashes unchanged, fetched
  counts ~6× lower on the canonical script, `hexdump /README` ~7.5× lower.
- (Status tests) Founder pick-one landed: `vshow` terminal statuses 2/3/4 pinned by synthetic
  `vasm`-image unit tests (incl. post-terminal no-op), status 5 pinned by an `#[ignore]`d
  400M-step test run explicitly in release (4.86 s evidence); zero shipped-code change. The
  native↔wasm parity golden remains parked.
- (Parity) Founder pick-one landed: parity golden pinned on both sides first (transcript FNV
  `0x5577461a610535b2`, framebuffer FNV `0xedd156c52ce3f205`, fetched 37,880,076), then the
  duplicated loader/GpuMemory/drain/step-loop extracted into shared `vmachine` (`Vm/`,
  no_std+alloc, internal deps only) with wrapper policies (budget, trace-fetch gating,
  GPU-error handling, status/exit mapping) kept in vrun/vshow; constants unchanged
  post-extraction. R1 suggestion (recorded, not blocking): focused `step_once` unit tests
  for WFI/budget-precedence/GPU-drain-error outcomes.
- (Step tests) Founder pick-one landed: that R1 suggestion is now implemented — 9 tests in
  `Vm/src/lib.rs` `#[cfg(test)]` pin `step_once` WFI fast-forward/deadlock, budget precedence
  (state beats budget; wakeable-Suspended fast-forwards before `SliceExhausted` returns), and
  GPU drain-error (hand-built GPU-only bus, exact record/message, submit stays pending);
  mutations M1–M3 killed. New R1 suggestions recorded as follow-ups: mtval/pc both 0 in the
  ebreak test, loop-top timer sync unpinned, no masked-`mie` case.
- (Waitgen) Founder pick-one landed: pid generation is internal-only parallel arrays (frozen
  PCB untouched); `sys_wait` requires parent-pid **and** parent-generation match (recorded
  blocked-target generation too), so a reused parent pid gets `-ECHILD` on the stale child.
  Bare-pid waits from the same parent incarnation remain API-inherent (full closure needs an
  ADR route). Fetched +2,848 founder-accepted (outputs identical); wasm 300,442 B `937f769d…`.
  R1 follow-ups recorded: assert waiter's pid reuse in the test, orphan zombies now hold PCB
  slots permanently, `SLOT_COUNT` vs `MAX_PROCS` nitpick.
- (Burst ①) Founder pick-one landed: word-wise `__memcpy` — aligned fast path + byte fallback
  in `mem.s` only, overlap unsupported; `runtime_mem_word` fixture mutation-pinned to the word
  path by elimination (≥20-fixture guard blocks full isolation). App images +52 B (disk 214
  sectors); fetched +31,766 founder-accepted with transcript/FNV re-pin before the change
  landed. R1 follow-ups: leading-sentinel/src-guard fixture strengthening, MMIO-alignment caveat.
- (Burst ②) Founder pick-one landed: FS hardening — duplicates/overlaps/names/reserved/flags
  rejected in `fs_init` (additive, frozen §6), packer mirrors the 2^20-sector kernel cap;
  8 bad-disk negatives each delete-mutation-pinned. Transcript byte-identical; fetched +19,202
  founder-accepted (fetched-only re-pin). Follow-ups untouched: spawn-copy panic after PCB,
  `Disk::offset` base, kernel `.`/`..` names, packer-cap committed test.
- (Burst ③) Founder pick-one landed: register allocator — liveness + linear scan in
  `backend/regalloc.rs`, single-def temps → `t3–t13`, three pin classes spilled, spill slots
  compacted, `core.ir` unchanged, exec fixtures unchanged. Observables neutral (1-for-1
  `mv`↔`lw/sw`; transcript/fetched/FNV identical, no re-pin). `s0–s5` allocation deferred.
  MMIO ordering test re-premised on a pressure-spilled truncate temp (two panel rounds).
- (Burst 2 ①) Founder picks 1+2 landed task 1: ADR-0003 poll_key — syscall 20 append-only
  after 0–19, −8 EAGAIN mirrors in kernel errors.vl + libv, contracts ABI/OS v1.1 additive;
  snake self-advance (recommended option) with unconditional reversal guard (R1 major:
  first `a` previously died on body[1]); Runs A/B/C + guest-frame vision PASS. Drift
  accepted Option A (libv wholesale +148 B/app; intermediate fetched 38,032,017).
- (Burst 2 ②) Regalloc s0–s5 landed: two-class pools (crossing s-only-then-spill, locals
  t-first then s-overflow), `used_s` ascending, save-only-assigned below spill slots,
  `core.ir`/`core.asm` byte-identical, `struct_copy` FNV re-pinned, MMIO premise intact
  (30 bindings > 17 regs), three mutations pinned. Drift accepted Option A: fetched
  38,249,750 (+217,733), disk 220, transcript `eeaaa1ff…`.
- (Follow-ups ①) FS host-side landed: `Disk::offset` instance base + custom-base pin (32-bit
  accesses; write8/16 wart pre-existing, untouched) and pure `image_layout` extraction with
  committed packer-cap boundary tests; packed bytes identical, zero drift.
- (Follow-ups ②) FS kernel landed: `.`/`..` panic in `fs_init` (additive inside frozen OS §6,
  R2-determined no ADR needed) and spawn-copy-before-PCB (`-EINVAL`, defensive arm unreachable
  on validated disks); fetched +336 founder-Option-A re-pin (38,250,086), outputs identical.
- (Follow-ups ③) Poll test-strength closed: `ad` run, accepted-`a` frame pin vs control
  (junkified-`a` mutant collapses onto control, restored net-zero), probe fixture pinning
  NUL `0` / empty `-8` / syscall 21 `-4` (budget ending forced by `--keys` preload, documented).
- (Follow-ups ④) Regalloc pins closed: crossing-spill when `s` exhausted, non-crossing `s`
  overflow (mutant-verified), two-`Ret` shared-epilogue restore; starvation tuning deferred.
- (Follow-ups ⑤) Adjacent follow-ups landed: `__memcpy` leading-guard sentinel (src over-read
  residual documented in-fixture), MMIO `__memcpy` caveat docs, `vmachine` step_once tests
  (mtval/pc swap, timer-sync deletion mutant, masked-`mie`), waitgen reused-pid assert.

- (Showcase P0) Founder-reported breakage diagnosed before any fix: vision over 13 browser +
  7 native frames, pixel crops exonerating kernel glyphs and the canvas path (smear =
  fractional scaling; x=0 stem clip deferred), explorer-located stall (idle throttle +
  run-button injection into foreground apps), sourced presentation research per viewer type.
- (Showcase P1) Page-only fix landed: progress-aware idle pause (transcript+FB static),
  wait-for-prompt run buttons with reset/halt generation abort and pre-load replay, mobile
  first-viewport layout, screenshot.py same-session regression. Machine bytes identical;
  editor (in-RAM) and browser compile-and-run (wasm spike) are the founder-picked next briefs.
- (Showcase P3) Spike-first discipline held: wasm32 build green on attempt 1 → stop-and-report →
  founder GO → panel + screenshot segment + vision; founder-authorized regalloc clippy tidy kept
  separate and behaviour-neutral (goldens/exec unchanged); closure probe/tests/docs from panel
  notes; Q2 evidence-only gaps closed by persisted artifacts (evidence/vision/screenshot logs +
  gate-8 specs-diff) before re-review APPROVED.
- (Bare-pid wait_gen) Founder pick 1 + Option A GO: ADR-0004 appends syscalls 21
  `wait_gen` (exact-generation, mismatch −7 immediate) + 22 `pid_gen`, ABI/OS v1.2;
  oracle-corrected discovery (`pid_gen` query, since `syscall()` returns only `a0`);
  sleeping-fixture ordering proof + mutation kills; poll probe 21→23; measured drift
  +227,780 re-pinned. Panel R1/R2/Q1/Q2 + closure re-runs + fresh APPROVED.

## In progress

- Nothing. S9 is complete and tagged `v0.1.0` at `a648f81`; the post-v0.1.0 stale-OS
  check, `vshow` status-path tests, console-scroll optimisation, parity golden +
  shared `vmachine` core, focused `step_once` unit tests, wait pid generation, the
  hardening burst 1–3 (word-wise `__memcpy`, FS hardening, temp-only register allocator),
  burst 2 (poll_key ADR-0003 + regalloc s0–s5) and the follow-ups burst (FS host/kernel,
  poll + regalloc test-strength, adjacent tests/docs) are landed and verified (see Current).

## Next up (in order)

1. Done: founder applied `git tag v0.1.0` at `a648f81`. Start the next session
   fresh; do not move the tag.
2. Deferred territory (only on a founder decision): the follow-ups burst landed the whole
   handoff territory list (FS follow-ups, poll/regalloc test-strength, adjacent tests/docs);
   what remains is the explicitly excluded set — orphan-zombie reparenting, canvas double-strike fix, regalloc starvation
   tuning (crossing-only, needs its own fetched-drift gate), `SLOT_COUNT`/`MAX_PROCS`
   unification, plus recorded residuals (exec-harness src over-read, Disk write8/16 wart).
   Contracts are ABI/OS **v1.2** (syscalls 0–22), MEMORY-MAP v1. **Alignment audit DONE
   2026-12-10 (counter reset 10 → 0, now 9 at this EOL)** — see session-state decisions;
   P2 editor, P3 compile-and-run, P4 capabilities polish, P5 brag assets/README, the
   founder-pick #5 capture gate golden, P4-residuals switch-away, P4 #6+#8 cap-export,
   P3 alloc-export hardening and bare-pid wait ADR-0004 all landed. Founder-approved
   showcase goals P2–P5 are complete; remaining territory is founder-pick only
   (P3 panel residuals landed 2026-12-11; kernel gutter deprioritised
   to presentation artifact after the native-FB measurement; P4 #4/#7
   accepted-as-documented; recorded P3 nitpicks optional; regalloc-starvation + orphan-reparenting retired).
3. Parked S8 follow-ups are all landed post-v0.1.0: stale-OS check, synthetic `vshow`
   status-path tests, and the native-vs-wasm parity golden + shared `vmachine` loop
   (see Current). Remaining founder pick-one territory is only the deferred-hardening
   list in item 2.

## Blockers

- None. (`docs/NORTH-STAR.md` Current stage was updated 2026-12-12 at founder direction;
  the file otherwise remains founder-owned.)

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev`/`vgpu` are too; `vlang`'s library has no
  I/O; `vshow` is the only wasm-facing crate and imports nothing.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
- Kernel runs need `--disk build/disk.img`; `bash Showcase/build.sh` auto-rebuilds the OS when
  its inputs are newer than the artifacts (running `bash OS/build.sh` first is still valid and
  takes the fresh path).
