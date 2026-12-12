# Strata

I built a small computer from scratch and made it boot in your browser. Processor,
graphics chip, compiler, operating system, apps: all of it is in this repo.

![The V-OS shell lists its apps; paint draws GPU scenes; a compiled shader fills the screen.](docs/assets/hero.gif)

Frames from the emulated machine's own framebuffer. Those are the same bytes the browser canvas shows, driven by real keystrokes to the emulated keyboard. Boot/wait time was trimmed by holding stills (no speed-up). Nothing in the footage is pre-rendered. The tour's chapter title cards are labelled titles, not machine output.

▶ 75-second chaptered tour: [docs/assets/tour.mp4](docs/assets/tour.mp4)

## Try it

Build it for the browser (WebAssembly, abbreviated `wasm32` below):

```bash
rustup target add wasm32-unknown-unknown   # once; no toolchain version change
bash OS/build.sh                           # kernel + disk image
bash Showcase/build.sh                     # vshow.wasm + Showcase/dist/ + Node smoke gate
python3 -m http.server -d Showcase/dist 8000
# open http://127.0.0.1:8000/
```

One wasm module, six static HTML pages (the live exhibit plus Architecture, Language, Programs,
Proof and Learn pages), one CSS file, one JS file. No wasm-bindgen, no bundler, no CDN, and no
network requests after load. Boot, then type `help`, `ls`, `cat /README`, `run plasma`, `exit` on
the emulated keyboard; the framebuffer, terminal and trace panes are the machine's own screen
memory, terminal bytes and step log. The Programs page cards deep-link into the exhibit
(`index.html?app=plasma` boots and launches that app with no further clicks).

## The layer cake

```
V-lang programs + V-OS kernel
        │  compiled by vlang
        ▼
    vasm assembler
        │  .vbin images
        ▼
┌───────────────────────────────┐
│ vCPU  (custom 32-bit RISC)    │
│ ├─ RAM / bus                  │
│ ├─ timer · UART · keyboard    │
│ ├─ disk (PIO)                 │
│ └─ vGPU (MMIO framebuffer +   │
│      command ring + spark VM) │
└───────────────────────────────┘
        │  wasm32 build
        ▼
Browser exhibit: screen + terminal + trace inspector
```

V-lang programs and the V-OS kernel are compiled by `vlang`, assembled by `vasm` into
`.vbin` images, and run on the `vCPU` (RAM, bus, timer, UART, keyboard, disk) with the
`vGPU` framebuffer, command ring and `spark` shader VM. Built as `wasm32`, the same machine
drives the browser exhibit: screen, terminal and trace inspector. The browser compile panel
is a host-side exception (see Honest limits), and the exact definitions live in
[`docs/specs/`](docs/specs/).

Nothing is borrowed from an existing ISA, assembler, compiler, GPU model, or OS. The host toolchain is Rust; everything that runs *inside* the machine is
built in this repo.

## Demos

| App | What it shows |
|---|---|
| `paint` | GPU gallery: fills, a line fan, a four-way triangle sunburst, a procedural 64×64 sprite; keys `1`–`4`, `q` quits |
| `snake` | timer-and-keyboard game on a 20×15 grid, deterministic apple, wall/self → exit = score |
| `plasma` | a spark fragment shader compiled at build time, uploaded through `gpu_upload_shader`, 640×480 `SHADE` with `u0 = tick << 8` |
| `vtext` | the in-machine `/README`, paginated on the framebuffer console |
| `gputest` | the S7a driver proof: ring submit + hand-encoded spark upload |
| `edit` | RAM-only modeless editor: loads a copy of `/README`, insert/move/delete in RAM, `F4` dumps to the terminal (never to disk), `F2` new scratch, Esc quits |

All six run from the shell (`run paint`, or the `paint` alias). Headless capture without a
browser (release build; plasma's full-screen SHADE is host-heavy in a debug build) is
documented in [`docs/DEMO.md`](docs/DEMO.md).

## What I built

Here's the repo, layer by layer.

| Path | Contents |
|---|---|
| `Cpu/` | `vcpu` — CPU core, bus, trap engine, MMIO dispatch |
| `Drivers/` | `vdev` — UART, timer, keyboard, disk host models |
| `Gpu/` | `vgpu` — framebuffer device, command ring, spark shader VM |
| `Language/vasm/` | `vasm` — assembler, disassembler, image format |
| `Language/vlang/` | `vlang` — V-lang compiler (frontend, backend, spark target) |
| `OS/` | V-OS kernel, drivers, shell, apps — written in V-lang |
| `Vm/` | `vmachine` — shared image loader/validator, GPU-memory view, and single-step core used by both runners |
| `Tools/vrun/` | `vrun` — command-line tool (CLI): assemble, build, run, trace, pack disk |
| `Showcase/` | `vshow` wasm module (`Showcase/vshow/`) + static multi-page browser exhibit (`Showcase/web/`; bake-off variants in `Showcase/variants/` + archived round 1 in `Showcase/variants-round1/`) |
| `docs/` | north star, roadmap, frozen contracts, session briefs, ADRs, demo runbook (`docs/DEMO.md`) |
| `state/` | session state + handoff (file-based memory between sessions) |

## Verify

```bash
cargo test --workspace
bash OS/build.sh && bash Showcase/build.sh   # Showcase/build.sh also runs the Node smoke gate
node Showcase/test/capture.mjs               # regenerates the GIF/MP4 above (needs Showcase/dist/, ffmpeg and a DejaVu font)
```

The native command-line runner and the wasm module agree byte for byte on the canonical
script. See the [parity table in `Showcase/README.md`](Showcase/README.md#machine-parity-with-the-native-runner)
for the transcript/framebuffer hashes. That script fetches 41,159,421 instructions. The
`steps` counter reads higher because it also counts WFI wake retires; the parity table
explains the difference.

**Status:** v0.1.0 is tagged (`a648f81`, unmoved) and every never-cut metric is met.
Since then, post-release hardening, the Strata rename, and a frontend polish pass
(performance, architecture flows, copy) have landed on `main`. Details are in
[CHANGELOG.md](CHANGELOG.md).

## Honest limits

- **The browser compile panel is host-side, not in V-OS.** The Rust compiler is compiled
  into the same wasm module, compiles the snippet on the host side of the boundary, and
  runs a halt-mode image on the emulated processor — no kernel, shell, syscalls (the
  operating-system services apps request) or disk filesystem, and nothing is saved.
- **`edit` is RAM-only.** It edits a copy in memory and dumps it to the terminal with
  F4; it never writes to disk, so edits are lost when the app exits.
- **No memory protection.** There is no paging or hardware isolation between processes —
  one shared address space, machine-mode only, memory kept safe by convention.
- **No networking.** Nothing in the machine talks to a network; the page itself needs no
  network after it loads.
- **Not production software.** The aim is demonstrable, tested correctness, not hardening.

## Docs and contracts

The contracts in `docs/specs/` are frozen. Changing one takes an ADR. Scope cuts come
only from the ordered cut list in `docs/ROADMAP.md`.

- [Demo runbook](docs/DEMO.md): the presenter script and its fallbacks, including the headless capture command
- Frozen contracts: [ISA](docs/specs/ISA.md) · [MEMORY-MAP](docs/specs/MEMORY-MAP.md) · [ABI](docs/specs/ABI.md) · [LANGUAGE](docs/specs/LANGUAGE.md) · [OS](docs/specs/OS.md)
- [Showcase README](Showcase/README.md): the browser exhibit, its wasm exports, and the parity evidence
- [North star](docs/NORTH-STAR.md) · [Roadmap](docs/ROADMAP.md)

## License

Licensed under either of [MIT](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE),
at your option. Copyright 2026 Ibrar Amin.
