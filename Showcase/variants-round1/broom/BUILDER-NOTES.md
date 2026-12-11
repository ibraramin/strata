# broom rendition — builder notes

## Skill steps followed
- Read studio-hand (§6a) first, then principles, bans, design-tables, components,
  product-types, spacing, interaction, finishing, checklist; followed
  `commands/redesign.md`: keep content/structure, change the system, restyle in
  type → spacing → colour → motion order, then run `detect.mjs`.
- §2.0: one separation technique — fill. Ivory page, white surfaces, ink-dark
  wells only for machine output. Dropped the shipped fill+border+shadow
  stacking, gradients, glow and pill radii (999px).
- Semantic tokens only, one warm grey ramp, one accent: iOS orange `#ff8d28`
  with ink text on it (§6a.7); darkened `#9a3d00` where orange is text.
- Type: one system sans voice; mono only for code/logs. No uppercase labels,
  no mono headings, no left accent bar on the blockquote.
- 4px-based spacing scale; containers set padding+gap. All buttons in a row
  share one height (40px desktop, 44px ≤760px). Soft radii: 12/16/8/4.
- Motion: 150ms colour/press-scale only, inside `prefers-reduced-motion:
  no-preference`; reduced motion drops durations to .01ms. Hover gated by
  `(hover: hover)`; focus is a 2px outline, never a glow; disabled is its own
  fill+text step, not opacity. Added skip link and theme-color (§6e.4/.128).
- Checklist walk done; DOM/copy/ids left as shipped per redesign §5 — type,
  spacing, colour and motion carry the look; SVG diagram moved to the neutral
  ramp with one accent-tinted box, text/titles untouched.

## Conflicts with site hard rules (site wins)
- Skill prefers webfonts; brief forbids external requests → system stacks.
- Skill bans em dashes: 13 detector taste findings remain, all in copy the
  brief locks verbatim. Named here, deliberately unfixed.
- Shipped page separated by stroke; broom prefers fill. Variant brief permits
  art-direction, so the whole system moved to fill, uniformly (§2.0).

## Checks run
- `detect.mjs Showcase/variants/broom`: 0 must, 0 drift after fixes; only the
  13 verbatim-copy em-dash taste findings above.
- Contract script: every shipped id present (only addition: `main`), six
  `[data-run]` buttons, compile preset byte-identical, honesty copy and H1
  unchanged, zero external URLs in HTML/CSS.
- Contrast computed for ink/secondary/accent/status/well pairs: all ≥5.2:1.

## Known defects
- Not screenshotted: app.js/wasm are staged by the harness, not present here;
  verified by reading + detector instead (per SKILL.md limits).
- Terminal/trace wells scroll internally — necessary for machine logs, kept.
