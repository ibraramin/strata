# frontend-design variant — builder notes

## Skill steps followed
1. Subject first: a self-built computer on a bench → silkscreened circuit board / test rig. Hero is the live exhibit (screen), not a headline treatment.
2. Pass-1 plan — tokens: board #113A2C, well #0B2A20, panel #174433, silk #EEF4EC, dim silk #BCD3C3, copper #E09A52, signal #FFD166. Type: local serif display (Iowan/Palatino/Georgia), system sans body/labels, mono only for machine output (terminal, trace, code, meters). Layout: two-column masthead, bezel monitor + UART/trace strips, compile fixture, docs — left-aligned.
3. Pass-2 review vs the skill's generic defaults: shipped look was near-black + acid mint + mono uppercase labels (defaults 2, 5) → revised to PCB green/copper, sentence-case sans labels, serif H1 with no single-word accent, varied radii (bezel 18px / modules 8px / chips 4px), no gradient washes or "→" additions.
4. Boldness spent once: copper bezel screws on the live screen + one copper trace drawn under the masthead on load (0.9s, off under reduced-motion). Rest quiet. Screenshot self-critique caught a pane-growth defect (below) — fixed.

## Decisions
- `index.html` unchanged from shipped page (DOM/copy byte-identical); all art direction is in `style.css`, so the JS contract holds by construction.
- Chunky tactile keys (Boot/Compile copper-filled), meters in a dark LED-style well. Canvas scales (`width:100%`, pixelated kept); no page horizontal overflow at 390px (scrollWidth == innerWidth, verified live).

## Conflicts: skill vs hard rules — resolution
- Distinctive webfonts (skill) vs no external loads (BRIEF): closest local system stacks, differentiated by role (serif display / sans labels / mono data only).
- No tracked all-caps eyebrows / mono micro-labels / middot meta (skill) vs pinned masthead+copy (BRIEF): kept the words, changed treatment — kicker is a sentence-case sans chip; pane headings sans sentence case, not mono.

## Checks (staged beside real app.js + vshow.wasm, headless Chromium)
- All 22 ids, six `[data-run]` buttons, canvas attrs, 3 aria-live, group role, SVG stack titles present; preset textarea byte-identical; honesty copy present.
- No external refs. Computed contrast: silk/panel 9.8, dim/panel 6.9, copper-ink/copper 7.3 — ≥ AA. Focus-visible rings; reduced-motion respected.
- Live: Boot→plasma (state `running`), Compile & run → `fib(10)=55`, `halted (exit 0)`, zero page errors. Shots: /var/tmp/opencode/shots/fd-*.png.
- Defect found + fixed: flex-grown panes kept pushing Compile & run down while plasma printed; definite pane heights (terminal 20rem, trace 13rem) → stable.

## Known defects
- At 390px the SVG diagram scrolls horizontally inside its figure (min-width 540px) to stay legible; the page itself never overflows sideways.
- Platform serif fallback (Times-like on some systems) is less characterful than a real display webfont. Pre-boot the tall terminal well is mostly empty placeholder; it fills on Boot.
