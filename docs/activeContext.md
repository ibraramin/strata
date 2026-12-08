# Active context — VL Stack

## Current

- **S5 complete: vGPU + spark.** New crate `Gpu/` → `vgpu` (host-I/O-free, dep `vcpu` only): the
  framebuffer device at `0x0040_0000` and the GPU register block at `0x0060_0000` (control + four
  4 KiB spark slots), 32-byte command records drained synchronously on `SUBMIT`, FILL/LINE/TRI/
  SPRITE/SHADE/PRESENT, and the spark VM (frozen encoding, 18 opcodes, embedded 1024-entry sin LUT,
  PACK 16.16→8-bit, 1024-instruction budget).
- `vlang` gained a parse-only `load` and `vlang::spark`: the restricted §9.1 checker + lowering to
  little-endian words (`--target=spark`, `.spark` output, `--emit=ast|ir|asm`). `vcpu` gained one
  additive `Bus::split_mut` so the runner can lend the GPU RAM + VRAM for one drain.
- `vrun run --frame-out FILE.png` writes a deterministic dependency-free PNG (stored-deflate zlib)
  at run end and prints the framebuffer FNV-1a. `examples/gpu_demo.vl` loads the 39 compiled words
  of `examples/gpu_shader.vl` through MMIO, submits FILL+SHADE+LINE+PRESENT, exits 0.
- Gate 6/6; workspace 486 passed + 1 ignored; clippy clean. Frame: 640×480 plasma with a yellow
  diagonal, FNV `0x1f90675b7866005b`, PNG sha256 `a6a405ac…1563`, @vision verdict **PASS**.
- **Next:** S6a — kernel core + trap stub. Fresh session, paste the kickoff from
  `docs/sessions/S6a-kernel-core.md`.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S2) `vasm`/`vdev` stay `no_std` + `alloc`, zero deps; `.include` only through `IncludeResolver`.
- (S2) `li`/`la` = `LUI`+`ORI`; layout is a size fixpoint.
- (S3) `vlang` library is I/O-free; imports via injected `SourceProvider`; deterministic dumps.
- (S3) Grammar readings: trailing commas in struct defs; no array literals; no float literals.
- (S3) Types: no implicit conversions; literals adapt; casts int↔int and `u32`↔`*T`.
- (S4a) Spill-all codegen (`frame = 40 + 4·nregs`), ABI §2 calls, typed sub-word accesses.
- (S4b) Aggregates are memory-only; copy-on-assign via `__memcpy`; typed loads/stores; 22-program
  exec suite; `&array` decays to `*T`.
- (S5) vgpu is two devices (`Vram` + `Gpu`) because the map's hole at `0x0052_C000–0x005F_FFFF`
  must stay unmapped/faulting; one FB+hole+regs region would accept writes into the hole.
- (S5) `Bus::split_mut` is the additive runner hook for devices that need RAM *and* another device;
  no bus behaviour changed.
- (S5) SUBMIT drains right after the CPU step that wrote it; spark work never advances MTIME.
- (S5) Ring: clamp to RING_SIZE on overflow, stop on an unreadable record, ignore invalid
  RING_SIZE/unaligned RING_BASE writes; wide DATA stores write 2/4 consecutive program bytes.
- (S5) Spark: i32/u32 only, 16.16 whole-number literals inside MOVI's ±16 range (fractions via
  division), `pack` only at return, locals r8–r27, every assignment statement rejected (§9.1).
- (S5) `--frame-out` = dependency-free deterministic PNG in vrun (stored deflate) + FNV evidence;
  `--window` remains a rejected S8 flag.

## In progress

- Nothing. S5 is closed; S6a has not started.

## Next up (in order)

1. S6a kernel core (trap stub, `--rt0=kernel`) → S6b syscalls/shell → S7a disk/FS/GPU driver →
   S7b apps (paint, plasma, snake, vtext).
2. S8 wasm exhibit → S9 buffer/hardening (register allocator, raster fast path).

## Blockers

- None. Founder action: `docs/NORTH-STAR.md` "Current stage" still says S1 (founder-owned; agents
  must not edit it).

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev`/`vgpu` are too; `vlang`'s library has no
  I/O and file handling lives in its bin and `vrun`.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
