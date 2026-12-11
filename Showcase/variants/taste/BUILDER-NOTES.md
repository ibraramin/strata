# taste — round-2 builder notes
## Skill manual + dealers run (tasteskill 2.5.1, read SKILL.md + layout-v4.md first)
- Kind: software (page-type/site-kind metas on every page); main action "Boot the machine".
- Gate armed: `gate.mjs --start index.html --kind software --category ... --primary "Boot the machine"`.
- Hero deal (`deal.mjs --type software --has ui,photo`): **product** — adapted: live canvas is the stage.
- Page deal (`start.mjs deal --page software --trade "developer tool computer"`): palette **white-link-blue** (first; sheet+biro blue fits a dev tool), type **geist**.
- `start.mjs css --radius sharp` (dev tools): kept its :root values (bg #fff, ink #111, accent #1a4be0).
- Lists deal: nav-cards, footer-statement, close-type, rhythm space, solid buttons, initial mark ("V" tile).
- Moments deal: liquid-type + counter-rolls — see conflicts; replaced by type-led moments only.
- `copy-lint.mjs index.html --kind software`: **0 FAIL, 1 WARN** kept (below).
## IA / design decisions
- 5 pages, shared nav+footer on all: index (hero, machine, compile, dark stack/claim), architecture
  (redrawn SVG stack + vCPU/vGPU/V-OS/toolchain cards with every packet fact), language (rules,
  real fib excerpt, honesty card, link to index.html#compile), programs (shell+6 cards, each
  `index.html?app=<name>`, shell plain index; poster capture, no captions), proof (extra page:
  determinism, locked figures 41,159,421 / 400,000,000 / 270·8 / 573·0·2, build commands).
- One stylesheet: equal-edge .wrap (1280, 24px gutters), sharp 2px radius, solid buttons,
  hover lift 2px/press, focus-visible rings, definite pane heights (terminal/trace 248px,
  compile outputs 212px, textarea 320px), canvas pixelated 4:3 scaling, reduced-motion block kills all motion.
## Conflicts (packet wins) + resolutions
- Geist/Google Fonts = external request → local system-ui/mono stacks, dealt palette/weights/tracking kept.
- Dealt JS/WebGL moments + skill kit JS → packet static-only (+app.js on index only): moments become
  static big-type statements and a static stat row; hero entrance is one CSS rise.
- Skill's exact 1-screen sections/100svh heroes vs live exhibit (canvas+controls+panes+compile) →
  hero is product-style head row + fact strip; machine is the next section. Skill gate not run to PASS.
- copy-lint WARN kept: "No X, no Y" runs are packet-locked, buyer-checkable refusals.
## Verification (staged beside Showcase/dist: copied app.js + vshow.wasm, http.server, Playwright)
- All 17 ids present once; 6 data-run (paint..edit); canvas 640×480 tabindex0 aria; 1 role=group; 1 script tag.
- Preset extracted from source file: byte-identical to shipped (511 chars; textarea value 510 by HTML rule).
- Boot click → shell transcript, state/instr meters live. Plasma click → hint "Q back".
- `?app=plasma` zero-click autostart (desktop+390): running, 249 sampled colours. Programs→plasma click-through OK.
- Compile&run click → status "halted (exit 0)", transcript `fib(10)=55`, diag+asm populated. 0 page errors.
- Overflow: scrollWidth==innerWidth on all 5 pages at 1440 and 390. External requests: none.
  Link crawl: all internal href/src targets exist; app.js only on index. Screenshots in /var/tmp/opencode/shots/taste-*.
## Known defects
- Canvas is black before Boot (same as shipped; Boot is one scroll/click away, hero button anchors to it).
- Taste `gate.mjs` full PASS not claimed: section-height/hero rules conflict with the live exhibit (above).
- SVG diagram text is small at 390px; the same facts are repeated as HTML text on architecture.html.

Orchestrator reconciliation (2026-12-12): variant-local app.js/vshow.wasm copies removed — they were byte-identical to Showcase/dist (sha verified); the evaluation harness stages the dist copies beside this folder.
