# Cpu/ — `vcpu`

The machine core: 32-bit custom RISC CPU, bus, trap engine, IRQ sampling.

- Contract: `docs/specs/ISA.md` (frozen v1).
- Built in S1. Host-I/O-free (no fs/env/threads/time) so it compiles to wasm unchanged.
- Public surface (target): `Machine::new`, `step`, `run_until`, register/CSR accessors,
  `set_irq_line`, full-state snapshot.
- `Device` trait lives here; device crates (`vdev`, `vgpu`) implement it.
- Test gate: `cargo test -p vcpu` (per-instruction vectors + trap/IRQ/WFI tests).

Rules: no opcodes outside the spec, no host I/O, every behavior deterministic.
