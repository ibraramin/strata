# Active context — VL Stack

## Current

- **S4a complete: V-lang backend core.** `Language/vlang/src/backend/{ir,emit}.rs` lower a checked
  unit to linear IR and deterministic vasm: spill-all frame slots, ABI §2 calls (args 0–3 in
  `a0`–`a3`, 4–7 stacked), sub-word canonicalisation/truncation, casts, short-circuit, all scalar
  control flow, const/static globals, deduped string data, builtins (`syscall`, `mmio_*`,
  `sizeof`/`alignof`, `unreachable`, `HALT`), and clean `implemented in S4b` diagnostics for
  pointers/arrays/structs. `Language/runtime/rt0-halt.s` (`_start: call main; halt`) plus
  `vrun lang build` (`--base`, `--rt0`, `--emit=ast|ir|asm`); `--rt0=kernel`/`--target` are
  rejected until S6a/S5.
- Frontend API is additive: `Checked::expr_type(span)` / `type_syntax(span)`; parser/AST/diagnostics
  and every frontend golden are unchanged.
- DoD gate 6/6; `cargo test -p vlang` = 169 executed (136 lib + 13 frontend + 19 backend_core + 1
  doctest; 1 ignored `golden_updater`); `cargo test --workspace` = 408 non-doctest + 3 doctests;
  clippy clean. `examples/hello.vl` prints `hello from v-lang\n` and exits 0 (18-byte transcript).
- Panel: round 1 (R1/Q2 CHANGES_REQUESTED, R2/Q1 APPROVED) → fixed the real `Op::MmioWrite`
  `t2`-clobber defect + three evidence gaps (8-arg stack positions, `unreachable`, bitwise/`!`) →
  round 2 R1/Q2 APPROVED + fresh confirmation APPROVED. Zero unresolved blocking findings.
- **Next:** S4b — aggregates/pointers + exec suite. Fresh session, paste the kickoff from
  `docs/sessions/S4b-aggregates-exec.md`.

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
- (S4a) S4b gaps return span-cited `backend: … is implemented in S4b` diagnostics — never panics.

## In progress

- Nothing. S4a is closed; S4b has not started.

## Next up (in order)

1. S4b aggregates/exec (arrays, structs, pointers `&`/`*`/`p[i]`, aggregate copies + params/returns
   per ABI §2, exec suite) → S5 GPU/spark.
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
