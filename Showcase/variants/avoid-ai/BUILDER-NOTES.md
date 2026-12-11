# Builder notes — avoid-ai, round 2

## Skill steps followed (avoid-ai-design, manual read first)
1. Scope: shipped `Showcase/web/` (index+css) as baseline; ground-up multi-page `rebuild` depth.
2. Scan: ran scanner on shipped files — P1 SD2/SD9/SD4 + K4, P2 SD8/SD4m (near-black+acid-green template).
3. Render: judged baseline from source; no baseline screenshot taken (inferred, code-certain scan).
4. Audit: merged scan into plan; no P0 in shipped page, but stack read as template.
5. Ground/plan: direction from subject — a printed service manual around a booted machine.
   Tokens locked in `DESIGN.md` (paper #e7eae6, ink, petrol #0b5a56, machine-window dark only).
6. Default review: refused SD1/SD2/SD4/SD5/SD6/SD8/SD9, emerald reflex, pill buttons, one-accent-word.
7. Calibrate: standalone multi-page site, so rebuild, one shared contract for all pages.
8. Rewrite: 5 pages + shared `style.css` + `DESIGN.md`, from the contract, not per-page.
9. Re-scan: 0 P0, 0 P1. One P2 SD4d remains on the locked meter strings (brief-earned, kept).

## IA / design decisions
- Pages: index (live exhibit+compile), architecture, language, programs, proof (extra).
- Shared header nav + footer verbatim on every page; current page marked with aria-current.
- Signature: rating-plate aside with locked numbers; dotted contents leaders on index;
  vertical bus joining architecture layers; programs as a disk contents listing, no card grid.
- Serif display (Georgia stack) + system sans; mono only for machine-emitted text/code.
- Light sheet pages; dark only inside device windows (screen, UART, trace, code).

## Conflicts (site/packet wins, per instructions)
- Skill examples lean on webfonts: packet forbids external requests, so system/local stacks used.
- Skill wants scanner-clean: locked meter format "0 / 400,000,000 · 0% used" kept byte-as-shipped;
  it trips SD4d (P2) and the scanner has no working ignore for that ID suffix — accepted, documented.
- K7 focus hits are scanner false positives (focus styles live in external style.css);
  marked with file ignore comments. A2 placeholders are shipped app.js states, kept verbatim.
- No violet/blue webfont, CDN, framework or build step added. `app.js`/`vshow.wasm` not copied
  into this folder; index references them as siblings exactly like the shipped page.

## Verification (staged beside Showcase/dist: app.js + vshow.wasm copied into a staging dir)
- 28/28 Playwright checks passed: id contract, 6 data-run, group role, aria-live, canvas attrs.
- Boot click reached shell prompt; plasma button and `?app=plasma` autostart both shaded frames
  (hint "Q back", >200 sampled colours); compile click printed `fib(10)=55`, halted exit 0.
- No app.js on non-index pages; no external requests; internal link crawl clean.
- Preset textarea byte-identical to shipped (511 chars, script-compared).
- Desktop (1280) + 390px screenshots of all 5 pages taken and visually inspected; no h-overflow.
  One defect found in inspection (compile outputs inherited dark background) and fixed, re-verified.
- Contrast computed for all text tokens: all >= 4.89:1 (AA). Reduced-motion block present.

## Known defects / limits
- Hero poster is the shipped capture asset; it is labelled as a capture, never as the live machine.
- Test-count figure (573/0/2) is as-locked in the packet and may stale; page phrases it as recorded.
- Variant folder needs app.js+vshow.wasm staged beside it to run (by design, per packet).
