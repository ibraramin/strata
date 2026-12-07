# Showcase/ — browser exhibit

- `vshow/` — `cdylib` crate compiled to `wasm32-unknown-unknown` with a **raw C ABI** (no
  wasm-bindgen, no bundler): create/step/frame/transcript/keys/trace/reset/free exports.
  Embeds `build/kernel.vbin` + `build/disk.img` at compile time.
- `web/` — plain HTML/CSS/JS: 640×480 canvas (pixelated), terminal pane, trace pane, demo buttons,
  architecture docs. Zero external requests.
- `test/smoke.mjs` — Node smoke gate: instantiate, boot, feed keys, assert `v-os>` transcript,
  README listing, non-blank framebuffer, non-zero instruction count.
- `build.sh` — wasm build + asset copy into `Showcase/dist/` + smoke test.
- Serve: `python3 -m http.server -d Showcase/dist 8000`.

Rules: the wasm machine must behave identically to the native runner (same step loop, same
determinism). No CDN, no network, no frameworks. Screenshot evidence is mandatory (project
AGENTS.md screenshot gate).
