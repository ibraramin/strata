# Hallmark round 2 — builder notes

## Manual steps and draw
- Read vendor hallmark AGENTS.md, README.md, then skills/hallmark/SKILL.md (Floor, flow, gates tiers).
- Pre-flight from PACKET.md and shipped Showcase/web/index.html: locked IDs, sibling app.js, locked facts.
- Deal: `theme.mjs deal --genre modern-minimal` → picked Blueprint 2/3 (seed stack-bootable…469b).
- Draw: `theme.mjs draw --material product --job try --theme blueprint` → 964d0c, Stage hero, masthead nav, colophon footer.
- Scaffold tokens read; stamp and critique lines are the first lines of style.css. Picks: Blueprint cyanotype
  (Prussian sheet, white line only signal, square keylines, dimension strings for real measures only);
  signature = the live canvas staged as the hero, Boot beside it.

## Design and IA
- Site: index (live exhibit + compile panel), architecture (redrawn stack SVG + register tables),
  language (rules + real fib preset + link to index.html#compile), programs (7 cards, live-launch
  links index.html?app=<name>, shell plain index.html, edit RAM-only stated), proof (extra page:
  determinism, 41,159,421 against 400,000,000 budget drawn to scale, clean-clone build, tour.mp4).
- Shared masthead nav and colophon footer on every page; app.js only on index; style.css shared.
- Index keeps every shipped hook: screen/app-hint/edit-new/edit-dump/boot/reset, six data-run,
  state/instr/fb, terminal, trace, all compile-* ids, aria-live regions, controls role=group.
- Panes have definite whole-line heights; #trace ends exactly on a line boundary (padding-bottom 0).

## Conflicts and resolutions
- Webfonts vs packet (no external requests): system stacks stand in for Chakra Petch/IBM Plex; waived in stamp.
- Library photos vs real product: no stock; the running machine, copied hero-poster.png and tour.mp4 are the imagery.
- Draw suggested platforms/before-after/download sections: swapped for packet IA; kept job action (Boot/Run) beside the screen.
- Founder quote em dash vs Hallmark gate 19: comma restyle, meaning unchanged (packet allows restyled wording).
- Hero fold 1280×800: capped screen frame at 560px so headline, sentence and Boot all fit the first screen.
- Word-count WARN (58): answered, packet-mandated facts and the preset program exceed 450 words by design.

## Verification (staged beside Showcase/dist: copied vshow.wasm + app.js to a staging dir, served locally)
- Python checks: all 18 ids present once, six data-run values, canvas 640×480 tabindex/aria-label,
  compile preset byte-identical to shipped (511 chars), internal-link crawl clean, no external requests.
- Playwright (Chromium): index Boot click → shell prompt on UART, canvas non-blank;
  Compile & run → halted exit 0, transcript `fib(10)=55`; `?app=plasma` fresh load → running, frames drawn.
- Screenshots looked at: /var/tmp/opencode/shots/hallmark-index-fold.png, hallmark-index-desktop.png,
  hallmark-plasma-autostart.png, hallmark-{architecture,language,programs,proof}-{desktop,mobile}.png.
- Overflow: 0px horizontal overflow on every page at 1280 and 390. Focus lands visibly; reduced-motion respected.
- sloplint (static, --render off): 0 FAIL, 0 REFLEX, 5 WARN (all gate 58 word count, answered above).
  Render tier needs puppeteer-core, unavailable; Playwright above covered the live checks instead.

## Known defects
- Gate 58 word-count warnings remain on all pages (see conflict note); no other open lint findings.
- Canvas is black before Boot, as on the shipped page; intended.
- No wasm bundled in this folder by design: stage vshow.wasm from Showcase/dist beside these files to run.

Orchestrator reconciliation (2026-12-12): variant-local app.js/vshow.wasm copies removed — they were byte-identical to Showcase/dist (sha verified); the evaluation harness stages the dist copies beside this folder.
