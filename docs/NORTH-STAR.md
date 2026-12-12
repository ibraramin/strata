# NORTH STAR — VL Stack

> **Founder-owned.** This file is drafted by the planning session and edited only by the founder.
> Agents read it; they never rewrite it. Status: **approved v1 (founder, 2026-12-08)**.

## Goal

Showcase end-to-end low-level engineering capability by building one coherent computing stack
from scratch — custom CPU, custom GPU, custom systems language, and an OS written in that
language — and package it as a single artifact anyone can open and understand.

The claim the project must prove:
**"I designed the ISA, the machine, the toolchain, the language, the GPU, the kernel, the drivers,
and the apps inside it — and you can boot it in your browser."**

## Why this shape (and not a list of unrelated demos)

One vertical stack forces the hard skills to surface — interface contracts, debugging across
layers, binary encoding, calling conventions, trap handling, scheduling, driver design — and
gives reviewers a single narrative instead of scattered repositories.

## Current stage

**Post-v0.1.0 (updated 2026-12-12 at founder direction):** S0–S9 complete and tagged `v0.1.0`
(`a648f81`); post-release hardening, showcase bug fixes, brag assets, and the multi-page frontend
(bake-off round 2, `default` adopted) have landed since. All five success metrics below are met;
remaining work is founder-pick only. Original target (met): showcase-ready in 4 weeks at
3 sessions/week (11 build sessions + 1 buffer/hardening session), ROADMAP cut list as schedule valve.

## Non-goals (locked; do not add without founder approval)

- No paging/MMU or U-mode privilege separation (machine-mode only, memory by convention).
- No FPU, no SMP, no networking, no audio.
- No 3D rasterizer (flat triangles only), no GPU async/vsync pipeline (synchronous submit).
- No self-hosted compiler; the compiler is Rust.
- No package manager, no dynamic linking, no multiple address spaces.
- Not production software: correctness targets are *demonstrable and tested*, not hardened.

## Success metrics (what "done" means at S8/S9)

1. `bash OS/build.sh && bash Showcase/build.sh` produces a static site; opening it boots V-OS to a
   shell in a browser, from a clean clone, with only documented commands.
2. Demos run inside the machine, written in V-lang: `paint` (GPU fill/line/tri/sprite),
   `plasma` (spark fragment shader), `snake` (timer + keyboard), `vtext` (framebuffer console).
3. The toolchain is honest: assembler round-trips, compiler golden tests, ISA conformance suite,
   deterministic framebuffer diffs — all green in `cargo test --workspace`.
4. A visitor can understand the stack in ~10 minutes: exhibit has screen, terminal, instruction
   trace inspector, and architecture diagrams linked from a single page.
5. Nothing is faked: no prebuilt OS, no borrowed ISA encoding, no host-side shortcut for the
   demos — everything executes on the emulated machine.

## Founder sign-off

- [x] Goal, non-goals, and success metrics approved (founder, 2026-12-08).
- Deadline target: 4 weeks at 3 sessions/week (11 build sessions + 1 buffer/hardening session).
  Changes require an ADR.
- Definition of "portfolio-ready" in the founder's own words:
  Approved: the five success metrics above, demonstrated from a clean clone with only the documented
  commands.
