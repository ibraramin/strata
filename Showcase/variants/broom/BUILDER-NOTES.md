# broom round-2 builder notes
## Skill steps followed (broom vendor copy)
1. SKILL.md + studio-hand.md first, then bans, principles, design-tables, product-types (website), copy, finishing, checklist.
2. Audit of shipped page: stock dark palette, violet gradients, 999px pills, fill+border+shadow cards: all broom bans. No declared token system exists to inherit, so style.css :root declares one: precise tone, website density (17px base, 44px controls).
3. Shape named before code (6a.34): index is the workbench; other pages are reading pages, each a different skeleton (diagram+layers, code-first, lead card+grid, number cards).
4. One separation technique (6a.1/2.0): fill only. Page #f4f5f2, white cards, sunken inner blocks, one dark plate for the machine. No resting shadow or border.
5. One accent (#136842, white text), one grey family, two type families (system sans + ui-monospace), radii 16/12/8. Copy: noun headings, buttons naming results, no exclamations or marketing adjectives, numbers only from PACKET locked facts.
6. detect.mjs run on the folder: zero `must` findings; the one fixable `taste` item fixed.
## IA decisions
Pages: index (Exhibit), architecture, language, programs, proof. Shared nav with aria-current everywhere.
Index puts the exhibit first (6b: most characteristic thing first), compile card below, keep-reading links last. Architecture redraws the shipped SVG stack diagram in new tokens, facts unchanged. Language leads with the real fib preset, then a rules table. Programs: shell as wide lead card plus six app cards, each with a screenshot captured from the running machine and a ?app= launch link. Proof: six locked counts, determinism, build commands.
## Conflicts and resolutions
- Broom wants a distinctive webfont; packet bans external requests. Local system stacks used; declared here.
- Broom bans em dashes; packet locks the founder quote verbatim and it contains one (architecture.html). Packet wins; detector `taste` finding left and named.
- Broom wants one primary action per screen; the locked contract ships Boot and Compile & run as primaries in separate sections. Both kept.
- Remaining detect `drift` is scale-inference: no prior system file exists to drift from; the scale is declared in style.css.
## Verification (folder served locally, Playwright Chromium)
- Boot reaches the shell prompt; all 18 contract ids and six data-run buttons present; app.js on index only, no script on other pages.
- ?app=plasma autostart: consecutive canvas samples differ with zero clicks.
- Compile preset value byte-identical to shipped (scripted compare); Compile & run yields transcript `fib(10)=55`, status halted (exit 0).
- All 5 pages at 390px and 1280px: no horizontal overflow (scrollWidth check). Internal-link crawl clean; external-request sweep: none.
## Known defects
- Vision inspection was impossible: the observer subagent hit the session depth limit. Screenshots are at /var/tmp/opencode/shots/broom/ for the orchestrator; layout was verified by reading plus DOM measurement, not by eye.
- Screenshot alt texts claim only running state, not scene detail, because the builder cannot view its own captures.

Orchestrator reconciliation (2026-12-12): variant-local app.js/vshow.wasm copies removed — they were byte-identical to Showcase/dist (sha verified); the evaluation harness stages the dist copies beside this folder.
