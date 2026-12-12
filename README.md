# VL Stack (working title)

A complete computer built from scratch — its own processor, graphics chip, compiler,
operating system and apps — that boots in your browser.

![The V-OS shell lists its apps; paint draws GPU scenes; a compiled shader fills the screen.](docs/assets/hero.gif)

Frames from the emulated machine's own framebuffer — the same bytes the browser canvas shows — driven by real keystrokes to the emulated keyboard. Boot/wait time trimmed by holding stills (no speed-up). Nothing in the footage is pre-rendered (the tour's chapter title cards are labelled titles, not machine output).

▶ 75-second chaptered tour: [docs/assets/tour.mp4](docs/assets/tour.mp4)

## Try it

Build it for the browser (WebAssembly — abbreviated `wasm32` below, the browser's
machine-code format):

```bash
rustup target add wasm32-unknown-unknown   # once; no toolchain version change
bash OS/build.sh                           # kernel + disk image
bash Showcase/build.sh                     # vshow.wasm + Showcase/dist/ + Node smoke gate
python3 -m http.server -d Showcase/dist 8000
# open http://127.0.0.1:8000/
```

One wasm module, five static HTML pages (the live exhibit plus Architecture, Language, Programs
and Proof pages), one CSS file, one JS file — no wasm-bindgen, no bundler, no CDN, no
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

In plain words, layer by layer:

- **V-lang programs + V-OS kernel** — the apps and the operating system kernel, written in
  V-lang, a language defined in this repo (the browser page's compile panel is a separate,
  host-side exception — see Honest limits).
- **compiled by vlang** — the compiler turns those programs into assembly text.
- **vasm assembler** — the assembler turns assembly text into `.vbin` images, the raw
  machine-code files the processor loads.
- **vCPU** — the custom 32-bit processor (CPU = central processing unit; RISC = a small,
  fixed set of basic instructions), with RAM and the bus (the shared wiring devices sit on),
  a timer, a UART (the serial link behind the terminal), a keyboard, and a disk device read
  by PIO (programmed input/output: the processor itself moves the bytes).
- **vGPU** — the graphics processor (GPU = graphics processing unit): a framebuffer (the
  pixel memory the screen shows, reached as MMIO — memory-mapped registers), a command ring
  (a queue of drawing commands), and `spark`, a small virtual machine that runs shader
  programs (per-pixel maths).
- **wasm32 build** — the same machine compiled to WebAssembly so a browser can run it.
- **Browser exhibit** — a static page showing the machine's screen, terminal and trace
  inspector (the trace is a log of recently executed instructions).

Nothing is borrowed from an existing ISA (instruction set architecture), assembler, compiler,
GPU model, or OS. The host toolchain is Rust; everything that runs *inside* the machine is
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

## What I built — repo map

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
script — see the [parity table in `Showcase/README.md`](Showcase/README.md#machine-parity-with-the-native-runner)
for the transcript/framebuffer hashes. The canonical boot-to-`exit` script fetches
41,159,421 instructions (**fetched** words; the `steps` counter also includes WFI
(wait-for-interrupt) wake retires, so it reads higher — the parity table explains the
difference).

**Status:** S9 complete — hardening + demo runbook; the v0.1.0 tag (`a648f81`) is applied
and unmoved, and every never-cut metric is met. Details in [CHANGELOG.md](CHANGELOG.md).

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

Contracts in `docs/specs/` are frozen — a change needs an ADR (architecture decision
record) — and scope cuts come only from the ordered cut list in `docs/ROADMAP.md`; every
claim above links to one of those contracts or to a runnable check in Verify.

- [Demo runbook](docs/DEMO.md) — the presenter script and its fallbacks (including the headless capture command)
- Frozen contracts: [ISA](docs/specs/ISA.md) · [MEMORY-MAP](docs/specs/MEMORY-MAP.md) · [ABI](docs/specs/ABI.md) · [LANGUAGE](docs/specs/LANGUAGE.md) · [OS](docs/specs/OS.md)
- [Showcase README](Showcase/README.md) — the browser exhibit, its wasm exports, and the parity evidence
- [North star](docs/NORTH-STAR.md) · [Roadmap](docs/ROADMAP.md)
