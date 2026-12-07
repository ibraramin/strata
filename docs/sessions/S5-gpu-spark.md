# S5 — vGPU + spark (`vgpu`, spark target, frame output)

## Goal

A real device model the machine can drive: MMIO framebuffer + 32-byte command ring (FILL, LINE,
TRI, SPRITE, SHADE, PRESENT), deterministic PNG capture, and the spark fragment VM with a
V-lang shader target. End state: a V-lang program draws a frame on the emulated GPU; the PNG is
captured and visually verified.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/MEMORY-MAP.md` §1–4 (VRAM, GPU regs incl. TAIL semantics, command records, spark
   window 4 × 4 KiB, tick scope)
3. `docs/specs/LANGUAGE.md` §9 (spark dialect restrictions + ISA incl. PACK/PACK-16.16 rule)
4. `docs/specs/ABI.md` §5 (`--frame-out`), and the S4b handoff.
5. This brief.

## Inputs / contracts

MEMORY-MAP.md §3–4 and LANGUAGE.md §9 are frozen (opcodes, register maps, formats, command layout).
Spark v1 is straight-line arithmetic only — do not add branches or comparisons. Internal Rust APIs
are free; LUT constants/rounding are fixed in code + goldens and documented in `Gpu/README.md`.

## Tasks

1. `Gpu/` package `vgpu` (lib; no host I/O): VRAM 640×480 RGBA, framebuffer readback, `Gpu` device
   implementing `vcpu::Device` for control + spark windows, pending-SUBMIT state machine.
2. Execution model: runner calls `gpu.process_pending(mem)` after each CPU step when SUBMIT was
   written; consumes ring entries in order while TAIL != HEAD; FRAME_COUNT per PRESENT;
   deterministic; spark work does not advance the tick counter.
3. Raster: FILL, LINE (integer Bresenham, width 1), TRI (integer edge functions, top-left fill
   rule, clipped), SPRITE (RAM source via the injected memory accessor, color key), SHADE (spark
   over clipped rect), PRESENT. All ops clipped; reserved ops ignored; SPRITE out-of-range = no-op.
4. spark VM: bytecode load from the 4 KiB slot window, 32-bit instruction decode per LANGUAGE.md
   §9.2, fixed-point ops, deterministic SIN/COS LUT (1024 entries,
   `round(sin(i·2π/1024)·65536)`, cos = sin(i+256)), SQRT, PACK with the 16.16→8-bit conversion
   rule, CLAMP01/SAT, 1024-instruction-per-pixel budget, r31 output.
5. `vlang --target=spark`: restricted checker (LANGUAGE.md §9.1), lowering to spark bytecode,
   compile error on forbidden constructs/budget overflow, byte output to a `.spark` file.
6. `vrun --frame-out FILE.png` (PNG encoding lives in vrun; add `png` there) + frame hash tests;
   optional `--window` via a feature — not gated, do not let it block the session.
7. Demo `examples/gpu_demo.vl`: builds a ring in RAM, writes GPU regs/ring via `mmio_write32`,
   SUBMITs, PRESENTs, HALT(0). Deterministic frame; framebuffer hash golden test.
8. Tests: MMIO contract (ready/TAIL/FRAME_COUNT/SUBMIT), ring wraparound (RING_SIZE=4), each op
   incl. clipping/edge cases, sprite key, spark op goldens (incl. PACK channel math), a shader
   compile→pixel golden, reserved-op tolerance.
9. README updates (`Gpu/README.md`, spark constants; do not edit LANGUAGE.md).

## Out of scope

GPU IRQ/async/vsync, blending, textures, 3D, OS integration, window polish.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s5 && mkdir -p /var/tmp/opencode/s5 /var/tmp/opencode/shots" \
  "cargo test -p vgpu" \
  "cargo test -p vlang --test spark" \
  "cargo run -p vrun -- lang build examples/gpu_demo.vl -o /var/tmp/opencode/s5/gpu_demo.vbin" \
  "cargo run -p vrun -- run /var/tmp/opencode/s5/gpu_demo.vbin --headless --max-instr 5000000 --frame-out /var/tmp/opencode/shots/s5-gpu-demo.png" \
  "test -s /var/tmp/opencode/shots/s5-gpu-demo.png"
```

Then **look at the PNG** (delegate to `@vision` with the path) and record the verdict + sha256 in
the handoff. A green suite is not enough.

## Evidence / handoff

- Rows: each op → test; spark op → golden pixel test; demo → PNG path + vision verdict; frame hash →
  test.
- Commit `S5: vGPU, command ring, spark VM, spark target`. EOL ritual + panel:
  R1 = raster/VM correctness; R2 = MMIO contract/determinism/clipping; Q1 = scope; Q2 = DoD
  (PNG actually examined).

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S5-gpu-spark.md.
> Contracts: MEMORY-MAP.md §1–4, LANGUAGE.md §9, ABI.md §5. Build vgpu + spark + `--frame-out`,
> run the gate, then inspect the PNG and record what you saw. Panel, state/handoff, commit.
