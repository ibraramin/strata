# Active context — VL Stack

## Current

- **S0 complete (planning + contract revision).** Contracts frozen v1 after a 4-lane panel
  (ADR-0002), 11 build session briefs + S9 buffer written, workspace scaffold, state skeleton,
  gate script, two commits.
- **Next:** S1 — vCPU core. Open a fresh session and paste the S1 kickoff prompt from
  `docs/sessions/S1-vcpu-core.md`.

## Recent decisions

- Rust workspace, custom 32-bit RISC ISA, machine-mode only (ADR-0001).
- GPU = MMIO framebuffer + 32-byte command ring + spark shader VM, synchronous submit.
- V-lang: strict C-like, 32-bit ints only; freestanding runtime; spark target for shaders.
- V-OS: single address space, 8 app slots of 64 KiB, RR preemption, VBFS flat read-only FS.
- Showcase: wasm32 raw-C-ABI module + plain static page (no bindgen, no CDN).
- S0 panel fixes (ADR-0002): trap stack split, LUI+ORI `li`, syscalls 16–19, `/name` paths,
  single `_start`, staged OS init, straight-line spark (64-bit intermediates), session splits
  (S4a/b, S6a/b, S7a/b).

## In progress

- Nothing yet. S1 has not started.

## Next up (in order)

1. Founder review of `docs/NORTH-STAR.md` (founder-owned; draft v0).
2. S1 vCPU core → `cargo test -p vcpu` (≥60 vectors).
3. S2 assembler/CLI → hello transcript + `vrun test`.
4. S3 frontend → S4a backend core → S4b aggregates/exec → S5 GPU/spark.
5. S6a kernel core → S6b syscalls/shell → S7a disk/FS/GPU driver → S7b apps.
6. S8 wasm exhibit → S9 buffer/hardening.

## Blockers

- None. `docs/NORTH-STAR.md` approved by the founder on 2026-12-08; S1 may proceed.

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
