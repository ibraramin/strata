# VL Stack (working title)

A complete, self-built computing stack for showcasing low-level engineering:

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

Nothing is borrowed from an existing ISA, assembler, compiler, GPU model, or OS. The host
toolchain is Rust; everything that runs *inside* the machine is built in this repo.

## Repo map

| Path | Contents |
|---|---|
| `Cpu/` | `vcpu` — CPU core, bus, trap engine, MMIO dispatch |
| `Drivers/` | `vdev` — UART, timer, keyboard, disk host models |
| `Gpu/` | `vgpu` — framebuffer device, command ring, spark shader VM |
| `Language/vasm/` | `vasm` — assembler, disassembler, image format |
| `Language/vlang/` | `vlang` — V-lang compiler (frontend, backend, spark target) |
| `OS/` | V-OS kernel, drivers, shell, apps — written in V-lang |
| `Vm/` | `vmachine` — shared image loader/validator, GPU-memory view, and single-step core used by both runners |
| `Tools/vrun/` | `vrun` — CLI: assemble, build, run, trace, pack disk |
| `Showcase/` | `vshow` wasm module (`Showcase/vshow/`) + static browser exhibit (`Showcase/web/`) |
| `docs/` | north star, roadmap, frozen contracts, session briefs, ADRs, demo runbook (`docs/DEMO.md`) |
| `state/` | session state + handoff (file-based memory between sessions) |

## Status

**S9 complete — hardening + demo runbook; the stack is frozen for the v0.1.0
tag.** `vcpu` (ISA v1), `vasm`, `vlang` (frontend +
backend + spark), `vgpu`, `vdev` (UART/timer/keyboard/disk), `vrun`
(`asm`/`disasm`/`run`/`test` +
`disk pack`) and the V-OS kernel/apps are green, and the same machine is compiled to
`wasm32-unknown-unknown` as `Showcase/vshow` — a raw C-ABI module with no imports that boots V-OS
to a shell on a static page (screen, UART terminal, instruction trace, architecture docs). The
native CLI and the wasm module agree byte for byte: the canonical smoke transcript sha256 is
identical and both fetch 40,558,829 instructions. S9 closed the buffer session with a
clean-clone proof and the 60-second demo runbook in `docs/DEMO.md`; no known cut-list items
were taken — every never-cut metric is met.

## Boot it in a browser

```bash
rustup target add wasm32-unknown-unknown   # once; no toolchain version change
bash OS/build.sh                           # kernel + disk image
bash Showcase/build.sh                     # vshow.wasm + Showcase/dist/ + Node smoke gate
python3 -m http.server -d Showcase/dist 8000
# open http://127.0.0.1:8000/
```

One wasm module, one HTML page, one CSS file, one JS file — no wasm-bindgen, no bundler, no CDN, no
network requests after load. Boot, then type `help`, `ls`, `cat /README`, `run plasma`, `exit` on
the emulated keyboard; the framebuffer, terminal and trace panes are the machine's own VRAM, UART
bytes and step log. `Showcase/README.md` documents the twelve-function ABI, the status codes, the
determinism/parity evidence and why there is no bindgen. A 60-second presenter
script with fallbacks lives in `docs/DEMO.md`.

## Demos

| App | What it shows |
|---|---|
| `paint` | GPU gallery: fills, a line fan, a four-way triangle sunburst, a procedural 64×64 sprite; keys `1`–`4`, `q` quits |
| `snake` | timer-and-keyboard game on a 20×15 grid, deterministic apple, wall/self → exit = score |
| `plasma` | a spark fragment shader compiled at build time, uploaded through `gpu_upload_shader`, 640×480 `SHADE` with `u0 = tick << 8` |
| `vtext` | the in-machine `/README`, paginated on the framebuffer console |
| `gputest` | the S7a driver proof: ring submit + hand-encoded spark upload |
| `edit` | RAM-only modeless editor: loads a copy of `/README`, insert/move/delete in RAM, Ctrl+S dumps to the terminal (never to disk), Esc quits |

All six run from the shell (`run paint`, or the `paint` alias). Headless capture (release —
plasma's full-screen SHADE is host-heavy in a debug build):

```
bash OS/build.sh
cargo run --release -p vrun -- run build/kernel.vbin --disk build/disk.img --headless \
  --max-instr 600000000 --keys "run paint\n2\n3\nq\nexit\n" \
  --transcript /var/tmp/opencode/s7b/paint.txt --frame-out /var/tmp/opencode/shots/s7b-paint.png
```

## The rules that keep this shippable

Contracts are frozen in `docs/specs/`; changes require an ADR. Scope cuts are only
applied from the ordered cut list in `docs/ROADMAP.md`. One opencode session per brief,
one commit per session, handoff updated at the end of every session.

North star: `docs/NORTH-STAR.md`. Roadmap: `docs/ROADMAP.md`.
