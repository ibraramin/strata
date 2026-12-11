# Builder notes — frontend-design, round 2

## Skill followed (both passes)
Read `frontend-design/SKILL.md` first, then `variants/PACKET.md`, then shipped `web/index.html`.
Pass 1 plan: "schematic sheet" — graph-paper blueprint `#E6EDF3`, ink `#14212E`,
signal wire `#9A3412`, trace blue `#0E5A6E`, dark machine chassis `#121B24` (only the
machine is dark); Georgia serif display, system sans body, ui-monospace for registers.
Pass 2 review vs the skill's five default tells: rejected cream/terracotta serif,
near-black+acid page, broadsheet columns, identical SaaS cards, caps eyebrows /
arrow-suffixed links. Revised further: programs became a punch-card catalogue,
architecture a bus spine, one reserved motion (machine power-on fade, off under
reduced-motion), and the unused `hero.gif` copy was cut.

## IA / design decisions
Five sheets, shared title-block nav on every page: index (live exhibit + compile),
architecture (redrawn SVG stack + vCPU/vGPU/V-OS/toolchain layers with pin lists),
language (preset fib specimen + marginal annotations, links `index.html#compile`),
programs (shell/paint/snake/plasma/vtext/gputest/edit rows, each
`index.html?app=<name>`, shell plain `index.html`), proof (extra: locked numbers,
build commands, determinism scope). Founder claim verbatim on index hero.
Honesty invariants kept word-for-word in meaning: halt-mode compile outside V-OS
nothing saved; exhibit pacing page-side only; edit RAM-only, VBFS read-only.

## Conflicts + resolutions
- Skill wants distinctive webfonts; packet forbids external requests → local system
  stacks only (Georgia/`Iowan` serif, ui-sans, ui-monospace), noted here.
- Skill warns against near-black pages; the exhibit canvas needs its dark chassis →
  dark is confined to the machine/compile boxes, the sheet itself stays light.
- Packet allows brag captures; live canvas stays the hero, `hero-poster.png` is
  captioned documentation only (copied into `assets/`, no hotlinks).

## Verification (staged beside dist `app.js`+`vshow.wasm`, Playwright)
- [x] Index contract: all ids/hooks present once; canvas 640x480 tabindex aria-label;
      six `data-run`; `role=group`; 3 aria-live; groups/compile ids as shipped.
- [x] Compile preset byte-identical to shipped (511 chars, script-checked).
- [x] Boot: terminal boot banner, instr meter advances; plasma run shades frames
      (`Q back`, plasma frames in terminal, coloured framebuffer in capture).
- [x] Compile click: status "halted (exit 0)", transcript `fib(10)=55`.
- [x] Autostart: fresh `index.html?app=plasma` reaches running plasma, zero clicks.
- [x] Link crawl + external sweep clean; `app.js` only on index; desktop+390 shots, no overflow
      (`scrollWidth-clientWidth=0`); panes fixed heights (terminal/trace/compile).
- [x] Focus-visible outlines, AA ink/wire contrast, reduced-motion block in CSS.

## Known defects
None known. Mobile nav wraps to two rows by design; poster shows current build, captioned as such.
