# V-lang v1 (FROZEN)

Status: **frozen v1 (S0)** — grammar-level and semantic contract. The compiler is Rust
(`Language/vlang`). Frontend in S3, backend in S4, shader target in S5.

## 1. Goals / non-goals

- A strict, C-like systems language for writing an OS and its apps on a 32-bit machine.
- Freestanding: no libc, no floats, no runtime beyond `Language/runtime/` assembly primitives.
- Deterministic compilation: same inputs → byte-identical assembly.
- **Not in v1:** generics, traits, closures, floats, strings as a type, dynamic allocation syntax,
  modules/namespaces, macros, borrow checking, self-hosting, operator overloading, exceptions,
  variadics, struct returns by value, function pointers (future ADR), inline assembly.

## 2. Translation unit & imports

`vlang build main.vl` compiles `main.vl` plus all files reached by `import "path";` declarations
at the top of a file. Imports are textual in effect (deduplicated by canonical path, depth-first);
all top-level symbols live in one global namespace. No namespaces, no visibility modifiers.
Duplicate top-level names = error.

## 3. Lexical

- Identifiers: `[A-Za-z_][A-Za-z0-9_]*`. Keywords: `as break const continue else extern false fn for
  if import let null return static struct true var void while`.
- Integer literals: decimal `123`, hex `0x7F`, binary `0b1010`; no underscores in v1.
- Char literals: `'A'` with escapes `\n \t \r \\ \' \0 \xNN`; type `char` (u8).
- String literals: `"..."` same escapes; type `*u8`, NUL-terminated, stored read-only. Adjacent
  string literals are not concatenated.
- Comments: `//` line, `/* ... */` block (not nested).
- Whitespace-insensitive; statements end with `;`; blocks use `{ }`.

## 4. Grammar (EBNF, v1)

```
program      = { import } { item } ;
import       = 'import' string ';' ;
item         = ('const' IDENT ':' type '=' expr ';')
             | ('static' ['mut'] IDENT ':' type '=' expr ';')
             | structdef | fn ;

structdef    = 'struct' IDENT '{' { IDENT ':' type ',' } '}' ;
fn           = { attr } ['extern'] 'fn' IDENT '(' [ params ] ')' ['->' type]
               ( ';' | block ) ;
attr         = '#[' IDENT ']' ;
params       = param { ',' param } ;
param        = IDENT ':' type ;

type         = 'i8' | 'u8' | 'i16' | 'u16' | 'i32' | 'u32' | 'bool' | 'char' | 'void'
             | '*' type | '[' type ';' INT ] | IDENT ;

block        = '{' { stmt } '}' ;
stmt         = block
             | 'let' IDENT ':' type '=' expr ';'
             | 'var' IDENT ':' type '=' expr ';'
             | 'if' expr block ['else' ( block | ifstmt )]
             | 'while' expr block
             | 'for' IDENT 'in' expr '..' expr block
             | 'break' ';' | 'continue' ';'
             | 'return' [ expr ] ';'
             | lvalue assignop expr ';'
             | expr ';' ;

assignop     = '=' | '+=' | '-=' | '*=' | '/=' | '%=' | '&=' | '|=' | '^=' | '<<=' | '>>=' ;

expr         = logic_or ;
logic_or     = logic_and { '||' logic_and } ;
logic_and    = bit_or  { '&&' bit_or } ;
bit_or       = bit_xor { '|' bit_xor } ;
bit_xor      = bit_and { '^' bit_and } ;
bit_and      = equality { '&' equality } ;
equality     = relational { ('==' | '!=') relational } ;
relational   = shift { ('<' | '<=' | '>' | '>=') shift } ;
shift        = additive { ('<<' | '>>') additive } ;
additive     = multiplicative { ('+' | '-') multiplicative } ;
multiplicative = unary { ('*' | '/' | '%') unary } ;
unary        = ('-' | '!' | '~' | '&' | '*') unary | postfix ;
postfix      = primary { '(' [ args ] ')' | '[' expr ']' | '.' IDENT | 'as' type } ;
primary      = INT | CHAR | STRING | 'true' | 'false' | 'null'
             | IDENT | structlit | '(' expr ')' ;
structlit    = IDENT '{' [ IDENT ':' expr { ',' IDENT ':' expr } ] '}' ;
args         = expr { ',' expr } ;
```

Notes: `if` is a statement only (no if-expressions). Struct literals require every field, in any
order. Calls/indexing/member/`as` are postfix and left-associative. Assignment is right-assoc
statement level. `for i in a..b`: `i` is an immutable copy; `a..b` is half-open; both bounds typed
`i32` or `u32` and must match. `break`/`continue` only inside loops.

## 5. Types & semantics

| Type | Size | Align | Notes |
|---|---|---|---|
| `i8/u8` | 1 | 1 | `char` is an alias of `u8`; `bool` is 1 byte (0/1) |
| `i16/u16` | 2 | 2 | |
| `i32/u32` | 4 | 4 | default integer type |
| `*T` | 4 | 4 | raw pointer, unchecked |
| `[T; N]` | N·sizeof(T) | align(T) | fixed array, unchecked indexing |
| `struct S` | fields packed with natural alignment; total rounded to max field alignment (≤4) | | |
| `void` | — | — | return type only |

- **No implicit numeric conversions.** Operands of binary arithmetic/comparison must have the same
  type; integer literals adapt to the expected type (error if out of range). Mixed-type arithmetic
  is an error; use `as`. Casting `u32 <-> *T`, and narrowing/widening integer casts, are allowed
  with `as`; casts truncate/zero-extend as expected (signed → wider sign-extends).
- **Arithmetic:** all operations at the operand type; i32/u32 wrap (two's complement). Division by
  zero returns `0xFFFF_FFFF` (signed) / `0xFFFF_FFFF` (unsigned); `%` by zero returns the dividend
  (mirrors ISA semantics for determinism). `i32::MIN / -1` wraps to `i32::MIN`.
- **bool:** `true` = 1, `false` = 0. `if/while/for` conditions require `bool` (no int truthiness).
  Logical `&&`/`||` short-circuit and yield `bool`; `!` requires bool.
- **Pointers:** `&x` takes an address, `*p` dereferences; deref-assignment allowed (`*p = v;`).
  `p[i]` = `*(p + i·sizeof(T))` logical indexing with **no bounds check**. `null` is the zero
  pointer; comparing pointers to `null` allowed; pointer equality allowed. No pointer arithmetic
  operators (`p + 1` is an error); cast to `u32` and use `p[i]` / explicit arithmetic instead.
- **Arrays:** local/global/struct fields; indexing unchecked; `&arr` decays to `*T`; assignment
  copies the whole array (memcpy semantics).
- **Structs:** assignment copies (memcpy); fields accessed with `.`; no methods. Aggregates are
  passed by pointer (ABI §2). Struct return by value is an error.
- **Strings:** `"..."` is `*u8` to read-only bytes with a trailing NUL. No string type, no
  concatenation operator; use `libv` helpers (`strlen`, `streq`, `print`).
- **Locals:** `let` immutable (must be initialized), `var` mutable. Use-before-init is an error.
  Shadowing in an inner block is allowed. Globals: `static mut` mutable, `static` immutable;
  initializers must be constant expressions (literals, `&global`, string literals, struct
  literals of such values).
- **const:** top-level only, constant-folded; usable in array sizes and case-free contexts.
- **Functions:** max 8 parameters; `-> T` omitted means `void`; recursion allowed; a non-void
  function must return on all paths (checked). `#[entry]` marks the program entry (at most one per
  image). `extern fn` has no body and binds to an assembly symbol.
- **Evaluation order:** operands evaluate left-to-right; short-circuit preserved. Program behavior
  is deterministic.

## 6. Builtins (reserved identifiers)

| Builtin | Type | Semantics |
|---|---|---|
| `syscall(n, a0, a1, a2, a3)` | `(u32,i32,i32,i32,i32) -> i32` | ECALL with `sn = n` |
| `mmio_read8/16/32(addr)` | `(u32) -> i8/u16/u32` (8→`u8`) | volatile read at physical address |
| `mmio_write8/16/32(addr, v)` | `(u32, v) -> void` | volatile write at physical address |
| `sizeof(T)` | `-> u32` | size of a type name (special form, not a function) |
| `alignof(T)` | `-> u32` | alignment of a type name (special form) |
| `unreachable()` | `-> void` | emits `EBREAK`; run aborts |
| `HALT(status)` | `-> void` | emits the `HALT` instruction (tests/runtime only) |

`mmio_*` and `syscall` compile to plain loads/stores/ECALL; no inline asm.

## 7. Program entry & runtime

- With `--rt0=halt` (default): `_start` → `main` (marked `#[entry]`, signature `fn main() -> i32`
  or `-> void`); then `HALT` with `main`'s value (void = 0). Used by tests and apps.
- With `--rt0=kernel`: `_start` → `kmain` (`#[entry] fn kmain() -> void`); HALT 1 if it returns.
- Compiler emits one `.s` unit; `vrun` prepends the runtime asm and assembles to `.vbin`
  (ABI §4).

## 8. Diagnostics & determinism

- Errors: `path:line:col: error: message`, exit code 1. Warnings: same shape with `warning:`,
  exit 0. Every error has a span; no cascading duplicate errors for one root cause.
- `--emit=ast|ir|asm` prints a stable, sorted dump (symbols alphabetical) for golden tests.
- Codegen determinism: symbol/constant ordering sorted; no hashing iteration order; golden exec
  tests compare transcripts and final framebuffers (via vrun).

## 9. `spark` target — the GPU shader dialect

`vlang build shader.vl --target=spark -o prog.spark` compiles a **single** function
`fn shade(...) -> u32` (same lexer/parser/AST, restricted semantics) to the spark VM used by GPU
command op 5 (`SHADE`).

### 9.1 Source restrictions

- Exactly one function: `fn shade(x: i32, y: i32, u0: i32, u1: i32, u2: i32, u3: i32) -> u32`,
  marked `#[shader]` or by being the only function in a `--target=spark` build.
- Allowed: `let`/`var`, arithmetic, comparisons, `if/else` (lowered to select where possible;
  else rejected in v1), `return`, casts between i32/u32, bitwise ops, calls to spark builtins only.
- Forbidden: loops, `while`/`for`, pointers, structs, arrays, globals, imports, `syscall`, MMIO.
- Program budget: ≤1024 spark instructions (4 KiB). Exceeding it = compile error.
- Registers map to: `x→r0`, `y→r1`, `w→r2`, `h→r3`, `u0–u3→r4–r7`. Output: `return` value → `r31`.

### 9.2 Spark ISA v1 (frozen encoding)

32-bit instructions: `op[31:26] rd[25:21] ra[20:16] rb[15:11] imm11[10:0]`.
Registers: `r0–r31`, 32-bit, signed **16.16 fixed point** for math ops. `r31` = pixel out
(RGBA8888, `0xAABBGGRR`). `r28,r29,r30` = PACK inputs (`r,g,b`). All arithmetic wraps; no traps.

| Op | Mnemonic | Semantics |
|---|---|---|
| 0 | HALT | end program |
| 1 | MOVI rd, imm11 | `rd = sext11(imm11) << 10` (immediate = whole/64 units) |
| 2 | MOV rd, ra | `rd = ra` |
| 3 | ADD rd, ra, rb | `rd = ra + rb` |
| 4 | SUB rd, ra, rb | `rd = ra - rb` |
| 5 | MUL rd, ra, rb | `rd = (ra * rb) >> 16` (signed) |
| 6 | DIV rd, ra, rb | `rd = (ra << 16) / rb`, 0 if rb == 0 |
| 7 | MIN rd, ra, rb | signed min |
| 8 | MAX rd, ra, rb | signed max |
| 9 | ABS rd, ra | `rd = |ra|` |
| 10 | FLOOR rd, ra | clear low 16 bits |
| 11 | FRAC rd, ra | `ra & 0xFFFF` |
| 12 | SIN rd, ra | radians, LUT 1024 entries, result 16.16 |
| 13 | COS rd, ra | radians, LUT 1024 entries, result 16.16 |
| 14 | SQRT rd, ra | integer sqrt of `ra`, negative → 0 |
| 15 | CLAMP01 rd, ra | clamp to [0, 1] in 16.16 |
| 16 | PACK rd | `rd = 0xFF000000 | b8<<16 | g8<<8 | r8`, from `r28,r29,r30` (clamped 0–255) |
| 17 | SAT rd | clamp to [0, 0x10000] (helper) |
| 18–63 | — | reserved (GPU treats as HALT) |

Fixed-point convention: `1.0 = 0x0001_0000`; sin/cos/sqrt take/return 16.16. Pixel colors are
assembled with `PACK` after scaling channels to 0–255 with `MUL` (or expressed via a vlang helper
in `libv`). Exact LUT tables and rounding are defined and golden-tested in S5.

## 10. Future (explicitly deferred; needs ADR)

Function pointers, floats/FPU, struct return, enums/match, slices, modules, generics, string type,
bounds checks, `continue` outside loops (already present v1), inline asm, self-hosting.
