# Bake-off brief — VL Stack frontend renditions (shared facts, use exactly these)

Product: VL Stack — a self-built computing stack (custom 32-bit CPU, GPU with shader VM,
systems language, OS written in that language) compiled to WebAssembly and booted in this page.
This page is a *working exhibit*, not a marketing mock: the canvas is the machine's live
framebuffer, the terminal is its UART, the trace is its step log, and the compile panel runs a
real (host-side Rust→wasm) compiler driving a halt-mode session on the emulated vCPU.

## Source of truth for copy and structure

- Start from the shipped page: `Showcase/web/index.html` + `Showcase/web/style.css`
  (read both). Keep its **section anatomy in this order**: masthead (kicker, H1, lede) →
  exhibit (screen panel with controls/meters, then UART + trace panes) → compile section →
  "What is actually running" docs (SVG stack diagram + claim/nothing-faked/raw-C-ABI/what-to-try) → footer.
- **Verbatim honesty copy — change nothing:** the compile-honesty paragraph
  ("This is not compiling inside V-OS … nothing is saved"), the pacing note
  ("Exhibit pacing slows snake/plasma to human speed in the browser; guest timing is unchanged
  on the native runner"), the trace pane note, the H1 "Boot a computer that was built from
  scratch.", title/meta description, and all button/meter labels ("Boot", "Reset",
  "Run paint/snake/plasma/vtext/gputest/edit", "instructions fetched", "UART terminal",
  "Compile & run", …). Art-direct layout/type/colour freely; do not rewrite facts.
- The SVG architecture diagram may be restyled but must keep its text content and
  `stack-title`/`stack-desc` accessibility titles.

## JS contract — every id/hook MUST survive (app.js drives the page)

`screen` (canvas 640×480, tabindex 0), `app-hint`, `edit-new`, `edit-dump`, `boot`, `reset`,
all six `[data-run]` buttons (paint/snake/plasma/vtext/gputest/edit), `state`, `instr`, `fb`,
`terminal`, `trace`, `compile-source` (textarea with the preset fib snippet — keep preset text
byte-identical), `compile-run`, `compile-status`, `compile-transcript`, `compile-diag`,
`compile-asm`. Also keep: `aria-live` regions, the controls `role="group"`, and canvas
`aria-label`. A variant that breaks Boot/Run/compile is a failed build, however pretty.

## Hard rules (site constraints win over any skill default — note conflicts in BUILDER-NOTES)

- Self-contained: your folder gets `index.html` + `style.css` (+ `BUILDER-NOTES.md`).
  Reference them as `style.css` / `app.js` siblings exactly like the shipped page
  (the evaluation harness stages your files beside the real `app.js` + `vshow.wasm`).
  **No external requests** (no CDN, no font loads, no analytics) — system font stacks only.
  If your skill demands webfonts/frameworks, note the conflict and use the closest local equivalent.
- No build step, no JS libraries. Do not edit `app.js`, `Showcase/web/`, or any other folder.
- Works at 390px and desktop widths: no horizontal overflow, canvas scales with
  `image-rendering: pixelated` preserved, visible focus outlines, `prefers-reduced-motion`
  respected, text contrast AA.
- Your rendition will be screenshotted **live** (machine booted, plasma running) at desktop
  and 390px — design for the running exhibit, and make sure the layout still reads well
  pre-boot (placeholder terminal/trace text, idle meters).
- This is a de-slop exercise: no gradient-blob SaaS hero, no fake metrics/testimonials/logos,
  no lorem ipsum, no emoji-as-icons. Every number/label on the page is real (400,000,000 cap,
  640×480 framebuffer, thirteen machine functions + nine compile functions).

## Deliverable per folder

`index.html`, `style.css`, `BUILDER-NOTES.md` (max ~40 lines: skill manual steps followed,
direction decisions, conflicts with the hard rules above and how resolved, gate/check results,
known defects). Screenshot yourself if you can; the harness screenshots every variant regardless.
