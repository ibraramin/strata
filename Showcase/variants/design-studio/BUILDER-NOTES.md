# design-studio — builder notes

Skill steps followed (DESIGN.md brand contract, read in full; adopting.md skimmed — install/air-gap logistics, not applicable to a static rendition):
1. Bound `:root` palette verbatim (oklch bg/surface/surface-2/fg/muted/border/accent/accent-on); no raw hex outside `:root` (SVG marker fill moved to a CSS class).
2. Typography as specified: serif display (system serif stack, 600, clamp 44–72px, −0.028em, dual-tone H1), grotesk body 15.5px/1.55, mono labels at +0.07em uppercase, tabular-nums on meters/specs/trace.
3. Flat + specular depth only (`inset 0 1px` specular token on `.app-window`); hairline 1px grid carries layout; no gradients, no drop shadows, no radii on bento cells.
4. Anchored hero/exhibit in a multi-pane `.app-window`: window chrome with traffic dots (aria-hidden), active canvas tab, UART/trace as the inspection side; trace pane gets the manual's dot-matrix texture.
5. Buttons per manual (6px radius, 9×16 padding; primary = accent fill + accent-on ink). Accent rationed to ≤2 moments per viewport (Boot, plus its status/specular cues); compile/docs viewports get their own single accent (Compile & run / filled wasm box).
6. `data-design-id` on every section; containers 1180px/32px gutters; breakpoints 920px (single-column `minmax(0,1fr)`) and 640px per manual. Subtracted everywhere else: no new sections beyond a real-numbers spec strip (640×480, 400,000,000, 13 + 9 functions — all from BRIEF).

Conflicts with BRIEF hard rules + resolution (site wins):
- Manual font stacks name Inter/JetBrains Mono first-class, but BRIEF forbids external font loads → stacks kept as local fallbacks only, resolving to system fonts; nothing is fetched.
- Manual palette has no warn/error colours, but app.js toggles `data-tone` → ok = accent; warn/error stay `--fg` with dotted/solid underline + weight so state remains legible without inventing tokens.
- Manual bans gradients; dot-matrix texture uses a tiny radial-gradient dot pattern (not a colour wash) — this is the manual's own inspection-pane component.
- Manual says ≤920px single column, but the bento metres/spec strip keep 3/2 columns down to 640px where they still fit; below 640px they stack to 1fr.
- Diagram must keep text/titles: restyled square/flush inside a scroller (`min-width:560px` on the SVG) so 390px never overflows the page; all SVG copy + `stack-title`/`stack-desc` untouched.

Checks run: Python diff vs Showcase/web/index.html — every id/hook present (screen canvas 640×480 tabindex=0 + aria-label, app-hint, edit-new, edit-dump, boot, reset, six data-run, state, instr, fb, terminal, trace, all compile-*), `compile-source` preset byte-identical, aria-live ×3 and controls role=group preserved, honesty paragraphs verbatim (H1 split by a span for dual-tone; rendered textContent unchanged). No external URLs; no hex outside `:root`; CSS braces balanced.
Screenshot: skipped — no Chromium binary on this box (`which chromium/google-chrome` empty); harness screenshots live (booted/plasma) as planned. Layout designed for both pre-boot placeholders and the running framebuffer.

Defect found by harness + fix (2026-12-11):
- `variants-shots.py` failed at `page.click("#compile-run")`: "element is not stable" for 30s while plasma printed. Cause: `.panes` used a `1fr` row + stretched exhibit and `#terminal` was `flex:1`, so growing UART/trace text grew the panes and pushed everything below down continuously.
- Fix (style.css only, shipped-page sizing): exhibit `align-items:start`; panes auto rows; `#terminal` definite `height:15.5rem` + internal scroll, `#trace` `12.4rem` (overflow hidden, as shipped); compile outputs definite `14rem` / asm `20rem` with `flex:none`. Design look unchanged (palette, app-window, dot texture kept).
- Trace ink raised `--muted` → `color-mix(in oklch, var(--fg) 85%, var(--muted))` for AA legibility over the dotted surface; still quieter than UART.
- Verified locally: staged variant beside dist `app.js`+`vshow.wasm` on loopback, booted, ran plasma 5s — `#compile-run` bbox identical across reads 1s apart — then a real click fired compile → transcript `fib(10)=55`, status `halted (exit 0)`. No page errors.

Known defects / risks:
- Accent-on text inside the filled wasm diagram box relies on `--accent-on` contrast (≈AA at 14px bold mono); verify in the harness screenshot.
- Traffic-light dots are neutral (palette has no red/yellow/green) — intentional per palette, noted here in case it reads as unfinished.
