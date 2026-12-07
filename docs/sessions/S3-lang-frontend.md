# S3 — V-lang frontend (`vlang`)

## Goal

A strict, fully-diagnostic frontend for the frozen language v1: lexer, parser, imports, name
resolution, constant evaluation, type checking, struct layout, entry validation. No codegen.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/LANGUAGE.md` §2–8 (lexical, grammar incl. `sizeof`/`alignof` and `lvalue`, types,
   builtins, diagnostics)
3. `docs/specs/ABI.md` §2 (calling convention/aggregate rules influence the checker)
4. This brief.

## Inputs / contracts

LANGUAGE.md v1 is frozen. The grammar is the contract: do not extend syntax. Where the spec is
silent, choose the most restrictive rule and record it in the handoff.

## Tasks

1. `Language/vlang/` package `vlang` (lib + `vlang` bin), workspace member. Frontend only.
2. Lexer with byte spans, all literals/escapes/comments/keywords; precise `line:col` spans.
3. Parser per EBNF in LANGUAGE.md §4 producing a stable AST; struct literals; `sizeof(T)`/
   `alignof(T)` special forms; attributes (`#[entry]`, `#[shader]` accepted, validated later);
   recovery so one syntax error doesn't cascade into dozens.
4. Import resolution: depth-first, dedupe by canonical path, cycle detection with a clear error;
   single global namespace; duplicate symbol errors with both locations.
5. Sema: reserved-name checks, const evaluation (integer/char/bool/string/array/struct literals,
   `sizeof`/`alignof`, arithmetic folding), name resolution, mutability checks (`let` reassignment;
   deref-assign through an immutable pointer binding is allowed — document), definite-initialization,
   return-path analysis, entry validation, `extern`/`#[entry]` rules.
6. Type checker: strict no-implicit-conversion rules (LANGUAGE.md §5), integer literal fitting,
   pointer rules (no arithmetic, `p[i]`, `null` comparisons), arrays/struct layout computation,
   builtin signatures (`syscall`, `mmio_*`, `sizeof`, `alignof`, `unreachable`, `HALT`),
   diagnostics with spans and stable wording (assert stable prefixes in goldens, not prose).
7. CLI: `vlang check <files...>` (exit 0/1), `vlang emit-ast <file>` (sorted, deterministic).
8. Golden tests: `tests/frontend/ok/*.vl` (accept, including `minimal.vl`), `tests/frontend/err/*.vl`
   + `.expected` diagnostics, import-cycle, duplicate-symbol, const-eval, layout. Keep the
   canonical fixtures at `tests/frontend/ok/minimal.vl` (used by the gate).
9. `Language/README.md` + `Language/vlang/README.md`.

## Out of scope

IR, codegen, assembler changes, spark target, vrun integration, runtime asm.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "cargo test -p vlang" \
  "cargo run -p vlang -- check tests/frontend/ok/minimal.vl" \
  "cargo run -p vlang -- emit-ast tests/frontend/ok/minimal.vl"
```

Expected: all exit 0; the golden error suite asserts diagnostics; AST dump is stable across runs
(hash compared in a test).

## Evidence / handoff

- Rows: each grammar production → parser test; each type rule → checker test; each diagnostic class
  → golden file; determinism → repeated-dump hash test.
- Commit `S3: V-lang frontend + golden diagnostics`. EOL ritual + panel:
  R1 = parser/type-checker correctness; R2 = diagnostics spans/determinism/imports; Q1 = scope
  (no codegen sneaked in); Q2 = DoD/evidence.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S3-lang-frontend.md.
> Contract: docs/specs/LANGUAGE.md v1. Implement the frontend + goldens only; no codegen. Run the
> gate, panel, state/handoff, commit.
