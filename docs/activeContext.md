# Active context — VL Stack

## Current

- **S0 complete (planning).** Contracts frozen, roadmap + session briefs written, workspace scaffold,
  state skeleton, gate script, initial commit.
- **Next:** S1 — vCPU core. Open a fresh session and paste the S1 kickoff prompt from
  `docs/sessions/S1-vcpu-core.md`.

## Recent decisions

- Rust workspace, custom 32-bit RISC ISA, machine-mode only (ADR-0001).
- GPU = MMIO framebuffer + 32-byte command ring + spark shader VM, synchronous submit.
- V-lang: strict C-like, 32-bit ints only; freestanding runtime; spark target for shaders.
- V-OS: single address space, 8 app slots of 64 KiB, RR preemption, VBFS flat read-only FS.
- Showcase: wasm32 raw-C-ABI module + plain static page (no bindgen, no CDN).

## In progress

- Nothing yet. S1 has not started.

## Next up (in order)

1. Founder review of `docs/NORTH-STAR.md` (founder-owned; draft v0).
2. S1: vCPU core → gate `cargo test -p vcpu`.
3. S2: assembler + CLI + UART/timer → hello transcript gate.
4. S3: frontend → S4: backend → S5: GPU/spark → S6: kernel → S7: drivers/apps → S8: exhibit → S9.

## Blockers

- None that block S1. North-star sign-off is pending but S1 may proceed.

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR.
- One session = one brief; cuts only from the ROADMAP ordered list.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
