# Bake-off round 2 — shared starting packet (same for every builder)

Ground-up multi-page redesign of the VL Stack showcase frontend. Round 1
(`Showcase/variants-round1/`) only reskinned the old single page; round 2 invents
the site structure. **Design, IA beyond the minimum below, layout, typography,
colour, and copy voice are entirely each builder's.** What is locked: the facts,
the honesty invariants, the minimum page set, and the live-function contract.

## Minimum page set (multi-page files, shared nav on every page)

- `index.html` — the live exhibit: the running machine (canvas, controls, meters,
  UART terminal, instruction trace) **and** the compile panel, functionally
  identical to the shipped page (contract below). This is the hero page.
- `architecture.html` — how the stack fits together: CPU, GPU, OS, toolchain.
  Must cover, factually: vCPU (custom 32-bit fixed-width RISC, machine-mode only,
  no paging/FPU, 4 MiB RAM, timer/UART/keyboard/disk devices, trap engine);
  vGPU (640×480 framebuffer, synchronous 32-byte command ring — FILL/LINE/TRI/
  SPRITE/SHADE/PRESENT — spark fragment shader VM); V-OS (single address space,
  8 app slots of 64 KiB, preemptive round-robin 10-tick slices, VBFS read-only
  flat filesystem, syscall surface incl. console/GPU/filesystem, shell);
  toolchain (V-lang → vasm → .vbin image, loader checks, wasm module with a raw
  C ABI — thirteen machine functions + nine compile functions, imports nothing).
  The shipped page's inline SVG stack diagram (`Showcase/web/index.html`) may be
  reused/redrawn — its facts must stay true.
- `language.html` — the V-lang tour: strict C-like systems language, 32-bit
  integers only, no implicit conversions, pointers/structs/arrays, `extern`
  syscall/MMIO builtins, spark shader subset (straight-line arithmetic).
  Include at least one real code excerpt (the preset fib snippet from the shipped
  page is fine) and link to the live compile panel (`index.html#compile`).
- `programs.html` — one card/section per in-machine program, each with a
  **live-launch link** `index.html?app=<name>` (autostart is implemented in
  `app.js`): paint, snake, plasma, vtext, gputest, edit. Facts per program:
  - **shell** — the prompt itself: `help`, `ls`, `cat /README`, `run <app>`
    (bare name aliases `run`), `exit`; line editing with backspace. (Link: plain `index.html`.)
  - **paint** — four deterministic GPU scenes on keys `1`–`4` (fills, line fan,
    triangle sunburst, sprite gallery); `q` quits.
  - **snake** — timer-paced, `w/a/s/d` steer, `q` quits, score on framebuffer,
    wall/self collision ends the game.
  - **plasma** — fragment shader compiled to spark at build time, uploaded via the
    GPU driver; loops shading frames until `q`.
  - **vtext** — paginated text reader (26 rows/page, space = next page, `q` quits)
    showing `/README`.
  - **gputest** — one-shot proof of FILL/LINE/TRI/SHADE + PRESENT through the
    driver, exits 0 on its own.
  - **edit** — in-RAM text editor: `F2` new scratch, `F4` dump to terminal, `Esc`
    quit-confirm. **RAM-only: nothing is saved to disk (VBFS is read-only).**
- Extra pages/sections beyond these four are encouraged invention (e.g. a Proof /
  determinism page: same keystrokes → same transcript/framebuffer/instruction
  count, native↔wasm parity, clean-clone build commands). Name and design them freely.

## Locked facts (use exactly; invent nothing)

- Caption numbers: instruction cap **400,000,000** (session budget, meter shows
  fetched count + % used), framebuffer **640 × 480 RGBA8**, canonical script
  fetched count **41,159,421**, disk image **270 sectors / 8 files**, workspace
  tests **573 passed / 0 failed / 2 ignored** (at time of writing — phrase as
  "the workspace suite" if you don't want a stale number, or keep exact).
- Build/serve: `bash OS/build.sh && bash Showcase/build.sh`, then any static
  server over `Showcase/dist/`. One static page set + one `.wasm`; no network
  requests after load, no CDN, no third-party scripts.
- Determinism: no host clock/threads/randomness in the machine; the same
  keystrokes always produce the same transcript, framebuffer and count.

## Honesty invariants (meaning locked verbatim; wording may be restyled, never softened)

1. The compile panel runs the **host-side Rust V-lang compiler compiled to
   WebAssembly in the tab**, producing a halt-mode session on the emulated vCPU.
   It is **not compiling inside V-OS** — no kernel/shell/syscall/disk — and
   **nothing is saved**.
2. Exhibit pacing (snake/plasma slowed to human speed) is **page-side only**;
   guest timing is unchanged on the native runner.
3. **edit is RAM-only**; dumps go to the terminal, never to disk.
4. Headline claim (north-star, founder's words): "I designed the ISA, the machine,
   the toolchain, the language, the GPU, the kernel, the drivers, and the apps
   inside it — and you can boot it in your browser." Nothing is pre-rendered; no
   host code stands in for the machine; demos execute on the emulated machine.

## Live-function contract (index.html only — other pages load no app.js)

Your `index.html` must preserve every hook the shipped page has: `screen`
(canvas 640×480, tabindex 0, aria-label), `app-hint`, `edit-new`, `edit-dump`,
`boot`, `reset`, six `[data-run]` buttons (paint/snake/plasma/vtext/gputest/edit),
`state`, `instr`, `fb`, `terminal`, `trace`, `compile-source` (preset fib text
byte-identical to shipped), `compile-run`, `compile-status`, `compile-transcript`,
`compile-diag`, `compile-asm`; `aria-live` regions; controls `role="group"`.
Reference `style.css` and `app.js` as siblings exactly like the shipped page.
Deep-link autostart already works: `index.html?app=plasma` boots and launches
that app with zero clicks (unknown values ignored). Test it on your build.

## Assets you may copy into your folder (no hotlinking ../../ paths)

- `docs/assets/hero.gif`, `docs/assets/tour.mp4`, `docs/assets/hero-poster.png`
  (brag captures of the current build).
- Program visuals: capture your own staged screenshots (serve your folder beside
  `Showcase/dist/app.js`+`vshow.wasm` and screenshot the running apps), or use
  typographic/code cards. Captions must stay factual.

## Hard rules

- Static only: HTML/CSS (+ the shared sibling `app.js` on index). No frameworks,
  no build step, **no external requests** (system font stacks; if your skill
  demands webfonts, note the conflict and use local equivalents).
- Every page: works at 390px and desktop, no horizontal page overflow, visible
  focus, `prefers-reduced-motion` respected, AA text contrast, canvas keeps
  `image-rendering: pixelated` and scales down on small screens.
- Navigation must work file-to-file (`architecture.html` etc. as siblings).
- De-slop: no fake metrics/testimonials/logos, no lorem ipsum, no emoji icons.
  Every number on the page is from the locked facts above.
- Write only inside your own `Showcase/variants/<name>/` folder. `BUILDER-NOTES.md`
  (≤45 lines): manual steps followed, IA/design decisions, conflicts + resolutions,
  known defects, how you verified (checklist results).

## Evaluation (what will be checked — design for it)

Per variant: id contract on index; boot + plasma + compile-click live on index;
Programs-card autostart click-through (`?app=plasma` reaches plasma frames with
zero further clicks); broken-internal-link crawl; external-request sweep;
desktop + 390px screenshots of **every** page; overflow checks; vision inspection.
