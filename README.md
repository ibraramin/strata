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
| `Tools/vrun/` | `vrun` — CLI: assemble, build, run, trace, pack disk |
| `Showcase/` | wasm build + static browser exhibit |
| `docs/` | north star, roadmap, frozen contracts, session briefs, ADRs |
| `state/` | session state + handoff (file-based memory between sessions) |

## Status

**S7b complete — the four demo apps run inside the machine.** `vcpu` (ISA v1), `vasm`, `vlang`
(frontend + backend + spark), `vgpu`, `vdev` (UART/timer/keyboard/disk) and `vrun`
(`asm`/`disasm`/`run`/`test` + `disk pack`) are green; V-OS boots from a VBFS image, the shell
lists/reads/hexdumps files, and `paint`, `snake`, `plasma` and `vtext` load from the disk as pid-1
children. `plasma` compiles its shader with the spark target at build time and uploads the words
through the GPU driver. Next: S8 — the wasm browser exhibit. Target: showcase-ready in ~4 weeks at
3 sessions/week, with a documented cut list.

## Demos

| App | What it shows |
|---|---|
| `paint` | GPU gallery: fills, a line fan, a four-way triangle sunburst, a procedural 64×64 sprite; keys `1`–`4`, `q` quits |
| `snake` | timer-and-keyboard game on a 20×15 grid, deterministic apple, wall/self → exit = score |
| `plasma` | a spark fragment shader compiled at build time, uploaded through `gpu_upload_shader`, 640×480 `SHADE` with `u0 = tick << 8` |
| `vtext` | the in-machine `/README`, paginated on the framebuffer console |
| `gputest` | the S7a driver proof: ring submit + hand-encoded spark upload |

All five run from the shell (`run paint`, or the `paint` alias). Headless capture (release —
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
