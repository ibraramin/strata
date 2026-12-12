# Frontend bake-off — round 2 (multi-page)

Ground-up multi-page renditions of the VL Stack showcase, built 2026-12-12 from the
shared starting packet in `PACKET.md` (locked facts + honesty invariants + minimum
pages; design/IA/copy free per variant). Round 1 (single-page reskins) is archived
in `../variants-round1/`.

Every variant has `index.html` (live exhibit + compile panel, full JS id contract),
`architecture.html`, `language.html`, `programs.html` (live-launch cards via
`index.html?app=<name>` autostart), shared CSS, assets it uses, and
`BUILDER-NOTES.md`. Most add an invented `proof.html`. **Winner adopted 2026-12-12:**
`default/` now ships as `../web/` (cmp-identical pages/CSS, incl. its width fix);
the other eight remain bake-off artifacts. `Showcase/build.sh` copies only `../web/`.

## Viewing / evaluating

Stage a variant beside the real `app.js` + `vshow.wasm`:

```sh
bash Showcase/build.sh
mkdir -p /tmp/site && cp -r Showcase/variants/<name>/. /tmp/site/
cp Showcase/dist/app.js Showcase/dist/vshow.wasm /tmp/site/
python3 -m http.server -d /tmp/site 8000
```

Automated live check for all variants (contract, boot/plasma/compile, Programs
autostart click-through, link crawl, per-page desktop+390px shots, overflow):

```sh
python3 Showcase/test/variants2-shots.py   # shots -> /var/tmp/opencode/shots/variants2/
```

Contact sheet: `/var/tmp/opencode/shots/variants2-contact-all.png`.
Adoption (2026-12-12): founder picked `default/`; its width-gutter fix (`.wrap`
1180px cap → `min(2048px, 100% - 4rem)`, canvas fills frame) was applied in
`default/style.css` before copying to `../web/`; shipped screenshot regression
passed unchanged.
