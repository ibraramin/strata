# Builder notes — default rendition

Skill/manual: none (disciplined defaults, per assignment). Direction: a flat
paper sheet the machine sits on — all dark surfaces belong to the machine
(canvas bezel, UART, trace, compile output), so the live framebuffer is
the only hero visual.

Decisions
- Palette drawn from the machine, restated on paper: `--paper #f6f4ee`,
  ink `#17191d`, one terminal green `#0e6b4a`. No gradients, glows,
  shadows, or secondary hues.
- Type: system serif (Iowan/Palatino/Georgia) for H1, section titles and
  the claim quote; system sans for body; mono for kickers, pane heads,
  meters and machine output. Hierarchy by size/weight, not boxes.
- Hairlines replace boxes-within-boxes: sections open with a 2px ink rule;
  panes are ruled sections, not cards; compile outputs separated by
  whitespace + one rule under each head. Square corners throughout.
- Diagram restyled monochrome (white boxes, ink labels, green only on the
  vshow row/arrows); geometry, text and titles/desc untouched.
- Buttons de-pilled: rectangle, 1px ink border, invert on hover;
  Boot/Compile solid machine green. Motion = hover/press only, killed
  under `prefers-reduced-motion`.

Removed vs current page: background radial gradients, screen-frame
gradient + drop shadow, pill buttons, rounded cards, rainbow diagram
fills, boxed inline code, `body { min-width: 360px }`, kicker nowrap hack.

Contract (script-checked): every id/hook incl. canvas 640x480
tabindex/aria-label, six `[data-run]` in order, three `aria-live`
regions, controls `role="group"`, SVG text + stack titles, and the
`compile-source` preset byte-identical to `Showcase/web/`. Only sibling
`style.css`/`app.js` references; no external requests. No conflicts with
the hard rules were hit — no webfonts/frameworks were wanted.

Known defects / unverified
- Not screenshotted by the builder (no browser tool here); harness
  screenshots at desktop + 390px are the visual gate. Reasoned for both:
  controls above canvas at <=760px, meters stack, grids go one column.
- At ~761-1080px UART/trace sit side by side with unequal heights
  (trace carries the extra note); reads as ruled columns, accepted.
