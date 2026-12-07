# `vlang` — V-lang frontend (S3)

A strict, fully-diagnostic frontend for **V-lang v1** (`docs/specs/LANGUAGE.md` §2–8): lexer,
parser, import resolution, name resolution, constant evaluation, type checking, struct layout and
entry validation. **No IR, no codegen** — the backend is S4.

The crate is host-I/O-free: the library never touches the filesystem. Roots are passed in as
[`SourceText`] and `import` declarations go through the injected [`SourceProvider`]; only the
`vlang` binary reads files.

## CLI

```
vlang check [--rt0=halt|kernel] <file.vl>...
vlang emit-ast <file.vl>
```

- Exit codes: `0` clean, `1` compile diagnostics, `2` CLI usage. Diagnostics go to **stderr** and
  render as `path:line:col: error: message` (1-based; columns count bytes).
- `emit-ast` prints a canonical, deterministic dump: files in depth-first load order, imports
  sorted by `(importer, path)`, top-level items sorted by name in byte order with a `(name, file)`
  tiebreak. The dump is a pure function of the
  parsed unit, so two runs are byte-identical (`tests/frontend.rs` hashes them and pins one golden).
- `--rt0` selects the entry contract: `halt` (default) expects `#[entry] fn main() -> i32 | void`;
  `kernel` expects `#[entry] fn kmain() -> void` (LANGUAGE.md §7).

## Library

```rust
use vlang::{analyze, sema::Options, SourceProvider, SourceText};

let root = SourceText::new("main.vl", "fn main() -> i32 { return 0; }");
let out = analyze(vec![root], &mut provider, &Options::default());
for diagnostic in &out.diagnostics {
    eprintln!("{}", out.sources.render(diagnostic));
}
```

`analyze` returns the loaded `Sources` (needed to render spans), the parsed `TranslationUnit`, the
sorted diagnostics and a `sema::Checked` with every struct layout, folded constant/static value and
the entry name.

## Pipeline

1. **Load** — depth-first over `import "…";` in source order, deduplicated by canonical key, cycle
   and depth (64) checked. Sibling files share one global namespace; duplicates are reported with a
   note pointing at the first declaration.
2. **Lex** — byte spans, all v1 literals/escapes/comments. Integer literals carry a `u64`; char
   literals are one byte; strings are raw bytes. Non-ASCII source is only legal inside string
   literals; digit separators and uppercase base prefixes are rejected.
3. **Parse** — the frozen EBNF, recursive descent with precedence climbing. Struct literals are
   disabled at the top level of `if`/`while`/`for` conditions (dangling-brace rule; parentheses
   re-enable them). Recovery reports one error per statement/item and resynchronizes, so one syntax
   error does not cascade.
4. **Check** — symbols → types → layout → const/static folding → bodies → entry validation, all
   order-independent with cycle detection. Poison types stop cascades.

## Interpretations (spec silent or ambiguous — recorded per the brief)

These are the v1 readings this implementation enforces. Every behavioural rule is pinned by a
test or golden; the last rows are consequences/limitations of the frozen contract rather than new
rules.

| Topic | Rule |
|---|---|
| Array length | Integer literal **or** a top-level `const` name (`§5` grants consts in array sizes; the EBNF only spells `INT`). Nothing else. |
| Array literals | **Do not exist** in the v1 grammar. Arrays are initialized by copying an array value or by dereferencing a `*[T; N]`; they are read-only unless reached through a pointer. |
| Struct definition | Literal EBNF reading: **every field, including the last, is followed by `,`**. `struct S { }` parses; the checker rejects empty structs. |
| Struct literal | Comma-separated fields, no trailing comma; every field exactly once, in any order. |
| `char` | Alias of `u8` (`Type::equivalent`), so char arithmetic/casts behave as `u8`; `bool` is never an integer. |
| `HALT(status)` | `status: i32` (the default integer type, matching `main`'s return value). |
| Reserved names | Primitive type names, all builtins, plus `_start` (the assembly runtime symbol; one namespace per ABI §2). |
| `*void` | Rejected; use `*u8`. |
| Empty structs | Rejected (a zero-sized aggregate breaks address semantics). |
| Field access | No auto-deref: `p.x` on `*S` is an error; read `(*p).x` (a field write through a pointer is `p[0].field`). |
| Aggregates | Allowed as parameters/arguments (ABI §2 passes them by pointer); returning one by value is an error. |
| Pointer comparisons | `==`/`!=` only (same pointer type or `null`); relational operators are rejected. |
| Shifts | Both operands must have the same integer type. |
| Indexing | Index must be `i32` or `u32`; array or pointer base only; no bounds checks. |
| Casts | Integer↔integer and `u32`↔`*T` only (no `bool`, no pointer↔pointer, no aggregates/void). |
| Parenthesized lvalues | Rejected: §4 derives only `IDENT` chains and `*unary`, so `(x) = 1` and `(*p).x = 1` are not assignment targets. Field writes through a pointer use `p[0].field`; `(*p).x` is fine as a read. |
| `\"` escape | String-only: strings accept `\"`, character literals accept only `\n \t \r \\ \' \0 \xNN`. |
| `bool` comparisons | Equality/relational on `bool` are rejected (§5's comparison rule is read as integer/pointer only); use `&&`/`||`/`!`. |
| Global arrays | The frozen grammar has no array literal and `static` initializers must be constant, so `static`/`const` arrays cannot be initialized in v1; arrays are populated through `*[T; N]` pointers. |
| `emit-ast` scope | Runs the halt-mode frontend and prints nothing when there are errors; a kernel-only program is `check --rt0=kernel`-only. |
| Mutability | `let` bindings are immutable. Field/element assignment requires a mutable root binding. Deref-assignment `*p = v`, `p[i] = v` and `p[i].field = v` through a `*T` binding are allowed even when the binding is `let` (§5 explicitly allows deref-assignment). |
| Params | Immutable bindings (no `mut` on parameters in v1); pointee mutation through a pointer parameter is allowed. |
| `sizeof`/`alignof` | Grammar-level forms over a type; `u32` constants. `sizeof(expr)` is a type parse, not an expression. |
| Initializers | `const`/`static` must be constant expressions (literals, string literals, `&static`, const refs, `sizeof`/`alignof`, struct literals of those, folded arithmetic). Address-of a `const` is an error; `&array` decays to `*T`. |
| Definite init | Every `let`/`var` has an initializer by grammar; use-before-declaration is enforced and a name is not in scope in its own initializer. |
| Entry | At most one `#[entry]`; zero is allowed. Name/params/return are validated against `--rt0`; `extern` entries are rejected. |
| Attributes | Only `#[entry]` and `#[shader]` are known. `#[shader]` is accepted here and validated by S5; unknown/duplicate attributes are errors. |
| Diagnostics | Sorted by `(file, offset, severity, message)`; every error has a span; columns are byte offsets in the line. |
| Warnings | v1 defines none yet; the severity plumbing (`warning:` + exit 0) exists. |

## Tests

```
cargo test -p vlang
```

- Unit tests live next to the code (lexer, parser, sema) and assert message prefixes and spans.
- `tests/frontend.rs` runs the golden suite:
  - `tests/frontend/ok/**/*.vl` — must check clean; includes the canonical `ok/minimal.vl`.
  - `tests/frontend/err/<name>.vl` + `.expected` — one line per rendered diagnostic (prefix match),
    including `  note:` lines. Helpers without `.expected` are not roots.
  - `tests/frontend/ast/{minimal,imports}.ast` — single- and multi-file `emit-ast` goldens;
    determinism is also hash-checked.
  - Layout/const assertions and CLI behaviour (`check`, `emit-ast`, exit codes 0/1/2).

DoD gate:

```
scripts/gates/task-gate.sh \
  "cargo test -p vlang" \
  "cargo run -p vlang -- check tests/frontend/ok/minimal.vl" \
  "cargo run -p vlang -- emit-ast tests/frontend/ok/minimal.vl"
```
