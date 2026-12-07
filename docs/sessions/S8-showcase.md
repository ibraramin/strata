# S8 — Browser exhibit (`vshow` + `Showcase/`)

## Goal

Package the whole machine as a static browser exhibit: the same Rust machine compiled to
`wasm32-unknown-unknown`, loaded by a plain JS page (no framework, no bundler, no wasm-bindgen),
showing screen, terminal, trace panel, and architecture docs. End state: a served page boots V-OS
to `v-os>` in a real browser; screenshot evidence exists.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/ABI.md` §6 (determinism), `docs/specs/OS.md` §10 (test hooks)
3. This brief + `Showcase/README.md`.

## Inputs / contracts

No new machine contracts. The crate-boundary rule (project AGENTS.md) is the enabler: if any lib
pulls in host I/O, fix it here (small refactor, no contract change).

## Tasks

1. `Showcase/vshow/` package (cdylib, `wasm32-unknown-unknown`): C-ABI exports for
   `vshow_create(kernel_ptr, disk_ptr)`, `vshow_step(budget) -> status`, `vshow_fb_ptr()`,
   `vshow_fb_len()`, `vshow_transcript_ptr/len()`, `vshow_key(byte)`, `vshow_instr_count()`,
   `vshow_mtrace_ptr/len()` (last-N disassembled trace), `vshow_reset()`, `vshow_free()`.
   Embed `build/kernel.vbin` + `build/disk.img` via `include_bytes!` at compile time (build order:
   `OS/build.sh` first).
2. Machine integration: drive `vcpu`+`vdev`+`vgpu` exactly like `vrun` (same step loop, GPU
   `process_pending`, timer tick model). No host time, no threads, no randomness. Frame produced
   on demand from VRAM.
3. Node smoke test `Showcase/test/smoke.mjs` (Node ≥ 20): instantiate the wasm, boot, feed keys
   `help\nls\nexit\n`, assert transcript contains `v-os>` and `README`; assert framebuffer has
   non-background pixels; assert instruction count > 0. This is the deterministic gate.
4. Static page `Showcase/web/`: canvas 640×480 (pixelated scaling, focus for keys), terminal pane,
   trace pane (updating last ~16 instructions), buttons (Boot, Reset, Run paint / plasma / snake),
   docs section with architecture diagram (inline SVG) + north-star claim, credits. No external
   network requests, no CDN; works from `python3 -m http.server` over the `dist/` directory.
5. `Showcase/build.sh`: `bash OS/build.sh` (or require prebuilt), cargo wasm build, copy
   `vshow.wasm` + web assets to `Showcase/dist/`, run the node smoke test, print the serve command.
6. Optional live window check in S5's `--window` is not part of this gate. Browser screenshot:
   serve `dist/`, open with the available browser automation (playwright tool if present; fallback:
   document manual steps + use the Node smoke test as the automated proof), capture
   `/var/tmp/opencode/shots/s8-web.png`, inspect it.
7. README updates: root README quickstart (`bash OS/build.sh && bash Showcase/build.sh`), docs page
   copy, `Showcase/README.md` (arch: raw wasm ABI table, why no bindgen).

## Out of scope

New apps, machine features, mobile layout polish beyond a reasonable responsive min-width, deploy.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "bash OS/build.sh" \
  "bash Showcase/build.sh" \
  "node Showcase/test/smoke.mjs" \
  "cargo test --workspace" \
  "test -s Showcase/dist/vshow.wasm" \
  "test -s /var/tmp/opencode/shots/s8-web.png"
```

(If browser automation is unavailable, the screenshot step is manual but mandatory; the node smoke
test stays as the automated gate and the handoff must say which path was used.)

## Evidence / handoff

- Rows: boot in browser → screenshot + observation; smoke test → transcript/frame assertions;
  clean-clone → clone to `/var/tmp`, run documented commands; wasm ABI → export list in README.
- Commit `S8: wasm exhibit + static showcase`. EOL ritual + panel:
  R1 = wasm machine parity (same behavior as native runner); R2 = ABI/no-network/determinism;
  Q1 = scope vs north star; Q2 = DoD + screenshot actually inspected.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S8-showcase.md.
> Build `vshow` + static page with a raw C-ABI wasm module, pass the node smoke gate, capture and
> inspect the browser screenshot, then panel/state/handoff/commit.
