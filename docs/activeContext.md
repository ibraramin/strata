# Active context — VL Stack

## Current

- **S4b complete: V-lang aggregates + execution suite.** The backend now lowers arrays, structs and
  pointers (`&`, `*`, `*p = v`, `p[i]`), field chains, typed sub-word loads/stores, copy-on-assign
  (`__memcpy`) and aggregate parameters by pointer (ABI §2). Aggregate values are memory-only:
  aligned `LocalSlot` frame allocations below the vreg slots, `AddrSlot`/`AddrLocal`/`Load`/`Store`/
  `MemCopy` IR ops, and struct literals filled field-by-field in source order.
- `Language/runtime/mem.s` adds `__memcpy/__memset/__strlen/__streq` (documented ABI); `vrun lang
  build` prepends `rt0-halt.s` + `mem.s`. `examples/fib.vl` prints `fib(10) = 55\nrec(10) = 55\n`;
  hello is unchanged (same transcript hash).
- DoD gate 9/9; `cargo test -p vlang --test exec` = 3 tests (22 fixtures incl. the `--base
  0x0015_0000` slot program, the fib example and an aggregate determinism test); workspace 415
  passed + 1 ignored; clippy clean. The only golden delta is the deliberate bool-read
  canonicalisation in `tests/backend/core.{asm,ir}`.
- Panel: 4 lanes + fresh confirmation — outcome recorded in `state/handoff/latest.md` and
  `state/session-state.json`.
- **Next:** S5 — vGPU + spark. Fresh session, paste the kickoff from `docs/sessions/S5-gpu-spark.md`.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S2) `vasm`/`vdev` stay `no_std` + `alloc`, zero deps; `.include` only through `IncludeResolver`.
- (S2) `li`/`la` = `LUI`+`ORI` (ORI omitted when low 12 bits are zero); layout is a size fixpoint.
- (S3) `vlang` library is I/O-free (only the bin reads files); imports via injected `SourceProvider`.
- (S3) Grammar readings: trailing commas in struct definitions; array length = literal or one const;
  no array literals; parenthesized lvalues rejected; `sizeof`/`alignof` are type forms.
- (S3) Types: `char` ≡ `u8`, `bool` not an integer; no implicit conversions; literals adapt; casts
  int↔int and `u32`↔`*T`; shifts same-type; indices `i32`/`u32`; aggregate return rejected.
- (S3) Mutability: `let` immutable except deref-assignment through a pointer; params immutable.
- (S3) Entry: ≤1 `#[entry]`; halt `main() -> i32|void`, kernel `kmain() -> void`; `#[shader]`
  accepted and left to S5.
- (S3) Determinism: BTreeMap/Vec only; canonical AST dump; diagnostics sorted, prefixes pinned.
- (S4a) Backend = `backend::{ir,emit}` behind `compile(unit, checked) -> Compiled { ir, asm }`;
  the library keeps zero regular deps (vcpu/vasm/vdev are dev-deps for execution tests only).
- (S4a) Spill-all codegen: every vreg owns a 4-byte fp-relative slot (`frame = 40 + 4·nregs`;
  ra@fp-4, fp@fp-8, 8 arg-scratch slots fp-12..fp-40, vreg i @ fp-44-4i); no register allocator.
- (S4a) ABI §2 calls: args left-to-right into scratch slots, a0–a3 loaded, args 7→4 pushed (arg4 at
  0(sp)), caller cleans; `ra` always saved; `extern` bodies never emitted.
- (S4a) Sub-word values canonical 32-bit (sign/zero-extended; bool 0/1), truncated after
  arithmetic/shift/bitwise; loads lb/lbu/lh/lhu, stores sb/sh; shifts mask per ISA then truncate.
- (S4a) Data: functions/statics sorted by name; strings deduped by bytes (labels on first use,
  emitted sorted); internal labels contain `.` (`__vl.L<fn>.<n>`, `__vl.str.N`) so they cannot
  collide with V-lang identifiers; struct statics flatten with layout offsets/padding.
- (S4a) Runtime: `rt0-halt.s` = `_start: call main; halt` (a0 = status); `vrun lang build` embeds
  it, composes one vasm unit, delegates `--base`/stack-top to vasm; `--emit` prints without writing
  an image; `--rt0=kernel` (S6a) / `--target` (S5) rejected, not faked.
- (S4a) S4b gaps return span-cited `backend: …` diagnostics — no user-reachable panic. (S4b closed
  the aggregate/pointer gaps; aggregate returns, aggregate casts and constant aggregates stay
  diagnostics; internal codegen invariants fail fast.)
- (S4b) Aggregates are memory-only: locals get aligned frame allocations below the vreg slots, params
  are ABI §2 pointers, struct literals fill destinations/temporaries field-by-field in source order.
- (S4b) Copy-on-assign = `memcpy` semantics via `Op::MemCopy` → `call __memcpy`; every read/write is
  typed (`lb/lbu/lh/lhu/lw`, `sb/sh/sw`), and local scalar reads re-canonicalise their slot.
- (S4b) `Language/runtime/mem.s` ABI: `__memcpy/__memset(dst,src/byte,len)->dst`,
  `__strlen(s)->len`, `__streq(a,b)->0/1`; `vrun lang build` prepends `rt0-halt.s` then `mem.s`.
- (S4b) Exec suite: `Language/vlang/tests/exec.rs` drives `tests/exec/*.vl` + exact `.out`/`.exit`
  (S2 corpus convention); `base_slot.vl` builds at `0x0015_0000`; 22 fixtures + fib + determinism.
- (S4b) v1 array seeds: no array literal, so a local array is copied from a `*[T;N]` (fixtures use
  zeroed RAM at `0x002F_0000`); `&array` decays to `*T` per LANGUAGE §5 (one level for nested
  arrays), which the fixtures exercise directly (`&halves`, `&grid`, `&buf`, `&g.cells`).

## In progress

- Nothing. S4b is closed; S5 has not started.

## Next up (in order)

1. S5 GPU/spark (vgpu + spark target) → S6a kernel core.
2. S6a kernel core → S6b syscalls/shell → S7a disk/FS/GPU driver → S7b apps.
3. S8 wasm exhibit → S9 buffer/hardening.

## Blockers

- None. Founder action: `docs/NORTH-STAR.md` "Current stage" still says S1 (founder-owned; agents
  must not edit it).

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev` are too; `vlang`'s library has no I/O and
  file handling lives in its bin and `vrun`.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
