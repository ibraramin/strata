# Drivers/ — `vdev`

Host-side models of the machine's simple devices, implementing `vcpu::Device`.

- Contracts: `docs/specs/MEMORY-MAP.md` §5–8 (timer, UART, keyboard, disk).
- Built across S2 (UART, timer), S6b (keyboard), S7a (disk). Host-I/O-free; the runner supplies input
  bytes and receives output callbacks.
- Timer owns the deterministic tick model (instructions → ticks), including WFI fast-forward.
- Test gate: `cargo test -p vdev` plus transcript-level integration in `vrun`.

Rules: register layouts are frozen; no wall-clock, no threads, no randomness.
