# `vlang` — V-lang compiler (S3/S4a/S4b)

A strict, fully-diagnostic frontend for **V-lang v1** (`docs/specs/LANGUAGE.md` §2–8): lexer,
parser, import resolution, name resolution, constant evaluation, type checking, struct layout and
entry validation. **S4a adds the backend core**: a linear IR and deterministic vasm codegen for
functions, frames, arguments, locals, globals/constants, strings, scalar expressions, control flow,
casts and builtins. **S4b completes the language surface**: arrays, structs, pointers, address
computation, copy-on-assign, aggregate parameters by pointer and the `__memcpy` runtime primitive.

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
5. **Lower + emit** (S4a/S4b) — a checked unit is lowered to one linear IR function per V-lang
   function (expressions become virtual-register ops, statements become labels/jumps), then emitted
   as vasm text. Aggregate values live in frame allocations or in the memory a pointer designates;
   copies call `__memcpy`. `vlang::backend::compile` returns `Compiled { ir, asm }`; `asm` excludes
   the runtime prelude, which `vrun lang build` prepends (`Language/runtime/rt0-halt.s` +
   `Language/runtime/mem.s`).

## Backend core (S4a) + aggregates (S4b)

`vlang::backend::compile(unit, checked)` consumes only the parsed unit plus the frontend's `Checked`
tables (`expr_type`, `type_syntax`, layouts, folded constants/statics, entry) — it never re-infers
types. An expression with no recorded type after a clean `check` is reported as an internal error,
not guessed.

| Topic | Rule |
|---|---|
| IR | One linear op list per function over virtual registers; expressions left-to-right; labels + `branch-if-zero` for flow; a stable one-line-per-op dump (`--emit=ir`). |
| Allocation | **Hybrid (temp-only linear scan, two-class)**: a post-IR pass (`backend::regalloc`, at the `compile` seam; IR unchanged) assigns single-definition fresh temporaries by liveness interval (basic blocks over `Label`/`Jump`/`BranchIfZero`/`Ret`; scan order = `(interval start, vreg)`, lowest free register first). An interval spanning a `Call`/`Syscall`/`MemCopy` barrier (except the interval defined by that op's own result) takes callee-saved `s0`–`s5` (s-only: it spills rather than taking a caller-saved register the barrier would clobber); a non-crossing interval takes caller-saved `t3`–`t13` first and overflows into `s0`–`s5` only under pressure. Pinned to spill slots regardless: multi-definition vregs (incl. reassigned scalar bindings) and any `addr.slot` target (address-taken: pointer writes bypass the vreg); linear-scan pressure spills fall back to slots too. Allocated operands move `phys → t0/t1`, results canonicalise in the working register then move `→ phys`; `t0`–`t2` stay the scratch protocol and `a*`/`sn`/`t14` are never assigned. Aggregate locals/temporaries keep aligned allocations **below** the spill and saved-`s` slots (`addr.local`). |
| Frame | `ra` at `fp-4`, saved `fp` at `fp-8`, 8 argument scratch slots at `fp-12…fp-40`, spill slot *i* (pinned/spilled vregs only, compacted in vreg order) at `fp-44-4i`, then one slot per assigned callee-saved register (ascending `s0`…, saved in the prologue / restored on the return epilogue; only functions actually assigned `s` registers pay these), then aggregate allocations aligned downward; `frame = 40 + 4·n_spilled + 4·n_saved_s + aggregate bytes`, multiple of 4; `fp` = caller's `sp`, so stack args 4–7 are at `0(fp)…12(fp)`. Offsets outside the signed 12-bit range (−2048…2047) are materialized (`li t2` + `add`). |
| Calls | ABI §2: evaluate args left-to-right, copy into the scratch slots, load `a0`–`a3`, push args 7→4 (`arg7` first), `call`, caller cleans `4·(n-4)`. `ra` is always saved; `a0` is the result. `extern fn` bodies are never emitted (the symbol comes from assembly). |
| Sub-word values | Canonical 32-bit form in registers/slots: sign-extended for `i8`/`i16`, zero-extended for `u8`/`u16`/`char`, `bool` normalized to 0/1. Arithmetic/shift/bitwise results truncate back to the operand width; stores use `sb`/`sh`; loads use `lb/lbu/lh/lhu`. |
| Logic | Comparisons produce 0/1 (`slt`/`sltu`, `xor` + `slti(u)`); `&&`/`||` short-circuit with labels; `!` is `xori 1`. Equality is sign-agnostic so `null == p` works on either side. |
| Numerics | `div/divu/rem/remu/sll/srl/sra` map directly; division by zero and `i32::MIN / -1` follow ISA §4 / LANGUAGE §5. Shift counts use ISA low-5-bit masking, then the result truncates to the operand width. |
| Casts | Widening integer→integer is the identity (values are already canonical); narrowing re-canonicalizes; `u32`↔`*T` is an identity. |
| Globals | `static`/`static mut` emit as data sorted by name (`.align` + `.byte/.half/.word`), `&global` as `.word symbol`, bool as `.byte 0/1`, struct initializers flattened with `StructLayout` offsets/padding. Loads/stores go through `la` + the width-correct access. |
| Aggregates | Structs/arrays live in memory, never in a register. Struct literals are written field by field in source order (aggregate fields copied with `__memcpy`); locals are initialised directly in their allocation or by copy; assignment/initialisation use `Op::MemCopy` → `call __memcpy` (LANGUAGE §5 memcpy semantics). |
| Pointers | `&x` exposes the binding's storage (a scalar's typed slot or an aggregate allocation); `*p`, `p[i]` and field chains compute addresses (`+ i·sizeof(T)`, `+ field offset`) with typed loads/stores. `*p = v`, `p[i] = v`, `p[i].field = v` lower to stores; `u32 ↔ *T` casts are identities. |
| Aggregate ABI | Parameters/arguments are pointers to caller-owned storage (ABI §2); `Op::Arg` stores the incoming pointer verbatim. Returning an aggregate by value is a frontend error and a clean backend diagnostic. |
| Assignment order | `=` resolves the right-hand side before the target address (aggregate copies then run `__memcpy` after both addresses are resolved); compound assignments resolve the target storage once, read it, then evaluate the right-hand side and write. (LANGUAGE §5 fixes operand order but not target-vs-value order; pinned by `compound_assignment_evaluates_the_target_once`.) |
| Memory accesses | Every load is typed (`lb/lbu/lh/lhu/lw`) and canonicalised; every store is typed (`sb/sh/sw`). Local scalar reads re-canonicalise their value, so a narrow pointer write cannot leave a non-canonical value (this is the only S4a golden delta: one `sltu` on the golden's bool read). |
| Runtime symbols | Codegen emits `__memcpy` calls for aggregate copies; `Language/runtime/mem.s` also provides `__memset`, `__strlen`, `__streq` (ABI documented in `Language/runtime/README.md`; callable from V-lang via `extern fn`). |
| Strings | Deduplicated by bytes; labels are assigned on first use (`__vl.str.N`) and the data is emitted sorted by bytes. Identical literals share one address (so pointer equality of identical literals is true). |
| Symbols/labels | Program symbols keep their V-lang names (ABI §2, no mangling). Internal labels contain a dot (`__vl.L<fn>.<n>`, `__vl.L<fn>.ret`, `__vl.str.N`) and therefore cannot collide with V-lang identifiers. |
| Entry | The runtime `_start` calls `main`; `main`'s value returns in `a0` (`void main` → `a0 = 0`). The backend does not emit the runtime and does not require an `#[entry]`; `vrun lang build` requires one for image/IR/asm builds (the `--emit=ast` dump is frontend-only and needs none). `--rt0=kernel` selects the kernel entry rules: `#[entry] fn kmain() -> void`, composed with `rt0-kernel.s` + `OS/boot/trap.s` + `mem.s` (S6a). |
| v1 gaps | Aggregate return-by-value and aggregate casts are clean span-cited backend diagnostics (the frontend already rejects both). Constant aggregates (`const P: Point = Point { … }` used at run time) are not materialised by codegen yet — copy through a `static` instead. There are no user-reachable panics: unsupported constructs are span-cited diagnostics, and internal codegen invariants fail fast rather than writing to a wrong address. |
| Determinism | Functions and statics sorted by name, strings by bytes, `BTreeMap`/`BTreeSet`/`Vec` only. Two compiles of the same unit are byte-identical (`tests/backend_core.rs` pins golden asm + IR and hashes repeated runs). |

`li`/`la` are emitted as vasm pseudos; the assembler expands `li` to `LUI`+`ORI` (the `ORI` is
omitted when the low 12 bits are zero — ADR-0002, ISA §9). The brief's "li via ADDI" line is stale,
as recorded in the S3 handoff.

## spark target

`vrun lang build shader.vl --target=spark -o prog.spark` compiles one function
`fn shade(x: i32, y: i32, u0: i32, u1: i32, u2: i32, u3: i32) -> u32` to the spark fragment VM
(`LANGUAGE.md` §9). The library entry point is `vlang::spark::compile(&unit)` (parse with
`vlang::load`); `Program::words()` is the instruction list and `Program::to_bytes()` emits it as
**little-endian** 32-bit words (`4 * len` bytes). `vlang::spark::disassemble` renders a stable
one-line-per-word listing.

- **Restrictions:** exactly one source file and one `shade` function — no imports, `const`,
  `static`, `struct` or other functions. The body allows `let`/`var` declarations, `return expr;`
  and spark-builtin expression statements; expressions are integer literals, names, unary `-`,
  `+ - * /`, identity casts between `i32`/`u32`, and `sin cos sqrt min max abs floor frac clamp01`.
  Comparisons, `&& || !`, bitwise ops, shifts, pointers, indexing, fields, struct literals,
  `sizeof`/`alignof`, `syscall`, MMIO and **all assignment statements** are rejected with a span.
  `pack(r,g,b)` is only legal as the returned expression: its arguments land in `r28,r29,r30`, then
  `PACK r31` and `HALT` close the program.
- **Fixed point / literals:** every value is 16.16; a source literal `n` means `n * 65536`.
  `MOVI` encodes `sext11(imm) << 10`, i.e. multiples of 1/64, so a literal must satisfy
  `n * 64 ∈ [-1024, 1023]` (integers `-16..=15`). Larger values must be passed through a uniform.
- **Registers:** `x→r0`, `y→r1`, `u0–u3→r4–r7` (`r2/r3` are the GPU's `w`/`h`, written by the
  GPU), the general pool `r8–r27`, `pack` inputs `r28/r29/r30`, pixel output `r31`. Each local keeps
  one register for the whole function and temporaries use the same pool; exceeding it is a compile
  error (`out of spark registers`), never a panic.
- **Limitations:** `u32` uses the same signed spark instructions as `i32`, so `u32` division is
  bit-identical to `i32` division except for values `>= 2^31`; v1 does not distinguish the two at
  runtime. Program budget: 1024 instructions (4 KiB).
- **`--emit=ast`** dumps the parsed tree of any file and exits 0 without running the spark checker
  (the dump is frontend-only, exactly like the CPU path); `--emit=asm|ir` lower and therefore
  enforce §9.1.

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
| Aggregates | Structs/arrays are values with `memcpy` assignment and identity for parameter passing; they travel **by pointer** per ABI §2 (caller-owned storage) and returning one by value is an error. Codegen keeps them in memory: locals are frame allocations, parameters are pointers, and every copy calls `__memcpy`. |
| Array seeds | Because the grammar has no array literal, a local array is initialised by copying an array value or dereferencing a `*[T; N]` (the exec tests seed from zeroed RAM); the exec fixtures pin this documented v1 idiom. |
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

Session DoD gate (S4b brief, from the repo root):

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s4b && mkdir -p /var/tmp/opencode/s4b" \
  "cargo test -p vlang --test exec" \
  "cargo run -p vrun -- lang build examples/fib.vl -o /var/tmp/opencode/s4b/fib.vbin" \
  "cargo run -p vrun -- run /var/tmp/opencode/s4b/fib.vbin --transcript /var/tmp/opencode/s4b/fib.txt --max-instr 2000000" \
  "grep -q 'fib(10) = 55' /var/tmp/opencode/s4b/fib.txt" \
  "cargo run -p vrun -- lang build tests/exec/base_slot.vl --base 0x00150000 -o /var/tmp/opencode/s4b/slot.vbin" \
  "cargo run -p vrun -- run /var/tmp/opencode/s4b/slot.vbin --transcript /var/tmp/opencode/s4b/slot.txt --max-instr 200000" \
  "grep -q 'slot base ok' /var/tmp/opencode/s4b/slot.txt" \
  "cargo build --workspace"
```

Crate regression commands: `cargo test -p vlang`,
`cargo run -p vlang -- check tests/frontend/ok/minimal.vl`,
`cargo run -p vlang -- emit-ast tests/frontend/ok/minimal.vl`.

## Backend tests (S4a/S4b)

`tests/backend_core.rs` compiles programs with the real `analyze` + `backend::compile` pipeline,
assembles them with `vasm` (prepending `rt0-halt.s` + `mem.s`), boots `vcpu` + `vdev` directly
(mirroring `vrun`'s loader/runner) and asserts the transcript/`HALT` status. It pins a golden
program-only asm + IR pair (`tests/backend/{core.vl,core.asm,core.ir}`; regenerate via the
`#[ignore]`d updater only when the change is intended) and checks determinism across two independent
runs. `examples/hello.vl` is part of the suite: it must print `hello from v-lang` and exit 0.

`tests/exec.rs` is the S4b execution suite. It discovers the data programs in `tests/exec/` (repo
root, `<name>.vl` + exact `<name>.out` transcript + `<name>.exit` status — the S2 corpus
convention), compiles each through the real pipeline, assembles `rt0-halt.s` + `mem.s` + program,
boots `vcpu` + `vdev` directly (the `vrun` timer sync is not exercised: no fixture reads time or enables interrupts), and asserts transcript and status. `tests/exec/base_slot.vl`
is built at the app slot base `0x0015_0000` to pin `--base` biasing for aggregate addresses;
`examples/fib.vl` must print `fib(10) = 55\nrec(10) = 55\n`; a determinism test recompiles
`struct_copy.vl` and compares IR, asm and an FNV-1a hash. 23 fixtures cover arithmetic edges,
control flow, recursion, >4 arguments, globals, strings, arrays, array/struct parameters, struct
literals and copies, pointers/`p[i]`, pointer casts, sub-word accesses, bools, `sizeof`/`alignof`,
nested arrays, large copies, linked nodes, static structs, runtime `__memset`/`__memcpy` ABIs
(including the word fast path's unaligned/mixed-offset and neighbour-sentinel cases), aggregate stack arguments
forwarded between aggregate parameters, and array-typed struct fields (index/copy/address).
