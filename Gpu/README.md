# vgpu — GPU device model and spark fragment VM

Deterministic implementation of the frozen GPU contract in `docs/specs/MEMORY-MAP.md` §3–4 and
the spark ISA in `docs/specs/LANGUAGE.md` §9.2. The crate is a host-I/O-free library with one
dependency, `vcpu` (`Device` / `Memory` traits); it has no filesystem, environment, thread, clock
or randomness access, and therefore compiles for `wasm32-unknown-unknown`.

## Layout

| Address | Owner |
|---|---|
| `0x0040_0000`–`0x0052_BFFF` | framebuffer VRAM, 640×480 RGBA8888 ([`Vram`]) |
| `0x0060_0000`–`0x0060_0FFF` | GPU control registers ([`Gpu`]) |
| `0x0060_1000`–`0x0060_4FFF` | spark window, 4 × 4 KiB program slots |

Register and command-record layouts are defined in `docs/specs/MEMORY-MAP.md` §3–4 and are not
duplicated here. Pixels are bytes `R, G, B, A`; a little-endian `u32` store is therefore exactly
the `0xAABBGGRR` color word.

## Public API

```rust
pub const FB_BASE: u32 = 0x0040_0000;
pub const FB_WIDTH: u32 = 640;
pub const FB_HEIGHT: u32 = 480;
pub const FB_SIZE: u32 = 1_228_800;
pub const GPU_BASE: u32 = 0x0060_0000;
pub const GPU_SIZE: u32 = 0x5000;
pub const SPARK_BASE: u32 = 0x0060_1000;
pub const SPARK_SLOT_COUNT: usize = 4;
pub const SPARK_SLOT_SIZE: u32 = 0x1000;

impl Vram {
    pub fn new() -> Self;
    pub fn pixels(&self) -> &[u8];
    pub fn pixels_mut(&mut self) -> &mut [u8];
}

impl Gpu {
    pub fn new() -> Self;
    pub fn submit_pending(&self) -> bool;
    pub fn frame_count(&self) -> u32;
    pub fn process_pending(&mut self, mem: &mut dyn vcpu::Memory);
}

pub mod vm {
    pub const MAX_INSTRUCTIONS: usize = 1024;
    pub fn execute(program: &[u8], inputs: [i32; 8]) -> u32;
}

pub mod lut {
    pub const TAU_16_16: i64 = 411_775;
    pub const SIN: [i32; 1024];
    pub fn sin(x: i32) -> i32;
    pub fn cos(x: i32) -> i32;
}
```

`Vram` and `Gpu` implement `vcpu::Device`. Both are `Clone` (full state) and `Debug`; the runner
still decides where VRAM lives — the GPU writes pixels only through
`mem.write32(FB_BASE + (y*640 + x)*4, color)`.

## Kernel driver and the upload flow (S7a)

Apps never touch this window; `OS/kernel/gpu.vl` is the only writer (OS §7's driver boundary):

- `gpu_init` allocates a 128-entry ring in kernel heap, writes `RING_BASE`/`RING_SIZE`, and resets
  `CMD_HEAD`. The driver's HEAD is a monotonic counter (`index = HEAD & 127`), so wrap-around is
  correct and the published span never exceeds the ring.
- `gpu_submit` (syscall 13) copies the caller's 8-word records (byte-safe loads, so an unaligned
  app buffer is legal) and appends `{op = 6 (PRESENT), 0…}` when `flags` bit0 is set, then writes
  `CMD_HEAD` and `SUBMIT`. The runner drains synchronously right after the storing instruction
  retires, so the frame is complete when the syscall returns; `CMD_TAIL == CMD_HEAD` between
  submits.
- `gpu_upload_shader` (syscall 19) is the frozen upload path: select `PROG_SEL`, write `LEN`, then
  `ADDR`/`DATA` per byte (ADDR never auto-increments). `gputest` uploads three hand-encoded
  instructions (`MOVI r28, 64` → 1.0 red, `PACK r31`, `HALT`) and submits a `SHADE` of a 96×96
  rect, which proves program memory reaches the VM end to end.

## plasma: compiled shaders through the driver (S7b)

S7b replaces the hand-encoded words with the real pipeline:

1. `OS/build.sh` runs `vrun lang build OS/apps/shader.vl --target=spark -o build/plasma.spark`
   (69 instructions / 276 B for the current field), using the spark checker + emitter of
   `Language/vlang/src/spark/` (LANGUAGE §9.1: straight-line 16.16 arithmetic only).
2. It generates `build/gen/plasma_bytes.vl` — the compiled words as a `\xNN` byte string plus
   `PLASMA_SHADER_LEN` — because v1 has no array literals (LANGUAGE §5); `OS/apps/plasma.vl`
   imports that file.
3. The app uploads the byte array with syscall 19 (slot 0), then submits one `SHADE` record per
   frame covering the whole 640×480 framebuffer with `u0 = tick << 8` and PRESENT (`flags` bit0).
   Three frames are paced by `sleep` so MTIME actually advances between them (spark work never
   moves MTIME); `q` exits 0.

The shader itself sums three interfering sines — `sin(px + t)`, `sin(py·1.5 + t/2)` and a radial
`sin(dist·3 + t·2)` around the frame centre — normalises the sum to [0, 1] and uses a fourth sine
to split it into R/G/B before `pack`. Nothing in the shader branches; every value is a `let`, so
each pixel executes the same straight-line program.

## Pinned choices

These are the implementation decisions the contract leaves open. Tests pin each one.

- **Register width.** Control registers are word registers. Byte and halfword accesses are
  read-modify-writes of the containing register word; `write16`/`write32` are atomic per register.
  A 32-bit `SUBMIT` store therefore sets the pending flag once, not four times.
- **Reset values.** `STATUS` reads `0x4` (ready, not busy); `RING_SIZE` and `RING_BASE` reset to 0.
- **RING_BASE.** Writes that are not 4-byte aligned are ignored (including partial byte writes
  that would misalign the stored value).
- **RING_SIZE.** Writes that are 0, above 256, or not a power of two are ignored, so the register
  always holds a valid size or its reset value 0. A zero/invalid size makes `process_pending`
  consume the pending flag and execute nothing.
- **Ring overflow.** `pending = HEAD - TAIL`; the drain clamps to `RING_SIZE` (and 256), so a full
  or wrapped ring executes only its last `RING_SIZE` published entries (`HEAD - RING_SIZE ..
  HEAD`). Entries execute in order and `TAIL` advances per entry.
- **Unreadable records.** If any word of the next record is outside memory, the drain stops without
  faulting, `TAIL` remains on that record's index, and the record stays unexecuted. The `SUBMIT`
  pending flag itself is always consumed by the `process_pending` call.
- **SUBMIT timing.** Nothing executes inside the MMIO write; `process_pending` is a separate
  runner call. The contract writes `1`; the device sets the pending flag for **any non-zero** value
  and ignores `0`. Calling `process_pending` with no pending `SUBMIT` is a no-op (idempotent).
- **Reserved ops.** Opcodes `7..=255` are completed and otherwise ignored.
- **SPRITE is all-or-nothing.** The full `w*h*4` source range is validated and copied through
  `Memory::read_bytes` before drawing. Any out-of-range byte, address overflow, or allocation
  failure leaves the destination completely untouched.
- **SHADE.** Slot indices above 3 and slots with `LEN == 0` are no-ops. The program sees the
  command's unclipped `w`/`h` in `r2`/`r3`; the destination rect is clipped before iteration.
  Spark work runs entirely inside `process_pending` and never advances the CPU tick counter.
- **TRI winding.** The signed area is computed first; if negative, two vertices are swapped, so
  clockwise and counter-clockwise input produce identical coverage. The fill rule is
  `edge >= 0` for top/left edges and `edge > 0` otherwise, where (after normalization) a **top**
  edge is horizontal and points right (`dy == 0 && dx > 0`) and a **left** edge points up
  (`dy < 0`). A shared edge is therefore covered by exactly one of two adjacent triangles.
- **LINE** is integer Bresenham, width 1, inclusive of both endpoints, clipped per plot. No
  floating point DDA exists anywhere in the rasterizer.
- **Wide `DATA` writes.** A 16- or 32-bit store whose first byte is inside the `DATA` register
  word stores 2 or 4 consecutive bytes at the current `ADDR` (because the bus delivers a wide
  store as one call). A single byte store is the canonical form. `ADDR` never auto-increments. A
  wide write whose byte range leaves the 4 KiB slot is dropped entirely.
- **Spark window validation.** `PROG_SEL` accepts 0–3, `ADDR` 0–4095, `LEN` 1–4096; other writes
  are ignored. Lengths are per slot. `EXEC_NOTE` and `DATA` read 0.

## spark constants and rounding

- `1.0 = 0x0001_0000` (16.16). All arithmetic wraps; MUL/DIV use `i64` intermediates and truncate
  to 32 bits on store. `DIV` by zero is 0. `SQRT` is integer `isqrt(u64(ra) << 16)`, negative
  input yields 0.
- The sine table `lut::SIN` has 1024 entries, `SIN[i] = round(sin(i·2π/1024)·65536)`, embedded as
  a `const` array (generated offline; no runtime trigonometry, no floating point in shipped code).
- Radian-to-index conversion uses `TAU_16_16 = 411_775 = round(2π·65536)`:
  `index = round(radians·1024 / 411775)` in `i64`, rounded half away from zero, then wrapped with
  `& 1023`. `cos(x) = sin(index + 256)`.
- `PACK` channel conversion is `clamp((c16·255 + 0x8000) >> 16, 0, 255)`, so the `0x8000` tie
  rounds up (0.5 → 128). Output is `0xFF000000 | b8<<16 | g8<<8 | r8`. `CLAMP01` and `SAT` clamp
  to `[0, 0x10000]`.
- The VM decodes at most 1024 instructions per pixel. Registers start at 0 each call, `r0..r7` are
  the SHADE inputs, `r28..r30` are the PACK inputs and `r31` is the result. Reserved opcodes
  `18..=63`, a `HALT`, or the end of the program stop execution.

## Test inventory

`cargo test -p vgpu` (46 tests, all in-crate, no filesystem, no dev-dependencies):

- LUT: anchors `0/256/512/768`, every entry within 1 LSB of `round(sin(...)·65536)`, index wrap
  and negative-angle rounding.
- MMIO: idle `STATUS = 0x4`; read-only writes ignored; unknown offsets; RING_BASE alignment;
  RING_SIZE power-of-two/max validation; HEAD/TAIL; byte/halfword/word register access; SUBMIT
  consumption and idempotence; FRAME_COUNT per PRESENT; zero ring size consumes SUBMIT.
- Ring: wraparound with `RING_SIZE = 4` and 6 publishes (only 4 execute); reserved op tolerance;
  unreadable record leaves `TAIL` on its index; full-state `clone_device`.
- Raster: FILL with clipping; Bresenham LINE inclusive + clipped; TRI both windings, clipped,
  top-left shared-edge partition; SPRITE color key, opaque copy, out-of-range source is a no-op
  with untouched destination, destination clipping.
- SHADE: per-pixel registers/uniforms, clipped rect with unclipped `w`/`h`, `LEN = 0` and slot > 3
  no-ops, exact 4×1 pixel vector for a PACK shader.
- spark VM goldens for every opcode: MOVI sign extension, MOV, wrapping ADD/SUB, signed MUL/DIV
  (including negatives and DIV by zero), MIN/MAX/ABS/FLOOR/FRAC, SIN/COS, SQRT (4.0 → 2.0,
  negative → 0), CLAMP01/SAT, PACK (`0x8000` tie, clamping, alpha), reserved = HALT, instruction
  budget 1024, implicit HALT at program end.
- Determinism: two independent runs produce byte-identical VRAM.

The default zeroed 640×480 VRAM has SHA-256
`3630e065eb7b4540fbab11dbfd2619e8500f211b9c404380a1867fdc44b77c0c`.

## Crate boundary

- No host I/O and no clocks: all effects are register/ring state plus the injected `Memory`.
- No `HashMap` or other nondeterministic containers; iteration orders are explicit.
- Single dependency: `vcpu` (workspace path). Host tools (PNG, window) belong to `vrun`/`vshow`.
- Out of scope by contract: async/vsync/IRQ, blending, textures, windowing and 3D.
