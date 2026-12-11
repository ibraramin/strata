# anti-slop round 2: builder notes

## Manual steps (antislop.md, Mode During)
- Design Read: a working-machine exhibit for a technical visitor who wants proof, in a bench-manual/datasheet language, dial ENERGY 1 / RHYTHM 2 / MOTION 1.
- Purpose test per technique (R-31, written in style.css header): paper and ruled spec rows serve measured facts; the single dark surface is the machine itself; rust appears only for actions and focus; serif carries prose, mono values and code; square corners, no pill, glass, gradient, glow, icon, badge, arrow, or fake-terminal decoration.
- Hard gates while building: R-02 no em dash, R-03 no overflow at 390px, R-17/R-36 only packet numbers, R-24/R-26 every link real, R-25 AA text, R-32 visible focus, R-39 semantics and 44px targets, R-40 sized image.
- Liveliness: one focal point per screen (screen, diagram, excerpt, launch rows), one accent, one motif (ruled spec rows), whitespace as structure.

## IA decisions
- Four pages: index (live machine, spec strip under the bench, compile panel), architecture (redrawn diagram plus one spec table per layer), language (rules, real fib excerpt, compile link), programs (shell plus six apps as ruled rows, each a real autostart link). Sections vary by content for RHYTHM 2; no card grid, no template hero, no extra page.
- Copied used asset only: docs/assets/hero-poster.png, captioned as a plasma frame from the current build, with width and height.

## Conflicts and resolutions
- Webfonts: antislop wants chosen typefaces, packet bans external requests. Local system stacks used (Iowan/Palatino/Georgia serif, system sans, ui-monospace) for the prose/data split. Packet wins.
- R-37: no DESIGN.md exists; the packet is the supplied direction, so dials come from it instead of the draft default.
- Founder quote contains an em dash, forbidden by R-02. Words kept verbatim, dash became a comma. No em dash character in any file here.
- R-40: the hero is the live canvas, not an img; the one poster image is sized, eager, and not presented as a product shot.

## Known defects
- Contrast checked by palette selection, not with a contrast tool.
- Programs shell sample is a labelled command example, not a captured transcript.

## Verification
- Staged beside Showcase/dist (app.js, vshow.wasm copied in), served on loopback.
- Command: python3 Showcase/test/variants2-shots.py --variant anti-slop
  Result: PASS. Boot, plasma, compile click, and ?app=plasma autostart ok; no page errors; overflow 0 on every page at 1440px and 390px.
- Compile preset verified byte-identical to Showcase/web/index.html by script. HTML/CSS/MD swept: no em dash, no http(s) external references.
- Screenshots inspected by eye in /var/tmp/opencode/shots/anti-slop-r2/ (index desktop and mobile, architecture, language, programs, live plasma with trace and meters).
- Delivery Gate: Hard Gate PASS (harness plus sweeps); Purpose-Gate PASS (reasons in style.css header and above); Liveliness PASS (declared dials held); Craftsmanship PASS (no fabricated claims; CTAs specific, e.g. "Run plasma").
