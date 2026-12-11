# default — round-2 builder notes

## Design / IA
- **Vision:** paper lab-bench. Warm paper sheets, ink rules, hard offset shadows,
  serif display (Iowan/Palatino/Georgia stack) + system sans + mono labels;
  the machine stays in dark instrument panels so the exhibit pops off the page.
- **Pages:** `index` (hero + live machine + compile panel + fact strip),
  `architecture` (redrawn stack SVG, facts unchanged + 4 spec tables + build steps),
  `language` (5 rules + real fib excerpt annotated + link to `index.html#compile`),
  `programs` (shell card + 6 typographic cards, each `index.html?app=<name>`),
  `proof` (extra page: determinism, native↔wasm parity, honesty invariants,
  clean-clone build commands) — invented beyond the minimum set.
- Shared sticky nav + footer on every page; `aria-current="page"` per page.

## Conflicts + resolutions
- Webfonts demanded by taste vs packet "no external requests": used local
  system stacks only (serif/sans/mono) — zero requests after load.
- No copied binary assets: program cards are typographic (key chips, numbers),
  so nothing in `docs/assets/` was needed; no hotlinks anywhere.
- Dark shipped theme vs light paper: kept canvas/terminal/trace/compile-output
  dark (`#screen` pixelated, scales down) so the instrument reads as hardware.

## Verification (staged beside Showcase/dist app.js+vshow.wasm, Playwright/Chromium)
- [x] Index id contract: all 18 ids ×1, canvas 640×480/tabindex/aria-label,
      6×`data-run` in order, `role="group"`, sibling `style.css`+`app.js`.
- [x] `compile-source` preset byte-identical to shipped (511 chars, script-compared).
- [x] Boot → shell prompt in terminal; Compile & run → `fib(10)=55` + assembly shown.
- [x] `?app=plasma` autostart: running, ~850 sampled colours, canvas shot viewed.
- [x] Programs cards: all 6 `?app=` links present; crawl: no missing internal targets.
- [x] No external requests (network listener); other pages load no `app.js`.
- [x] Desktop 1280 + 390px screenshots of all 5 pages, viewed; no h-overflow (DOM check).
- [x] Contrast pairs ≥5.2:1; `:focus-visible` outlines; reduced-motion block kills motion.

## Known defects / notes
- One captured plasma frame landed between presents (blank canvas instant);
  repeated sampling confirmed live frames — an app.js pacing trait, not a page defect.
- Meter count wraps to two lines at narrow widths (column stacking on mobile).
- Shots are evidence only in /var/tmp/opencode/shots/default-*.png (not shipped).
