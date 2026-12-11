# Builder notes — design-studio (round 2)

## Manual steps followed (DESIGN.md, read first)
1. `:root` verbatim: obsidian/surface/surface-2/fg/muted/border, phosphor `--accent` +
   `--accent-on`; no gradients/shadows, hairline-only depth, specular inset only.
2. Serif display 600/−0.028em dual-tone headline over grotesk body + mono labels
   (+0.07em); tabular numerics in meters/panes. Buttons 6px/9×16, primary accent fill.
3. Hero = multi-pane `.app-window` (traffic lights, active tab); `.bento-hairline`
   flush cells for proof + programs; sections hairline-separated, each `data-design-id`.
4. Tables only in `.tablewrap` scrollers; 1180px container, 32px gutters, one column
   ≤1023px and at 390px with no page h-overflow; focus outlines + reduced-motion rules.

## IA / design decisions
- Four pages, shared sticky topnav: Exhibit (live window + compile + proof bento),
  Architecture (redrawn stack SVG; CPU/GPU/OS/toolchain tables), Language (rules table,
  preset excerpt, `#compile` links), Programs (poster + 7 cards, `index.html?app=…`).
- Round-1 lesson first: terminal/trace flex-fill the window row, 15rem floor, internal
  scroll; compile panes fixed 10rem/15rem, textarea 21rem; hint/meters/bar reserve
  min-heights — growing output shifts nothing.
- Index keeps every shipped hook/id, six `data-run`, `role="group"`, aria-live, and the
  fib preset byte-identical (extraction diff). Shipped `app.js` copied unchanged, index only.

## Conflicts + resolutions
- Named webfonts vs no-external-requests: manual's own system stacks only, zero fetches.
- No warn/error token: `--fg` + weight/underline, with CSS warning comment; no new hues.
- ≤2 accent moments/viewport: accent = headline em, primaries, current-nav underline,
  one traffic light; kickers/card tags toned to fg/muted. No raw hex outside `:root`.

## Verification (staged beside dist + `vshow.wasm`, http.server, Playwright)
- Boot: `waiting for input · stepping paused`, UART boot banner. PASS
- Plasma: running/`Q back`; compile-run dy=0.0/dx=0 after 6s, terminal internal scroll
  (391/1623). PASS — the round-1 layout-shift failure does not recur.
- Compile: `halted (exit 0) · 1192 instructions`, transcript `fib(10)=55`, asm shown. PASS
- `?app=plasma` fresh: running, `Q back`, ~41M instr, zero clicks. PASS
- 1280px + 390px screenshots of all pages (`/var/tmp/opencode/shots/design-studio/`),
  scrollWidth==clientWidth everywhere, zero external requests. PASS

## Known defects
- Tables scroll inside `.tablewrap` at 390px by manual design; the page never does.
- Pre-boot panes are tall empty boxes — the definite-height trade-off against shift.
- `hero-poster.png` (319K) is a brag capture of the current build; captions say so.

Orchestrator reconciliation (2026-12-12): variant-local app.js/vshow.wasm copies removed — they were byte-identical to Showcase/dist (sha verified); the evaluation harness stages the dist copies beside this folder.
