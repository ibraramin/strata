# anti-slop rendition: builder notes
Mode: during (session asked to build following the manual).
Design Read: working exhibit for technical visitors, printed datasheet language.
Dials: ENERGY 1 / RHYTHM 2 / MOTION 1. Direction from BRIEF.md and the
product itself (R-37); no DESIGN.md was invented.
Steps followed (antislop.md): purpose test with one-line reasons (R-31, C-1
to C-5); Hard Gate scan (R-17, R-18, R-26, R-27, R-36, R-38); Purpose-Gate
scan, no gradients, glass, glow, pills, generic icons, or template
animation (R-01, R-04, R-10 to R-14, R-19); 44px targets, pointer cursors,
visible focus, labels, AA contrast, reduced-motion stop (R-03, R-25, R-32,
R-39); Delivery Gate by inspection plus the live test below.
Decisions, each with its reason:
- Paper, ink, one vermilion accent: a spec sheet for a machine, and the
  dark framebuffer becomes the single focal point.
- Serif display, system sans body, mono only for machine output (terminal,
  trace, meters, code, diagram): type follows content (R-06).
- Square 2px corners and ruled meter rows, not cards: meters are registers.
- Dark UART/trace panes on light paper: dark only where machine text
  appears, not a default tech theme (R-21).
- RHYTHM 2: instrument panel, worksheet, spec sheet. MOTION 1, because the
  machine on the canvas is already moving (R-19).
Conflicts, resolved for the brief (brief wins):
- R-02 bans em dashes, but BRIEF keeps honesty copy, title, status and
  labels verbatim, which contain them. Kept verbatim (14, all shipped);
  no new em dash in my copy, CSS, or notes.
- Webfont guidance conflicts with no-external-requests, so system stacks
  stand in, serif first for display.
- R-34: no theme toggle is shipped, so no second theme can break.
Checks run (app.js and vshow.wasm staged beside the page, then removed):
- Contract script: 18 ids once each, 6 data-run buttons, aria-live x3,
  canvas 640x480 tabindex 0, SVG titles kept, preset byte-identical.
- Live Playwright: Boot ran, Run plasma shaded frames, Compile and run
  printed fib(10)=55, status halted (exit 0), no console errors.
- Overflow 0 at 1400px and 390px; canvas 330x248 at 390px, pixelated.
- Contrast computed for 15 text pairs: all between 5.1:1 and 15.6:1.
- Screenshots: /var/tmp/opencode/shots/anti-slop-desktop-full.png and
  anti-slop-390-full.png, plasma running with the machine booted.
Known defects: a clicked Run button keeps its hover inversion in a
screenshot until the pointer moves (cosmetic). Diagram sub-labels are
small at 390px, as in the shipped page; the SVG scales, no overflow.
