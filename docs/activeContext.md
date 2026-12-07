# Active context — VL Stack

## Current

- **S3 complete: V-lang frontend.** `Language/vlang` (lib + `vlang` bin, zero deps, host-I/O-free
  library): lexer with byte spans, recursive-descent parser for the frozen §4 grammar, depth-first
  imports (dedupe/cycle/depth-64, one namespace), const folding, strict type checker (no implicit
  conversions, literal adaptation, pointer/array/struct rules), struct layout, entry validation for
  `--rt0=halt|kernel`, `check`/`emit-ast` with exit codes 0/1/2, and a deterministic canonical dump.
- DoD gate 5/5; `cargo test -p vlang` = 139 (125 lib + 13 integration + 1 doctest);
  `cargo test --workspace` = 379; clippy clean. Goldens: 10 valid programs (`ok/minimal.vl` is the
  canonical fixture), 39 error fixtures / 37 `.expected`, 2 AST goldens. `Cpu/` and `docs/specs/*`
  untouched; `vasm`/`vdev`/`vrun` unchanged and still green.
- Panel: round 1 (R1 APPROVED; R2/Q1/Q2 CHANGES_REQUESTED) → all blocking findings fixed (lexer
  UTF-8 panic, unrecorded parenthesized-lvalue extension, `\"` in chars, README false gates,
  recursion gap) → round 2 R1/R2/Q1/Q2 APPROVED + fresh confirmation APPROVED.
- **Next:** S4a — backend core. Fresh session, paste the kickoff from
  `docs/sessions/S4a-backend-core.md`.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S1) `run_until` budgets machine steps; `executed` counts fetches only; deep `Clone` snapshots.
- (S2) `vasm`/`vdev` stay `no_std` + `alloc`, zero deps; `.include` only through `IncludeResolver`.
- (S2) `li`/`la` = `LUI`+`ORI` (ORI omitted when low 12 bits are zero) — brief erratum honored;
  layout is a size fixpoint because forward labels decide the `ORI` size.
- (S2) Header: entry = `_start` or base; stack_top = `0xF0000` at base 0 else `base+0x10000`.
- (S2) Runner owns the step loop (timer synced per retired instruction); deadlock = suspended WFI
  with no armed+enabled timer visible to `mie` bit 0; exit codes 0/1/2 per ABI.
- (S2) UART = transcript sink (STATUS `0b01`, CTRL reset `0b11`); timer MTIME = retired instrs /
  `--tick-instrs` **plus a WFI tick offset** (the retired count is never falsified), level IRQ 0,
  both comparator halves re-arm.
- (S2) Corpus case = `<name>.s` + exact `.out` transcript + `.exit` code; 9 cases include timer-IRQ,
  timer-tick/time-base, and trap round-trip.
- (S3) `vlang` is a std library with **no I/O**; roots are `SourceText`, imports go through the
  injected `SourceProvider`, and only the bin reads files.
- (S3) Grammar readings: imports before items; struct definitions require the EBNF's trailing comma;
  array lengths accept a literal or one top-level const; no array literals in v1; parenthesized
  assignment targets rejected (pointer field writes are `p[0].field`); `sizeof`/`alignof` are type
  forms; `IDENT {` is not a struct literal in a condition without parentheses.
- (S3) Types: `char` ≡ `u8`, `bool` is not an integer; no implicit conversions; integer literals
  adapt; casts are int↔int and `u32`↔`*T`; shifts need the same type; indices are `i32`/`u32`;
  aggregates pass by pointer (ABI §2) and cannot be returned by value.
- (S3) Mutability: `let` is immutable, but `*p = v`, `p[i] = v`, `p[i].field = v` are allowed through
  a `let` pointer; params are immutable; return-path and declare-before-use are checked.
- (S3) Entry: at most one `#[entry]` (zero allowed); halt = `main() -> i32|void`, kernel =
  `kmain() -> void`; `#[shader]` accepted (S5 validates); unknown/duplicate attrs rejected.
- (S3) Determinism: BTreeMap/Vec only; dump sorts imports by `(importer,path)` and items by name in
  byte order with a `(name,file)` tiebreak; hash + goldens pin it; diagnostics sorted and
  prefix-asserted.
- (S3) Brief erratum: task 5's "array literals" do not exist in the frozen grammar (rejected with a
  golden); S4a's "li via ADDI" line is likewise stale (LUI+ORI).

## In progress

- Nothing. S3 is closed; S4a has not started.

## Next up (in order)

1. S4a backend core (IR + codegen to `vasm` assembly) → S4b aggregates/exec → S5 GPU/spark.
2. S6a kernel core → S6b syscalls/shell → S7a disk/FS/GPU driver → S7b apps.
3. S8 wasm exhibit → S9 buffer/hardening.

## Blockers

- None.

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev` are too; `vlang`'s library has no I/O and
  file handling lives in its bin (and later `vrun`).
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
