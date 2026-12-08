# `vlang` — V-lang frontend + backend core (S3/S4a)

A strict, fully-diagnostic frontend for **V-lang v1** (`docs/specs/LANGUAGE.md` §2–8): lexer,
parser, import resolution, name resolution, constant evaluation, type checking, struct layout and
entry validation. **S4a adds the backend core**: a linear IR and deterministic vasm codegen for
functions, frames, arguments, locals, globals/constants, strings, scalar expressions, control flow,
casts and builtins. Aggregates, pointers and aggregate copies are S4b.

The crate is host-I/O-free: the library never touches the filesystem. Roots are passed in as
[`SourceText`] and `import` declarations go through the injected [`SourceProvider`]; only the
`vlang` binary reads files. `vrun lang build` does the same for the compiler pipeline and its
`--emit` artifacts.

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
5. **Lower + emit** (S4a) — a checked unit is lowered to one linear IR function per V-lang function
   (expressions become virtual-register ops, statements become labels/jumps), then emitted as vasm
   text. `vlang::backend::compile` returns `Compiled { ir, asm }`; `asm` excludes the runtime
   prelude, which `vrun lang build` prepends (`Language/runtime/rt0-halt.s`).

## Backend core (S4a)

`vlang::backend::compile(unit, checked)` consumes only the parsed unit plus the frontend's `Checked`
tables (`expr_type`, `type_syntax`, layouts, folded constants/statics, entry) — it never re-infers
types. An expression with no recorded type after a clean `check` is reported as an internal error,
not guessed.

| Topic | Rule |
|---|---|
| IR | One linear op list per function over virtual registers; expressions left-to-right; labels + `branch-if-zero` for flow; a stable one-line-per-op dump (`--emit=ir`). |
| Allocation | **Spill-all**: every virtual register owns one 4-byte frame slot; `t0`/`t1` compute, `t2` is the address scratch. No register allocator (a later hardening session may add one). |
| Frame | `ra` at `fp-4`, saved `fp` at `fp-8`, 8 argument scratch slots at `fp-12…fp-40`, vreg *i* at `fp-44-4i`; `frame = 40 + 4·nregs`, multiple of 4; `fp` = caller's `sp`, so stack args 4–7 are at `0(fp)…12(fp)`. Offsets outside the signed 12-bit range (−2048…2047) are materialized (`li t2` + `add`). |
| Calls | ABI §2: evaluate args left-to-right, copy into the scratch slots, load `a0`–`a3`, push args 7→4 (`arg7` first), `call`, caller cleans `4·(n-4)`. `ra` is always saved; `a0` is the result. `extern fn` bodies are never emitted (the symbol comes from assembly). |
| Sub-word values | Canonical 32-bit form in registers/slots: sign-extended for `i8`/`i16`, zero-extended for `u8`/`u16`/`char`, `bool` normalized to 0/1. Arithmetic/shift/bitwise results truncate back to the operand width; stores use `sb`/`sh`; loads use `lb/lbu/lh/lhu`. |
| Logic | Comparisons produce 0/1 (`slt`/`sltu`, `xor` + `slti(u)`); `&&`/`||` short-circuit with labels; `!` is `xori 1`. Equality is sign-agnostic so `null == p` works on either side. |
| Numerics | `div/divu/rem/remu/sll/srl/sra` map directly; division by zero and `i32::MIN / -1` follow ISA §4 / LANGUAGE §5. Shift counts use ISA low-5-bit masking, then the result truncates to the operand width. |
| Casts | Widening integer→integer is the identity (values are already canonical); narrowing re-canonicalizes; `u32`↔`*T` is an identity. |
| Globals | `static`/`static mut` emit as data sorted by name (`.align` + `.byte/.half/.word`), `&global` as `.word symbol`, bool as `.byte 0/1`, struct initializers flattened with `StructLayout` offsets/padding. Loads/stores go through `la` + the width-correct access. |
| Strings | Deduplicated by bytes; labels are assigned on first use (`__vl.str.N`) and the data is emitted sorted by bytes. Identical literals share one address (so pointer equality of identical literals is true). |
| Symbols/labels | Program symbols keep their V-lang names (ABI §2, no mangling). Internal labels contain a dot (`__vl.L<fn>.<n>`, `__vl.L<fn>.ret`, `__vl.str.N`) and therefore cannot collide with V-lang identifiers. |
| Entry | The runtime `_start` calls `main`; `main`'s value returns in `a0` (`void main` → `a0 = 0`). The backend does not emit the runtime and does not require an `#[entry]`; `vrun lang build` requires one for image/IR/asm builds (the `--emit=ast` dump is frontend-only and needs none). `--rt0=kernel` is rejected until S6a. |
| S4b gaps | Indexing, field access, struct literals, `&`/`*`, aggregate params/returns and aggregate copies produce `backend: … is implemented in S4b` diagnostics with the real span — never a panic. |
| Determinism | Functions and statics sorted by name, strings by bytes, `BTreeMap`/`Vec` only. Two compiles of the same unit are byte-identical (`tests/backend_core.rs` pins golden asm + IR and hashes repeated runs). |

`li`/`la` are emitted as vasm pseudos; the assembler expands `li` to `LUI`+`ORI` (the `ORI` is
omitted when the low 12 bits are zero — ADR-0002, ISA §9). The brief's "li via ADDI" line is stale,
as recorded in the S3 handoff.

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
| Aggregates | Allowed as parameters/arguments by the frontend (ABI §2 passes them by pointer); returning one by value is an error. The S4a backend reports aggregate params/returns/locals as S4b. |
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

Session DoD gate (S4a brief, from the repo root):

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s4a && mkdir -p /var/tmp/opencode/s4a" \
  "cargo test -p vlang --test backend_core" \
  "cargo build --workspace" \
  "cargo run -p vrun -- lang build examples/hello.vl -o /var/tmp/opencode/s4a/hello.vbin" \
  "cargo run -p vrun -- run /var/tmp/opencode/s4a/hello.vbin --transcript /var/tmp/opencode/s4a/hello.txt --max-instr 200000" \
  "grep -q 'hello from v-lang' /var/tmp/opencode/s4a/hello.txt"
```

Crate regression commands: `cargo test -p vlang`,
`cargo run -p vlang -- check tests/frontend/ok/minimal.vl`,
`cargo run -p vlang -- emit-ast tests/frontend/ok/minimal.vl`.

## Backend tests (S4a)

`tests/backend_core.rs` compiles programs with the real `analyze` + `backend::compile` pipeline,
assembles them with `vasm` (prepending the halt runtime), boots `vcpu` + `vdev` directly (mirroring
`vrun`'s loader/runner) and asserts the transcript/`HALT` status. It also pins a golden
program-only asm + IR pair (`tests/backend/{core.vl,core.asm,core.ir}`; regenerate via the
`#[ignore]`d updater only when the change is intended) and checks determinism across two independent
runs. `examples/hello.vl` is part of the suite: it must print `hello from v-lang` and exit 0; the
shipped `vrun lang build` → `vrun run` path for the same example is the Session DoD gate in the
Tests section above.
