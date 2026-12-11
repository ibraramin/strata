# Impeccable round-2 builder notes

## Manual steps followed
- Read vendor CLAUDE.md + DESIGN.md, SKILL router, new-work.md, craft-floor.md before building.
- Mode per surface: index = Experience/Operate (run the machine); architecture/language/programs = Read. One pinned world for all: DESIGN.md "Paper and Instruments".
- Direction: chroma-0 paper/ink, gold as jewelry only (mark, tags, lit dot, primary fill), patina-deep/ink for coloured text, vermilion only for error states. Mono means machine data (meters, labels, code). Flat except instrument caps/wells (cap-lift/track-recess tokens); dark wells only for operated surfaces (canvas, UART, trace, code).
- Craft-floor refusals honored: no eyebrows/kickers, no side stripes, no gradient text, no glow halos, no identical card-grid page structure (programs is a ruled ledger), no fake metrics beyond packet-locked numbers.
- Verified by looking: staged screenshots at 1280 + 390 of every page, plus live shots (below). Fixed from the look: compile panes lost definite heights under flex (now flex:none + height/max-height), diagram illegible at 390 (now scrolls inside its figure).

## IA / design decisions
- Shared paper nav (wordmark + Exhibit/Architecture/Language/Programs, gold lit dot on current page) and footer on all four pages.
- Index: headline+lede, then the live exhibit as first-viewport thesis (screen, controls, meters, UART, trace), compile panel, founder-claim + proof list. All shipped ids/hooks preserved; preset byte-identical (script-checked); app.js copied verbatim, loaded only here.
- Architecture: redrawn stack SVG in paper/patina tokens, four spec sheets (vCPU/vGPU/V-OS/toolchain+wasm ABI 13+9), proof/determinism section with locked numbers.
- Language: four sheets (types/no implicit conversions, pointers/structs/arrays, extern MMIO/syscalls, spark straight-line), verbatim fib preset in a code well, link to index.html#compile, compile honesty restated.
- Programs: ruled ledger, one block per program (shell + six), keys as kbd caps, live links index.html?app=<name> (shell: plain index.html), plasma featured with copied hero-poster.png captioned as a captured frame.
- Honesty invariants kept verbatim in meaning: compile panel is host-side Rust→wasm halt session (not in V-OS, nothing saved); exhibit pacing page-side only; edit RAM-only; founder headline claim quoted.

## Conflicts + resolutions
- DESIGN.md faces (Alumni Sans/Avenir) vs packet "no external requests": used the system stacks DESIGN.md itself prescribes for font-less surfaces; no webfonts fetched.
- DESIGN.md text-muted (46%) vs packet AA at small sizes: muted darkened to 40% lightness; gold never used as text.
- DESIGN.md "one light theme" replaces the shipped dark page: intentional, per manual world; canvas/terminal/code remain dark instrument wells.
- Packet asks for program cards; craft floor refuses identical card grids: resolved as an asymmetric ruled ledger with a featured plasma row.

## Verification (staged beside Showcase/dist: copied folder + dist vshow.wasm, python http.server, Playwright)
- Contract: all 18 ids present; canvas 640x480 tabindex/aria-label; six data-run in order; one role=group; aria-live on app-hint/terminal/compile-status; app.js only on index. PASS.
- Boot click → terminal shows v-os boot text + prompt, state "running". PASS.
- Compile click → "halted (exit 0) · 1192 instructions", transcript "fib(10)=55", asm populated. PASS.
- index?app=plasma zero-click → canvas samples change between checks, state running, hint "Q back", 52,998,594 fetched. Programs→plasma click-through likewise (39,449,644 fetched). PASS.
- No horizontal overflow at 390 or 1280 on any page (scrollWidth==clientWidth); zero external requests captured; internal-link crawl: no missing targets. PASS.
- Reduced-motion emulation loads and focus works; definite pane heights confirmed in computed style at both widths. PASS.
- Screenshots: /var/tmp/opencode/shots/impeccable-{desktop,mobile}-*.png + impeccable-live-{booted,plasma,compile2}.png — each opened and inspected.

## Known defects
- Architecture SVG at 390px scrolls horizontally inside its figure (page itself does not overflow); all diagram facts are repeated in the spec sheets.
- Index meters wrap FRAMEBUFFER to a second row at desktop width; cosmetic only.
- Compile transcript/diag wells are tall when near-empty (definite heights are intentional per packet).

Orchestrator reconciliation (2026-12-12): variant-local app.js/vshow.wasm copies removed — they were byte-identical to Showcase/dist (sha verified); the evaluation harness stages the dist copies beside this folder.
