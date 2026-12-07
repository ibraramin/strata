# Gpu/ — `vgpu`

The virtual GPU: MMIO control registers, 640×480 RGBA framebuffer, 32-byte command ring, and the
`spark` fragment-shader VM.

- Contracts: `docs/specs/MEMORY-MAP.md` §1–4 (VRAM, registers, command records), and
  `docs/specs/LANGUAGE.md` §9 (spark dialect + ISA).
- Built in S5. Host-I/O-free: rendering returns an RGBA buffer; PNG/window handling lives in
  `vrun`/`vshow`.
- Execution is synchronous and deterministic: the runner calls `process_pending(ram)` after a
  SUBMIT write; every command retires before the CPU's next instruction.
- Commands: FILL, LINE, TRI, SPRITE, SHADE, PRESENT. Reserved ops are ignored.
- Test gate: `cargo test -p vgpu` (raster goldens, clipping, ring wrap, spark pixel goldens) plus
  PNG capture in `vrun`.

Rules: no async pipeline, no blending, no 3D beyond flat TRI (north-star non-goals).
