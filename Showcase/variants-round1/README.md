# Frontend bake-off variants

Nine renditions of the VL Stack showcase page (`BRIEF.md` has the shared facts,
verbatim-copy rules, and the JS id contract), built 2026-12-11 by following each
vendored design skill in `~/Opencode/Designing/skill-bakeoff/vendor/`:

| Folder | Direction |
|---|---|
| `default/` | No skill — de-slopped clean redesign (paper sheet, machine surfaces dark) |
| `anti-slop/` | Printed-datasheet treatment, vermilion accent |
| `avoid-ai/` | Printed spec sheet, rust/blue by role |
| `broom/` | Instrument plate, tone-separated white plates, one orange accent |
| `design-studio/` | Studio manual: oklch palette, app-window exhibit, hairline bento |
| `frontend-design/` | Silkscreened circuit board / test rig, copper on solder-mask green |
| `hallmark/` | Hallmark Console/Workbench draw, graphite + amber/blue |
| `impeccable/` | "Paper and Instruments", chroma-0 paper/ink, gold jewellery |
| `taste/` | Taste skill §4 run, flat near-black bench, cornflower accent |

Each folder: `index.html` + `style.css` + `BUILDER-NOTES.md` (skill steps,
conflicts with the brief's hard rules, known defects). All preserve the shipped
page's ids/hooks and honesty copy; all reference sibling `style.css`/`app.js`.

**No winner is adopted yet** — the shipped page remains `Showcase/web/`.
Variants are not copied into `Showcase/dist/` by `Showcase/build.sh`.

## Viewing / evaluating

Stage one variant beside the real `app.js` + `vshow.wasm`:

```sh
bash Showcase/build.sh                      # ensure dist is current
mkdir -p /tmp/site && cp Showcase/dist/* /tmp/site/
cp Showcase/variants/<name>/index.html Showcase/variants/<name>/style.css /tmp/site/
python3 -m http.server -d /tmp/site 8000    # then open http://127.0.0.1:8000/
```

Automated live check (id contract + boot + plasma + desktop/390px screenshots,
overflow check) for all variants:

```sh
python3 Showcase/test/variants-shots.py     # shots -> /var/tmp/opencode/shots/variants/
```

When the founder picks a winner, that folder's files replace `Showcase/web/`
and the shipped-page gate (`Showcase/test/screenshot.py`) becomes its regression.
