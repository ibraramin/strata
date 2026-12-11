# taste rendition — builder notes
Kind: software (developer tool), site-kind software; `data-type="software" data-radius="sharp"
data-buttons="solid"` + page-type/site-kind metas set per skill §1.
## Skill steps followed (§4, adapted to the brief's boundaries)
1. Read SKILL.md + layout-v4/system/motion/copy-voice, then BRIEF.md, then the shipped page.
2. Main action from the brief: a working exhibit — Boot / Run an app. All supplied copy kept
   verbatim; only nav words, a fact strip using brief-given numbers, and the footer brand added.
3. Screens planned: nav → masthead (h1 left, lede right) → exhibit → compile → docs → footer.
   Voice: technical-dry (the page's own register, per copy-voice).
4. Dealt, not chosen: ran `deal.mjs --type software --has ui`, `start.mjs deal --page software`,
   `moments.mjs pick --page software`. Dealt: hero collage; palette blue-black-cornflower
   (#0a0d14/#131824/#e9edf3/#5ab9fc — first palette; a near-black bench for a live framebuffer);
   type geist (first); moment marquee-row. Radius sharp (skill: developer tools).
5. Built to the deal where allowed: flat ground + dotted ruled masthead (dealt grounds), one
   accent, sharp radii, solid buttons, equal edges (1280 wrap), hover step/press (motion.md),
   one CSS hero entrance, skip link, hairlines only, no captions under visuals.
6. Checked and looked (below). Skill gate/checker scripts not run (conflicts).
## Decisions
- The live machine is the effect/moment: plasma at true size on the real canvas, first screen;
  no extra shader/scene/loop (brief: no JS libs or external requests; design for live exhibit).
- Diagram restyled into the same blue family; all SVG text + stack-title/stack-desc kept.
- Phones: controls above the screen (as shipped) so Boot is reachable first.
## Conflicts — resolution (brief wins over skill)
- Geist + system/motion JS vs no external requests / no JS libraries / app.js sibling only:
  local equivalents — system-ui (tight tracking) + ui-monospace; motion layer in plain CSS.
- Dealt collage cuts its window at the frame edge vs equal edges + brief anatomy: text-left /
  live-window-right, uncut.
- Dealt marquee moment needs invented words vs no fake logos/metrics: rejected; canvas carries it.
- One-section-per-screen vs brief anatomy (masthead + 640×480 exhibit + panes > 900px):
  masthead compressed; most of the canvas is on screen 1, controls just below the fold (defect).
- `.taste-skill/` gate/history vs write-only-this-folder/3 files: dealer history deleted after
  dealing; gate replaced by manual + browser checks. No photo stand-ins: subject is the UI itself.
## Verification (staged beside real app.js + vshow.wasm from Showcase/dist, served locally)
- Script: 18 ids once each, six [data-run] in order, canvas 640×480/tabindex/aria-label, 3
  aria-live regions, compile preset byte-identical, honesty/pacing/H1 verbatim (trace note:
  indentation only), no external src/href.
- Chromium 1440×900 + 390×844: Boot → plasma "running", instructions counting, 0 h-overflow,
  no page errors. Screenshots viewed: /var/tmp/opencode/shots/taste-{desktop,390,full}.png.
- Compile & run: transcript "fib(10)=55", status "halted (exit 0)". Reduced-motion honoured.
## Known defects
- Controls just below the 1440×900 fold (above); terminal's first visible line sits flush under
  its header when app.js auto-scrolls (as on the shipped page); Geist metrics approximated.
