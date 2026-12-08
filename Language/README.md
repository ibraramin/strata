# Language/ — toolchain

Two crates plus runtime assembly:

| Path | Package | Role |
|---|---|---|
| `vasm/` | `vasm` | two-pass assembler, disassembler, `.vbin` encode/decode (S2) |
| `vlang/` | `vlang` | V-lang frontend — lexer, parser, imports, sema, layout, entry, `check`/`emit-ast` (S3); backend — IR + vasm codegen for the scalar core (S4a) and aggregates/pointers/copy-on-assign (S4b); spark target (S5) |
| `runtime/` | — | `rt0-halt.s` (S4a); `mem.s` memory/string primitives (S4b); `rt0-kernel.s` planned (S6a) |

- Contracts: `docs/specs/ISA.md` §9 (assembly syntax), `docs/specs/ABI.md` (image + CLI),
  `docs/specs/LANGUAGE.md` (language + spark).
- Host-I/O-free libraries: `vasm`/`vdev` are `no_std`; `vlang`'s library takes already-loaded
  sources plus a `SourceProvider` for imports, so it never touches the filesystem. All file
  handling lives in `vrun` and the small `vlang` binary.
- Determinism: stable symbol ordering, byte-identical output for identical inputs (tested; the
  `emit-ast` dump is hash-compared across runs).
- Test gates today: `cargo test -p vasm`, `cargo test -p vlang` (unit tests + the
  `tests/frontend.rs` golden suite: `tests/frontend/ok/**`, `err/*.expected`, the AST goldens and
  CLI exit codes), `cargo test -p vlang --test backend_core` (backend goldens + execution) and
  `cargo test -p vlang --test exec` (S4b: 22 data programs under `tests/exec/`, exact
  transcript/exit-status comparisons, plus `examples/fib.vl`). Planned: `cargo test -p vlang
  --test spark` (S5).

Rules: the grammar and type rules are frozen v1; extensions need an ADR.
