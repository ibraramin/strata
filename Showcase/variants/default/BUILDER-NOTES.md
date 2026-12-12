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

## Adoption width fix (founder: huge side margins on wide screens)
- Cause: `.wrap` capped at 1180px and `#screen` fixed at 640px stranded the canvas.
- Fix: `.wrap { width: min(2048px, 100% - 4rem) }`; `#screen { width: 100% }`
  (pixelated kept). Measured wrap: 1856px/96.7% @1920, 2048px/80.0% @2560,
  364px @390. Canvas fills frame 100% @1920 (1018px) and @390 (322px);
  no h-overflow on any page @1920/2560/390; prose ch-caps unchanged.
  Re-verified live: boot→prompt, compile fib(10)=55, plasma autostart.

## Known defects / notes
- One captured plasma frame landed between presents (blank canvas instant);
  repeated sampling confirmed live frames — an app.js pacing trait, not a page defect.
- Meter count wraps at narrow widths; shots live only in /var/tmp/opencode/shots/default-*.png.

## Learn page + Figure 1 redraw (round-3 addendum)
- Figure 1: same viewBox/labels/layer order; restyled lab-bench (ink 2px rules, offset tan shadow rects, amber top rules/connectors, slightly larger mono). No facts added/removed.
- `learn.html` added (CPU/GPU/Language/OS/Toolchain, S1–S8 milestones); Learn nav after Programs on all 6 pages, `aria-current` only on learn.
- Workspace figure uses 574/0/2 per orchestrator canonical (PACKET text says 573 — flagged, not silently changed elsewhere).
- Checked: nav/link grep sanity, SVG label inventory vs original, no external refs in learn.html.

## Architecture revamp + human copy pass (round-4 addendum)
- Figure 1 kept as orientation map; figcaption + SVG desc now say toolchain is build-time on host and vshow hosts the whole machine. No timeline reading.
- Label title changes only (2 of 16): "toolchain — build-time (Rust host)"; "vshow — wasm32 · hosts the whole machine". All sub-label facts unchanged.
- Four flow strips under Figure 1 (Boot/Syscall/GPU submit/Browser compile), anchored to §01–§04; strips stack at 390px, Flow 4 is a dashed teal "outside V-OS" lane.
- Flow sources: Boot OS.md §2–3/§8 + ABI.md §1 + MEMORY-MAP §2; Syscall ABI.md §2–3 + OS.md §4/§7; GPU OS.md §7 + ABI.md syscall 13 + MEMORY-MAP §3/§3.1; Compile PACKET invariants + ABI.md rt0-halt.
- GPU wording unified everywhere: five drawing verbs (FILL/LINE/TRI/SPRITE/SHADE) as ring records; PRESENT appended by driver on submit flag set.
- Copy pass all 6 pages: em-dashes 105→12 (titles, diagram labels, verbatim founder quote only); Learn's 15 templated labels varied per chapter; self-praising meta-honesty lines deleted, locked facts kept.
- Fixed: 573→574/0/2 on index+proof; "four short reads" resolved by adding Learn+Proof cards (now five); "fastest way"/"hold in your head"/"whole deployment story"/"already booted" rewritten; Launch → arrows removed.
- Founder quote verbatim on index (+learn); proof claim shortened to a pointer to the full wording, not softened. Locked meanings untouched everywhere.
- Checks: link/anchor crawl clean, index id contract intact, no external refs, canonical numbers only; Playwright 390px+desktop screenshots viewed, 0px h-overflow (/var/tmp/opencode/shots/default-arch-flow*.png).
- Conflict: PACKET still says 573 tests; used canonical 574/0/2 per brief (flagged here, not silently).
