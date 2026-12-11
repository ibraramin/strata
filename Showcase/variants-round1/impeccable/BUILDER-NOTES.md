# Impeccable rendition — builder notes

Skill steps: read vendor `CLAUDE.md` + `DESIGN.md` first, then BRIEF.md, then shipped
`web/index.html`/`style.css` (+ `app.js` for tones/hooks). Read `SKILL.src.md` setup and
`reference/craft-floor.md` before editing. No engine run: bounded bake-off folder, manual
followed directly (deviation from SKILL setup step 1, noted here).

Direction: DESIGN.md "Paper and Instruments" committed fully — Experience surface (live
exhibit) with Operate instruments and a Read docs tail. Chroma-0 paper/ink everywhere;
the booted canvas is the single dark object on the sheet. Gold is jewellery only (top
hairline, kicker mark, primary caps, lit state LED; never text or panels); coloured text
is patina-deep/ink; vermilion only for error tones. Mono means machine: labels, counts,
code and streams only. Depth only on instruments: cap-lift/press buttons, recessed track
under controls, recessed paper-deep wells for screen/terminal/trace/source. Panels flat,
1px edge, no border+shadow stacking. One motion: a 0.6s exponential masthead settle,
off under reduced-motion. Masthead breaks the centred stack (H1 left, lede right).

Conflicts (site/BRIEF wins): (1) No external fonts vs DESIGN faces + craft-floor self-host
advice — DESIGN system stacks used locally (Avenir Next Condensed first). (2) Craft-floor
bans eyebrows/mono-costume — kicker is verbatim contract copy and mono is DESIGN's machine
rule, so both stay, scoped to machine labels/data. (3) DESIGN's dense 12px body suits
detector UI — adapted to 11–13px mono labels + 15–17px prose. (4) AA at 11–13px: small
coloured text uses ink-darkened same-hue steps (`--ks-patina-ink`, `--ks-text-small`,
`--ks-gold-ink`). (5) Blockquote side-stripe dropped per craft-floor: full border instead.

Checks: script vs shipped page — all 18 ids, six `[data-run]`, canvas 640×480/tabindex/
aria-label, 3 `aria-live`, group role, SVG text/titles identical, preset textarea
byte-identical, verbatim honesty/pacing/trace copy present, zero external refs (sibling
`style.css`/`app.js` only). Headless Chromium shots at 1440px and 390px viewed: no
horizontal overflow, controls/meters reflow, pre-boot placeholders read well. Patina
2px+2px focus-visible everywhere, reduced-motion respected, tabular numerals, gold selection.

Known defects: live-booted/plasma not verified by me — no `vshow.wasm` in this tree
(harness stages it); my shots are pre-boot (black canvas, placeholder wells). Diagram
sub-labels stay 11px in the 720 viewBox (~9px rendered, as shipped) to avoid overflow.
Display face falls back to system sans where Avenir Next Condensed is absent.
