# Hallmark rendition, builder notes

## Skill steps followed (SKILL.md flow, abridged to this bake-off)
- Pre-flight: read shipped `Showcase/web/` and both manuals; no locked `design.md`. Ask-once skipped (headless batch): material = the live product itself (framebuffer, UART, trace, compiler); use = "boot and try"; stated here.
- Deal: `theme.mjs deal --genre modern-minimal` gave Furrow/Console/Vantage; picked Console (2/3, seed in CSS stamp). Draw e9f34e (Workbench/Settled) kept for shape; its download/before-after sections refused by BRIEF anatomy.
- Build: hero judged first on harness screenshot, then rest; CSS opens with stamp, pre-emit critique, one waiver, one answer. Sweep: sloplint + harness.

## Decisions
- Console graphite: flat ground, three lightness steps, hairline panels cut from one surface (1px rule gaps); no gradients, glow or shadows.
- Amber = a person (Boot, Compile & run, focus, quoted claim); cool = an instrument (trace, hint, code, vCPU/vGPU). Mono only for machine output; labels/heads sentence-case sans, untracked (gates 64/67).
- Signature: controls hard under the live screen, first desktop screen. Diagram in same tokens (marker is now a CSS class, no colour outside `:root`); `--space-*` tokens, `overflow-x: clip`, instant focus-visible, reduced-motion respected.

## Conflicts (BRIEF wins over skill defaults)
- Host Grotesk/Atkinson webfonts would be external requests: names kept first in the stacks, system faces render locally. No CDN or framework.
- Scaffold's split `tokens.css`/`base.css` not staged by the harness, so tokens are inlined at `:root` in the single `style.css`.
- Gates 54/63 FAIL on two verbatim lines (kicker, trace note): kept as-is. Gates 19/58 are NOTE via `copy: verbatim` (791 words, 8-word H1, long lede).
- 38iii waived on record (pane-head channel names); F1 answered (verbatim apostrophes); F3 fixed with `text-wrap: balance`.

## Checks
- sloplint static: 0 REFLEX, 1 WAIVED, 1 ANSWERED, 4 NOTE, 3 FAIL (above). `--render` not run: no puppeteer-core on this machine.
- Harness `variants-shots.py --variant hallmark`: PASS, booted, plasma frame, no page errors, overflow 0 at desktop and 390px. Shots viewed.
- Script-verified: fib preset byte-identical, all ids/`data-run` present, honesty copy verbatim, no external URLs. Shots in `/var/tmp/opencode/shots/variants/hallmark-{desktop,mobile}.png`.

## Known defects
- 54/63 FAILs are intentional verbatim conflicts. Contrast/fold judged from harness screenshots, not sloplint-render. At 390px trace rows wrap in the fixed-height hidden-overflow pane; a row may sit half out between frames.
