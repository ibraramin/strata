# ADR-0001 — Stack decisions (S0)

- Status: Accepted (founder-approved via S0 kickoff questions, 2026-12-07)
- Owners: orchestrator (author), founder (approver)
- Supersedes: none

## Context

Greenfield project. Goal: a complete self-built computing stack (CPU, GPU, language, OS) that
boots in a browser and proves low-level depth within ~3 weeks of build sessions. The workspace
already contained empty area directories (`Cpu/`, `Gpu/`, `Language/`, `Drivers/`, `OS/`,
`Showcase/`).

## Decisions

1. **Host toolchain: Rust (stable 1.92, edition 2024), cargo workspace.**
   Rationale: fast iteration, memory safety for a debugger-heavy codebase, first-class
   `wasm32-unknown-unknown` support for the exhibit. Alternatives rejected: C (slower to build
   tooling safely), Zig (weaker ecosystem for this shape).
2. **ISA: fully custom 32-bit fixed-width RISC encoding.** Not RV32I-compatible.
   Rationale: strongest ownership claim; encoding design cost is low and the assembler is ours
   either way. Machine-mode only (no U-mode) to protect the schedule.
3. **GPU: MMIO framebuffer + 32-byte command ring + `spark` fragment-shader micro-VM**, executed
   synchronously for determinism. Rationale: enough to be a real device model and to make the
   language's shader dialect run on the GPU; avoids async/vsync complexity.
4. **Language: strict, C-like, 32-bit-integer systems language (`V-lang`, `.vl`)**, compiled by a
   Rust toolchain (`vlang` → `vasm` → `.vbin`). Freestanding first (no libc); shader subset
   compiles to spark. Alternatives rejected: retro BASIC (weak systems story), self-hosted
   compiler (schedule killer).
5. **OS: single address space by convention, machine-mode only, preemptive round-robin scheduler,
   8 fixed app slots, flat FS.** Rationale: honest OS behavior (traps, IRQs, syscalls, drivers)
   without paging/MMU debugging cost. Non-goal documented in the north star.
6. **Showcase: wasm32 build of the whole machine + static browser exhibit.** Alternatives
   rejected: native-only (distribution friction), both (extra polish session).
7. **Working names:** vCPU / vGPU / V-lang / V-OS; branding decided at S8.
8. **Git:** repository initialized in S0; one commit per session minimum; branch `main` only.

## Consequences

- The ISA, memory map, ABI, language, and OS specs become frozen contracts in `docs/specs/`;
  changes require a new ADR and version bump.
- Libraries must stay host-I/O-free so the same machine compiles to wasm (project AGENTS.md rule).
- Schedule assumes ~3 sessions/week; budget one buffer session (S9).

## What would change these decisions

- wasm32 toolchain proves unstable for the machine → switch exhibit to native + recorded demo,
  after ADR.
- S3/S4 language work exceeds 2 sessions → cut language features (no structs in v1) before
  touching the OS plan.
- S5 spark work exceeds its session → ship FILL/LINE/TRI only and keep spark as CLI demo (cut #1).
