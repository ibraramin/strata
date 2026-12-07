# Language/ — toolchain

Two crates plus runtime assembly:

| Path | Package | Role |
|---|---|---|
| `vasm/` | `vasm` | two-pass assembler, disassembler, `.vbin` encode/decode (S2) |
| `vlang/` | `vlang` | V-lang frontend (S3), backend core (S4a), aggregates + exec suite (S4b), spark target (S5) |
| `runtime/` | — | `rt0-halt.s`, `rt0-kernel.s`, `mem.s` primitives (allowed assembly) |

- Contracts: `docs/specs/ISA.md` §9 (assembly syntax), `docs/specs/ABI.md` (image + CLI),
  `docs/specs/LANGUAGE.md` (language + spark).
- Host-I/O-free libraries; all file handling is in `vrun`.
- Determinism: stable symbol ordering, byte-identical output for identical inputs (tested).
- Test gates: `cargo test -p vasm`, `cargo test -p vlang`, `cargo test -p vlang --test exec`,
  `cargo test -p vlang --test spark`.

Rules: the grammar and type rules are frozen v1; extensions need an ADR.
