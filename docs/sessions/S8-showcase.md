# S8 — Browser exhibit (`vshow` + `Showcase/`)

## Goal

Package the whole machine as a static browser exhibit: the same Rust machine compiled to
`wasm32-unknown-unknown`, loaded by a plain JS page (no framework, no bundler, no wasm-bindgen),
showing screen, terminal, trace panel, and architecture docs. End state: a served page boots V-OS
to `v-os>` in a real browser; screenshot evidence exists.

## Read first

1. `state/*`, `docs/activeContext.md`, the S7b handoff.
2. `docs/specs/ABI.md` §6 (determinism), `docs/specs/OS.md` §10 (test hooks).
3. This brief + `Showcase/README.md`.

## Inputs / contracts

No new machine contracts. The crate-boundary rule (project AGENTS.md) is the enabler: fix any host
I/O leak in a lib here (small refactor, no contract change).

## Tasks

1. Prerequisite check: `rustup target list --installed` includes `wasm32-unknown-unknown`;
   Node ≥20 available; `python3` available. Record versions in the handoff. (If the target is
   missing: `rustup target add wasm32-unknown-unknown`; do not change toolchain versions.)
2. `Showcase/vshow/` package (cdylib, `wasm32-unknown-unknown`): C-ABI exports
   `vshow_create(kernel_ptr, disk_ptr, len_kernel, len_disk)`, `vshow_step(budget) -> status`,
   `vshow_fb_ptr()`, `vshow_fb_len()`, `vshow_transcript_ptr/len()`, `vshow_key(byte)`,
   `vshow_instr_count()`, `vshow_trace_ptr/len()`, `vshow_reset()`, `vshow_free()`.
   Embed `build/kernel.vbin` + `build/disk.img` via `include_bytes!` (build after `OS/build.sh`).
3. Machine integration: same step loop as `vrun` (`vcpu`+`vdev`+`vgpu`, GPU `process_pending`,
   tick model). No host time, no threads, no randomness. Frame read from VRAM on demand.
4. Node smoke test `Showcase/test/smoke.mjs`: instantiate wasm, boot, feed `help\nls\ncat /README\nexit\n`,
   assert transcript contains `v-os>` and `README`, framebuffer has non-background pixels,
   instruction count > 0. Deterministic gate.
5. Static page `Showcase/web/`: canvas 640×480 (pixelated), terminal pane, trace pane, buttons
   (Boot, Reset, Run paint / plasma / snake), docs section (inline SVG architecture diagram + the
   north-star claim). No external requests, no CDN; works from `python3 -m http.server`.
6. `Showcase/build.sh`: require/perform `bash OS/build.sh`, cargo wasm build, copy `vshow.wasm` +
   assets to `Showcase/dist/`, run the node smoke test, print the serve command.
7. Browser screenshot: serve `dist/`, open with available automation (playwright if installed;
   otherwise document manual steps and still capture via a headless browser if available), save
   `/var/tmp/opencode/shots/s8-web.png`, inspect it.
8. README updates: root README quickstart, docs page copy, `Showcase/README.md` (raw wasm ABI table,
   why no bindgen).

## Out of scope

New apps/features, deployment, mobile polish beyond a responsive min-width.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s8 && mkdir -p /var/tmp/opencode/s8 /var/tmp/opencode/shots" \
  "rustup target list --installed | grep -q wasm32-unknown-unknown" \
  "node --version" \
  "bash OS/build.sh" \
  "bash Showcase/build.sh" \
  "node Showcase/test/smoke.mjs" \
  "cargo test --workspace" \
  "test -s Showcase/dist/vshow.wasm" \
  "test -s /var/tmp/opencode/shots/s8-web.png"
```

If browser automation is unavailable: the screenshot step is manual but mandatory; the node smoke
test stays as the automated gate and the handoff must state which path was used.

## Evidence / handoff

- Rows: prerequisites → versions; boot in browser → screenshot + vision verdict; smoke test →
  transcript/frame assertions; wasm ABI → export list in README; clean-clone build → documented
  commands.
- Commit `S8: wasm exhibit + static showcase`. EOL ritual + panel:
  R1 = wasm machine parity (same behavior as native runner); R2 = ABI/no-network/determinism;
  Q1 = scope vs north star; Q2 = DoD + screenshot actually inspected.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md and the S7b handoff, then execute
> docs/sessions/S8-showcase.md. Build `vshow` + static page with a raw C-ABI wasm module, pass the
> node smoke gate, capture and inspect the browser screenshot, then panel/state/handoff/commit.
