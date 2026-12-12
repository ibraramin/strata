# Showcase/ — the Strata browser exhibit (S8)

The whole machine (`vcpu`, `vdev`, `vgpu`, the V-OS kernel and the VBFS disk) compiled to
`wasm32-unknown-unknown`, driven by a plain HTML page. No framework, bundler, wasm-bindgen,
CDN or WASI, and no network requests after the page loads. One `.wasm` file plus the static
pages is the whole deployment. The site has six pages (adopted from the 2026-12-12 bake-off
round 2 `default` rendition): `index.html` (live machine and compile panel), `architecture.html`,
`language.html`, `programs.html`, `proof.html`, and `learn.html`, which walks through building
your own machine layer by layer.

**TL;DR:** native and wasm agree byte for byte. The canonical run fetches 41,159,421
instructions. `vshow.wasm` is 953,067 B. Six pages. No network after load.

```
Showcase/
├── vshow/            cdylib crate: the raw C-ABI wasm module
├── web/              static pages (index/architecture/language/programs/proof/learn .html, style.css, app.js)
├── variants/         bake-off round-2 renditions (not shipped; see variants/README.md)
├── variants-round1/  archived round-1 single-page reskins (not shipped)
├── test/
│   ├── smoke.mjs     Node smoke gate (boot, transcript, frame, determinism)
│   ├── compile-smoke.mjs  Node gate for the host-side compile panel (P3)
│   ├── capture.mjs   Deterministic guest-frame capture for the docs/assets brag GIF/MP4 (P5)
│   ├── capture.golden  Committed dumped-frame hash golden for capture.mjs --check (gate)
│   ├── variants2-shots.py  Round-2 bake-off harness (per-variant live checks + page shots)
│   ├── variants-round1-shots.py  Archived round-1 harness
│   └── screenshot.py Playwright capture + page assertions for the screenshot gate
└── dist/             build output (gitignored): vshow.wasm + the web assets
```

## Build and serve (from a clean clone)

```bash
rustup target add wasm32-unknown-unknown   # once; this is a target, never a toolchain change
bash OS/build.sh                           # kernel.vbin + seven apps + disk.img
bash Showcase/build.sh                     # wasm build + dist/ + the Node smoke gate
python3 -m http.server -d Showcase/dist 8000
# open http://127.0.0.1:8000/
```

`Showcase/build.sh` runs `OS/build.sh` itself when `build/kernel.vbin` or `build/disk.img` is
missing **or stale**: if any non-`.md` input under `OS/`, `Language/runtime/`, `Cpu/`, `Drivers/`,
`Gpu/`, `Language/vasm/`, `Language/vlang/` or `Tools/vrun/`, or the root `Cargo.toml`/`Cargo.lock`,
is strictly newer than either artifact, the script rebuilds the OS first (docs-only `.md` edits do
not trigger a rebuild). Fresh artifacts skip the OS rebuild entirely (the wasm crate embeds those
two files with `include_bytes!`, so they are a compile-time dependency — `cargo` recompiles when
they change).

Requirements: Rust 1.92 with the wasm32 target, Node ≥ 20 for the smoke gate, Python 3 +
`playwright` (with Chromium installed) only for the screenshot step. The page itself needs nothing
but a static server. The brag-asset capture (`test/capture.mjs`) additionally needs ffmpeg
(libx264 + gif encoders) and a DejaVu font for the MP4 title cards.

## Raw wasm ABI

The module imports **nothing**. Every function export is a plain C-ABI function over 32-bit wasm
pointers and integers (a `u64` returns a JavaScript `BigInt`). Readers must re-read pointers after
every call: they point into wasm linear memory, which can move when the heap grows. The module also
exports `memory` (the page reads it) and the usual `__data_end` / `__heap_base` linker symbols;
those are not part of the C ABI.

| Export | Signature | Meaning |
|---|---|---|
| `vshow_create` | `(kernel_ptr, disk_ptr, len_kernel, len_disk) -> i32` | Boots a machine from the caller's byte ranges, or from the embedded images per image: a zero kernel length boots the embedded kernel, a zero disk length the embedded disk (the page passes `0, 0, 0, 0`). Returns `0` on success, `-1` on a bad image/boot failure (the diagnostic lands in the transcript buffer). Replaces any existing session. |
| `vshow_step` | `(budget) -> i32` | Runs at most `budget` machine steps; returns the status code below. `budget == 0` is an observer: current status, no side effects. |
| `vshow_fb_ptr` | `() -> u32` | Pointer to the 640 × 480 RGBA8 framebuffer bytes (the `Vram` device's pixels). |
| `vshow_fb_len` | `() -> u32` | Framebuffer length: `1_228_800`, or `0` without a session. |
| `vshow_transcript_ptr` | `() -> u32` | Pointer to the cumulative UART TX bytes (the fd-1 transcript). |
| `vshow_transcript_len` | `() -> u32` | Transcript length in bytes. |
| `vshow_key` | `(byte) -> i32` | Enqueues one keyboard byte (the device drops it when its 256-byte queue is full). Returns the queue length or `-1`. |
| `vshow_instr_count` | `() -> u64` | Instruction words fetched since `vshow_create` (`Machine::instr_count`, the number `vrun` prints as `fetched`). |
| `vshow_max_steps` | `() -> u64` | The session cap `MAX_STEPS` (in machine steps). The page's budget meter reads it from here instead of duplicating the literal. |
| `vshow_trace_ptr` | `() -> u32` | Pointer to the formatted last-32 trace lines (UTF-8; same columns as `vrun --trace`). |
| `vshow_trace_len` | `() -> u32` | Trace text length in bytes. |
| `vshow_reset` | `() -> i32` | Recreates the machine from the embedded images (fresh RAM, VRAM, disk, buffers). |
| `vshow_free` | `() -> void` | Drops the session and buffers. Safe to call twice. |

Status codes (shared by `vshow_step` and `vshow_create`):

| Code | Meaning |
|---|---|
| `0` | running — the slice budget was consumed, call again |
| `1` | halted with status 0 (clean shutdown) |
| `2` | halted with a non-zero status |
| `3` | unhandled trap |
| `4` | deadlock: WFI with no interrupt source that can wake it (ISA §8) |
| `5` | the session's machine-step budget (`MAX_STEPS = 400_000_000`) was reached |
| `-1` | no session, boot failure or internal error |

### Compile & run panel

The page's compile panel is host-side: the Rust `vlang` compiler is compiled to wasm in this
same module, compiles the snippet on the host side of the boundary, and runs the halt-mode
image (`rt0-halt` + `mem` runtime, then HALT) in a halt-mode session on the emulated vCPU. It
is **not** inside V-OS: no kernel, shell, syscalls or disk filesystem, and nothing is saved.
Exports (9): `vcompile_run`, `vcompile_status`, `vcompile_diag_ptr`/`_len`, `vcompile_asm_ptr`/`_len`,
`vcompile_transcript_ptr`/`_len`, `vcompile_instr_count`. Caps: 64 KiB source, 10M steps.
Caller-supplied pointer/length pairs (`vshow_create` kernel/disk, `vcompile_run` source) are
bounds-validated against current linear memory before any copy: null-with-length, `ptr+len`
overflow, or an out-of-bounds end is rejected without dereferencing (`-1` for `vshow_create`,
status `7` for `vcompile_run`); zero length keeps its embedded/empty meaning. Each site also
has a length cap, enforced even when the range is in bounds: the kernel cap is the 512 KiB
guest contract cap (`vmachine::KERNEL_MAX_PAYLOAD`), the disk cap is a deliberate 1 MiB
vshow-only input limit for the `vshow_create` copy path (the shipped disk is 138,240 B, the
guest contract allows larger disks, and the native runner is unaffected; the embedded
zero-length path is not capped), and the source cap is the pre-existing 64 KiB. A cap failure
on `vshow_create` still returns `-1` but words its diagnostic distinctly ("kernel image:
length {len} exceeds maximum {cap}" / "disk image: length {len} exceeds maximum {cap}"),
while bounds failures keep the "pointer/length out of bounds" wording; an oversized source
keeps its "source too large" diagnostic with status `7`. Both Node smokes (`test/smoke.mjs`,
`test/compile-smoke.mjs`) pin the exact 25-name export set (22 functions + `memory` + the
`__data_end`/`__heap_base` linker globals) in addition to their subset checks, so an
added/removed/renamed export fails the gate. The page runs
compiles on a second, lazily instantiated compile-only instance of the same module (never
`vshow_create`), discarded and respawned after any thrown error, so compile-side state or
memory growth cannot poison the machine instance.

Its status codes are a distinct namespace from the `vshow_*` codes above:

| Code | Meaning |
|---|---|
| `0` | ran and halted with status 0 |
| `1` | V-lang frontend/backend error (see diag buffer) |
| `2` | `vasm` assembly error (see diag buffer) |
| `3` | ran and halted with a non-zero status |
| `4` | unhandled trap |
| `5` | step budget exhausted |
| `6` | WFI with no wake source (deadlock) |
| `7` | non-UTF-8, oversized or out-of-bounds source |
| `-1` | boot/GPU-drain/internal failure (see diag buffer) |

Tested by `test/compile-smoke.mjs` (Node, incl. the status-7 invalid-UTF-8 check), the native
tests in `vshow/src/compile.rs` (`cargo test -p vshow`), and the compile-panel segment of
`screenshot.py`.

## Why no wasm-bindgen

The machine is a pure, deterministic step function over memory, so the boundary is a handful of
integers — no strings, objects, closures or async. `wasm-bindgen` would add a generated JS glue
layer, a build-time dependency on `wasm-bindgen-cli` matching the crate version, and a toolchain
that changes between releases, all for thirteen machine functions (plus nine compile functions
for the compile panel above). The raw ABI keeps `vshow.wasm` a normal,
inspectable wasm module (`WebAssembly.instantiate(bytes, {})`) and the page's JS a few dozen lines
that copy byte ranges out of `memory.buffer`. It also means the module can be driven from Node with
no shims at all — which is exactly what the smoke gate does.

## Machine parity with the native runner

Both wrappers share one runner core, the `vmachine` crate (`Vm/`): image validation, device
mapping order and reset state (`boot`), and the step loop (`step_once` — MTIME synced from
`Machine::instr_count()` before every step, halted / unhandled-trap / WFI states checked in the
same order with the WFI timer fast-forward, budget decision, trace fetch, CPU step, and an
immediate GPU `SUBMIT` drain after the step that wrote it). Parity is structural, not a mirrored
copy: `Showcase/vshow/src/lib.rs::Show::run_slice` and `Tools/vrun/src/runner.rs` are thin
wrappers supplying only their own policies (slice/cumulative budgets and status mapping here;
`--max-instr`, trace file and diagnostics in `vrun`). The wasm smoke and the native
`parity_golden` test pin the same transcript/framebuffer FNV-1a constants and fetched count.

### History: how the fetched count got here

Evidence (canonical script `help\nls\ncat /README\nexit\n`; fetched counts updated after the
console-scroll optimisation and, +2,848, after wait pid generation — both left transcript and
framebuffer byte-identical — +31,766 after word-wise `__memcpy`, whose runtime growth makes
every app image +52 B, so the transcript differs in the observable `ls` sizes/`disk:` count only —
and +19,202 after FS hardening, which left transcript and framebuffer byte-identical — and
+98,125 after ADR-0003 `poll_key` (syscall 20), whose libv growth makes every app image
+148 B (snake +232 B), so the transcript differs in the boot `syscalls:` line, the `disk:`
sector count and the `ls` sizes only; goldens re-pinned — and +217,733 after two-class
register allocation (`s0`–`s5` for barrier-crossing intervals; cumulative fetched chain:
37,933,892 +98,125 (poll_key) = 38,032,017, +217,733 (regalloc `s0`–`s5`) = 38,249,750, +336 (FS reserved-name check/boot path), +2,245,529 (`edit` app + shell help/disk) = 40,495,615, +19,780 (`edit` burst-batched key loop, +240 B image) = 40,515,395, +4,136 (`edit` 80-col line-length guard, +48 B image) = 40,519,531, +39,298 (`edit` join guard, `ls` edit size 22404→22866 B, disk 264→265 sectors) = 40,558,829, +378,938 (OS/fs/README edit app-list fix, +31 B) = 40,937,767, +227,780 (ADR-0004 `wait_gen`/`pid_gen` syscalls 21/22; `libv`/shell growth, disk 265→270 sectors) = 41,165,547, −6,126 (plasma loop-until-`q` + edit F2/F4 footer; `ls` plasma 11890→11825 B, edit 23186→23178 B) = 41,159,421);
the regalloc step's per-function save/restore slots grow every app image (kernel +856 B,
disk 218→220 sectors), so its transcript diff is the `disk:` sector count and the `ls`
sizes only, goldens re-pinned (the +336 FS step leaves transcript/framebuffer unchanged):

| | native `vrun` | wasm `vshow` |
|---|---|---|
| transcript sha256 | `92d2be6848aee889e8eca778e02a85e63a143e3e7fc58aef0ebcdf5bf617b511` | `92d2be6848aee889e8eca778e02a85e63a143e3e7fc58aef0ebcdf5bf617b511` (byte-identical) |
| transcript FNV-1a | `0x423f3b226c18f379` | `0x423f3b226c18f379` |
| framebuffer FNV-1a | `0xba873e6cb925b2e5` | `0xba873e6cb925b2e5` |
| instructions fetched | `41,159,421` | `41,159,421` |
| disk | 270 sectors / 138,240 B, 8 files | 270 sectors / 138,240 B, 8 files (embedded) |
| wasm | 953,067 B, sha256 `c6c43a8fd058f6ac9805a5082f703f1b1b45e57260373e90ff41b8f6cc39dd68` | same module |
| halt | exit 0 | status 1 (halt 0) |

`vshow_instr_count` is the fetched count. `vrun`'s `steps` counter also includes WFI-wake retires,
which retire without a fetch (`Cpu/README.md` v1 semantics note 9); the canonical run shows
`steps=41,159,454`, `fetched=41,159,421` (was `220,884,459` fetched before the GPU scroll submit; the +2,848 since is the wait pid-generation kernel paths, and word-wise `__memcpy` added a further +31,766 fetched — every app image +52 B; FS hardening added a further +19,202 fetched — transcript/framebuffer unchanged; ADR-0003 `poll_key` added a further +98,125 fetched — every app image +148 B (snake +232 B), disk 214→218 sectors, transcript/framebuffer re-pinned; two-class regalloc `s0`–`s5` added a further +217,733 fetched — per-function save/restore slots grow every app image, disk 218→220 sectors, transcript/framebuffer re-pinned; FS reserved-name check/boot path added a further +336 fetched — transcript/framebuffer unchanged; the `edit` app (with shell help/disk changes) added a further +2,245,529 fetched — disk 220→264 sectors, 8 files, transcript/framebuffer re-pinned; the `edit` burst-batched key loop added a further +19,780 fetched — `ls` edit size 22116→22356 B only, transcript/framebuffer re-pinned; the `edit` 80-col line-length guard added a further +4,136 fetched — `ls` edit size 22356→22404 B only, transcript/framebuffer re-pinned; the `edit` join guard added a further +39,298 fetched — `ls` edit size 22404→22866 B, disk 264→265 sectors, transcript/framebuffer re-pinned; the `OS/fs/README` edit app-list fix added a further +378,938 fetched — `ls` size and `cat /README` output changed (file +31 B, now 720 B), transcript/framebuffer re-pinned; ADR-0004 `wait_gen`/`pid_gen` (syscalls 21/22) added a further +227,780 fetched — `libv`/shell growth, disk 265→270 sectors, transcript/framebuffer re-pinned; the plasma loop + edit F2/F4 footer removed a further −6,126 fetched — `ls` plasma/edit sizes only, transcript/framebuffer re-pinned).
Both machines expose the same fetched count.

## The page

The shipped site is six static pages sharing one stylesheet and nav (`web/index.html`,
`architecture.html`, `language.html`, `programs.html`, `proof.html`, `learn.html`), adopted from the round-2
bake-off winner (`variants/default/`). Only `index.html` loads `app.js`: it carries the live
640 × 480 `<canvas>`, terminal, trace pane and compile panel exactly as before. The other pages
are content-only (no `app.js`, no machine): Architecture walks the CPU/GPU/OS/toolchain layers
with the stack diagram and spec tables; Language tours V-lang and links to the live compile
panel (`index.html#compile`); Programs presents shell + the six apps, each card deep-linking to
`index.html?app=<name>`; Proof collects the determinism/parity/build evidence; Learn walks
build-your-own chapters (CPU → GPU → Language → OS → Toolchain) from this repo's history, each
with try-it links into the live exhibit.

Deep-link autostart: `index.html?app=plasma` (also paint/snake/vtext/gputest/edit) boots the
machine and launches that app with no clicks — `app.js` validates the value against
`CANONICAL_APPS`, sets the existing pending-run state, and replays through the normal run-button
handler. Unknown/missing values are ignored; a plain `index.html` load behaves exactly as before.

`web/app.js` (index only):

- instantiates the machine module once and calls `vshow_create(0, 0, 0, 0)` (embedded images)
  (plus a second, lazily instantiated compile-only instance — see the compile panel above);
- pumps `vshow_step` in `requestAnimationFrame` slices of 100,000 steps (10,000 while plasma is
  foreground) for at most ~10 ms of stepping per frame, then renders in the same callback;
- copies the framebuffer into an `ImageData`, the transcript bytes into the terminal, and the
  trace text into the trace pane;
- forwards keystrokes (printable ASCII, Enter, Backspace, Tab, Escape, arrows as `ESC [ A/B/C/D`)
  to `vshow_key`;
- **pauses stepping after ~1 s with no visible progress** — neither new transcript (console)
  output nor a changed framebuffer — once the shell has appeared, so reading the page does not
  burn the 400 M-step session budget (any key or button resumes). This is a page-level throttle —
  the machine state is untouched; the step loop is simply not called. Before the shell prints its
  prompt the throttle never engages, so boot always runs to completion. A silent app blocked on a
  key pauses, while snake turns and plasma frames keep changing the framebuffer and never pause.

Buttons: **Boot**, **Reset**, then all six run buttons in shell-canonical order (the order the
shell's `help` lists in `OS/apps/shell.vl`): **Run paint**, **Run snake**, **Run plasma**,
**Run vtext**, **Run gputest**, **Run edit**. The run buttons queue `run <app>\n` on the emulated
keyboard, exactly like `vrun --keys`, after waiting for (or asking any foreground app to quit back
to) the shell prompt first. Switching away from an app started via these buttons sends that app's
quit key: `q` for paint/snake/plasma/vtext (gputest self-exits), but **Esc then `y`** for edit —
edit consumes `q` as inserted text, while its Esc path quits immediately when unmodified and
treats the following `y` as the discard-confirm when modified. An app started by typing
`run <app>` (or the bare `<app>` alias) manually at the terminal prompt is tracked as the
foreground app too, and that tracking is dropped once the app has exited and the shell prompt
has returned, so a later button switch never sends a stale quit key. While edit's Ctrl+S dump
is showing, a button switch sends nothing and polls for the editor redraw after a manual dump
dismissal (the dump's transcript tail is edit's `--- END DUMP: ... ---` line; the dismissal
repaint itself is framebuffer-only), aborting fail-safe on timeout; if edit's discard-confirm
is already pending (physical Esc; the confirm prompt is framebuffer-only), only the `y` answer
is sent. When no app is foreground and the shell prompt line itself is showing (empty or
partial), the switch sends no quit key and skips the quit wait entirely, going straight to the
settle loop. Clearing a partial shell line before injecting the run line is a bounded settle loop
that re-snapshots the prompt line after each round of backspaces.

The instruction meter shows fetched instruction words against the session cap as
`N / 400,000,000 · P% used` (percent = floor(N × 100 / cap), capped at 100; the cap is read from
the module's `vshow_max_steps` export, smoke-pinned to `MAX_STEPS`). Honest wording: the
numerator is the fetched count, while the 400,000,000 cap is `vshow`'s `MAX_STEPS` enforced on
machine steps (`Showcase/vshow/src/lib.rs`); the fetched-vs-steps delta is tiny (canonical 33) and
the trace pane note explains the difference.

## Tests

```bash
node Showcase/test/smoke.mjs          # the automated gate (requires Showcase/dist/)
python3 Showcase/test/screenshot.py   # browser boot + screenshots (/var/tmp/opencode/shots/)
node Showcase/test/capture.mjs --check  # canonical capture gate: dumped-frame hashes vs test/capture.golden (prereq: dist built + Node >= 18 only; no ffmpeg, no docs/assets writes; regenerate golden with --update-golden)
node Showcase/test/capture.mjs        # regenerates docs/assets brag GIF/MP4 from deterministic guest frames (prereq: dist built + ffmpeg + DejaVu font; frames to /var/tmp/opencode/p5-frames)
python3 Showcase/test/variants2-shots.py  # bake-off round-2 harness (not shipped-page gate; variants only)
```

`smoke.mjs` instantiates the module with no imports, boots the embedded V-OS, types the canonical
script on the emulated keyboard, and asserts: the export surface, the halt status, the prompt and
README in the transcript, non-background text pixels in the framebuffer, a non-zero instruction
count, a recorded `halt` step in the trace, a clean `goodbye` shutdown, and — with a second
independent instance — byte-identical transcript and framebuffer plus an identical instruction count
(ABI §6 determinism).

`screenshot.py` serves `dist/` on an ephemeral loopback port, boots in headless Chromium, types
`help`, asserts the prompt and help listing, checks the canvas has non-background pixels, captures
`s8-web.png`, then runs `plasma`, asserts a full-screen shader frame (≥ 64 canvas colours) and
captures `s8-web-plasma.png`. The regression also includes an edit segment in a fresh Reset
session (Reset+Boot, since the preceding segments exhaust the session step budget), with a
Ctrl+S dump capture (`p2-edit-screen.png` / `p2-edit-dump.png`), and a P4 segment in a fresh
Reset+Boot session asserting the six run buttons in shell order, the budget-meter format
(`N / 400,000,000 · P% used`), and the edit→paint switch-away (Esc+y teardown) via the real buttons
(`p4-buttons-meter.png`), plus P4-residuals segments in fresh Reset+Boot sessions (a+b in one
session, then one session each for the slash-form, dump, quit-confirm, and partial-line cases) covering
manual `run edit`/`run /edit` tracking, manual-quit stale clearing, Ctrl+S dump/quit-confirm
gating, and a partial shell line cleared by a Run button (`p4-residual-paint.png`). It fails on any
page or console error. Keep the screenshots it captures; they are the record of the run.

Native unit tests (`cargo test -p vshow`) pin terminal status paths 2 (halt-nonzero), 3 (unhandled trap) and 4 (deadlock) with synthetic `vasm`-assembled images, while the status-5 budget test is `#[ignore]`d because it runs 400M steps and must be run explicitly in the release profile (`cargo test --release -p vshow --lib tests::budget_exhaustion_reports_status_5 -- --ignored --exact --nocapture`).

## Constraints (deliberate)

- No network requests after load: the page fetches only `vshow.wasm` from its own origin.
- No WASI: the module has zero imports (verified by `WebAssembly.instantiate(bytes, {})` in the
  smoke gate).
- The kernel and disk images are compiled in; changing the OS changes the wasm hash.
- One session per page load: `MAX_STEPS` (400 M) bounds a runaway program, and `Reset` always
  recovers. The canonical boot-to-`exit` script spends 41,159,421 of it.
- The trace is a 32-entry ring, formatted on demand; the full native trace remains `vrun --trace`.
