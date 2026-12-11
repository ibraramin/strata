# avoid-ai rendition — builder notes

Skill: avoid-ai-design v0.6.0, rewrite mode, profile `artifact`. Steps: 1 scoped shipped
index/style + catalog + directions; 2 scanner on shipped page (11 findings: SD2 near-black
+emerald, SD9 slate, SD4/SD4m all-caps mono, SD5, SD8, K4 stripe, SD4d); 3 rendered this
rendition live; 4 audited all catalog categories; 5 grounded plan in subject; 6 checked
plan vs SD1–SD9/C10 before coding; 7 rebuild depth; 8 CSS-only rewrite (HTML verbatim
except SVG arrow fill #6ee7b7→ink); 9 re-scan: style.css clean, index.html 4 findings,
all brief-mandated/false positives (below).

Direction: the printed spec sheet around the machine — light neutral paper, dark wells
only where the machine outputs (bezel, UART, trace, compile outputs), so the live
framebuffer is the one saturated object. Rejected in step 6: dark instrument panel (SD2,
the shipped look) and cream editorial manual (SD1).

Tokens, one job each: paper #f3f4f1 (not cream/sand/slate), ink #181b1d, muted #47525e,
well #171a1c, action #b7410e (Boot/Compile only), info #205a7a (code, hint), ok/warn/error
for the data-tone meters. Type by role from platform faces: serif display for H1/docs H2/
quote, sans sentence-case headings (no all-caps anywhere), mono only for machine data.
Removed: pill buttons, uniform rounded cards + shadows, gradient glows, blockquote stripe,
floated mono labels. Radius by role (6px bezel, 4px wells, 3px buttons); diagram layers
get individual muted tints.

Conflicts resolved for the brief: (a) T1 "ship a webfont" vs no-external-requests — platform
stacks by role, nothing loaded; (b) multi-page DESIGN.md vs three-file boundary — plan here;
(c) SD4d/SD5/A2 scanner hits are verbatim brief copy (`·` strings, heading spans, "(no steps
yet)" placeholders) — kept identical, reported rather than suppressed.

Checks (staged beside real app.js + vshow.wasm over http, Chromium): Boot → "running";
plasma live; Compile & run → "halted (exit 0) · 1192 instructions", `fib(10)=55`; no console
errors; scrollWidth == innerWidth at 1440 and 390. Contract: all ids/hooks once, six
[data-run], aria-live ×3, canvas 640×480/tabindex/aria-label, stack titles kept, preset
byte-identical (511 chars), diff vs shipped = arrow-fill line only. All text pairs ≥5.3:1
computed. No external refs. Reduced-motion + :focus-visible present.
Screenshots: /var/tmp/opencode/shots/avoid-ai-{desktop-plasma,desktop-preboot,
desktop-compile,desktop-docs,mobile390-plasma}.png — plasma fills bezel both widths,
controls above screen at 390px, wells/diagram legible, pre-boot placeholders read well.

Known defects: meters wrap framebuffer to a second row at desktop width; pre-boot canvas
plain black (as shipped); serif is Liberation Serif on Linux vs Georgia elsewhere (no-
webfont rule); K7 hit is per-file (focus lives in style.css) and programmatic-focus shots
don't exercise :focus-visible — keyboard Tab uses that rule.
