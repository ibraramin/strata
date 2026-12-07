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

**S0 planning complete.** Contracts frozen: ISA, memory map, ABI, language, OS.
Next: S1 — vCPU core (`docs/sessions/S1-vcpu-core.md`).

## The rules that keep this shippable

Contracts are frozen in `docs/specs/`; changes require an ADR. Scope cuts are only
applied from the ordered cut list in `docs/ROADMAP.md`. One opencode session per brief,
one commit per session, handoff updated at the end of every session.

North star: `docs/NORTH-STAR.md`. Roadmap: `docs/ROADMAP.md`.
