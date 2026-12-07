# Language/vasm/ — `vasm`

Two-pass assembler, disassembler and `.vbin` codec for the frozen ISA (`docs/specs/ISA.md` §9) and
image format (`docs/specs/ABI.md` §1).

- **Host-I/O-free:** `#![no_std]` (+ `alloc`), no `unsafe`, no dependencies. `.include` goes through
  an injected [`IncludeResolver`](src/asm.rs); only `vrun` reads files.
- **Deterministic:** identical source + `base` = byte-identical payload and header.
- **Round-trips:** every canonical encoding the assembler emits disassembles to text that
  re-assembles to the same word (`tests/roundtrip.rs`). `HALT` with nonzero reserved fields and
  control-transfer offsets that are not 4-byte aligned are intentionally rejected by the assembler
  (the CPU ignores/ faults them), so they are not round-trip inputs.

## API

```rust
use vasm::{assemble, assemble_named, assemble_with_includes, Image};

let image = assemble("_start:\n    li a0, 0\n    halt\n", 0)?;
let bytes = image.to_bytes();                 // header + payload
let decoded = Image::from_bytes(&bytes)?;     // validates magic/version/length
```

| Function | Use |
|---|---|
| `assemble(src, base)` | no includes; `.include` is an error |
| `assemble_with_includes(src, base, &mut resolver)` | includes relative to `<source>` |
| `assemble_named(name, src, base, &mut resolver)` | includes relative to `name` (what `vrun` uses) |

`IncludeResolver::resolve(requested, from)` returns an `IncludeFile { name, text }` or an error
string; nesting is capped at 16 and cycles are rejected.

## Syntax support (ISA §9)

One instruction/directive per line; `;` comments; mnemonics and register names are
case-insensitive, labels are case-sensitive. A line may start with one or more `label:` items.

- Registers: `r0`–`r31`, `zero`, `ra`, `sp`, `fp`, `a0`–`a3`, `t0`–`t14`, `s0`–`s5`, `gp`, `sn`.
- Immediates: decimal, `0x`, `0b` (with `_` digit separators), `'c'` with escapes
  `\n \t \r \\ \' \" \0 \xNN` (strings accept the same escapes), labels, and parenthesised
  expressions. Expression nesting is capped at 64 levels with a diagnostic.
- Instructions: every opcode in ISA §4 including CSR forms (`csrrw/csrrs/csrrc/csrrwi/csrrsi/
  csrrci`) with numeric or named CSRs, and `ecall/mret/ebreak/wfi/halt`.
- Memory operands: `offset(reg)`, `(reg)`, or `jalr rd, reg, offset`.
- Control-transfer operands are byte **offsets** when numeric (`j +8`, `beq …, -4`) and target
  addresses when they reference a label. This is what makes disassembly re-assemble exactly.

### Pseudo-instructions (exact expansions)

| Pseudo | Expansion |
|---|---|
| `nop` | `addi r0, r0, 0` |
| `li rd, imm32` | `lui rd, (imm >> 12) & 0xFFFFF` ; `ori rd, rd, imm & 0xFFF` (second omitted when the low 12 bits are zero) |
| `la rd, label` | `li rd, base + label_offset` |
| `mv rd, rs` | `addi rd, rs, 0` |
| `not rd, rs` | `xori rd, rs, -1` |
| `neg rd, rs` | `sub rd, r0, rs` |
| `j label` | `jal r0, label` |
| `jr rs` | `jalr r0, rs, 0` |
| `ret` | `jalr r0, ra, 0` |
| `call label` | `jal ra, label` |
| `beqz rs, label` | `beq rs, r0, label` |
| `bnez rs, label` | `bne rs, r0, label` |

`li`/`la` always materialise the exact 32-bit value (`li` range-checks to `-2^31..=2^32-1`);
there is no `LUI`+`ADDI` form (ADR-0002).
Because a forward label's low 12 bits determine whether `la` omits its `ORI`, layout is a fixpoint
over instruction sizes; a size that never settles is rejected instead of looping.

### Directives

| Directive | Behaviour |
|---|---|
| `.org expr` | move forward to an offset from `base`; zero fill (operand must be constant) |
| `.align n` | next multiple of a power-of-two `n` (≤ 2^20); aligns the payload offset, so pick a base aligned to your maximum alignment |
| `.byte` / `.half` / `.word` | data values; `.half`/`.word` auto-align to 2/4 with zero fill |
| `.space n[, fill]` | `n` bytes of `fill` (default 0); `n`/`fill` must be constant |
| `.ascii "…"` / `.asciz "…"` | bytes / bytes + NUL |
| `.equ NAME, expr` | constant (duplicate = error); constants must be defined before use, labels may be forward-referenced |
| `.set NAME, expr` | redefinable constant |
| `.include "path"` | resolved through the injected resolver |
| `.global name[, …]` | accepted no-op (flat images) |

### `--base` biasing and the header

Every label and `.org` value is an offset from `base`; final address = `base + offset`. The payload
starts at offset 0 (`load_addr = base`). The header is:

- `entry` = `_start` when defined, else `base`;
- `load_addr` = `base`;
- `stack_top` = `0x000F_0000` for `base == 0`, else `base + 0x1_0000` (ABI §4);
- `image_size` = payload length (≤ 4 MiB − 24).

## Expressions

Values are 64-bit signed during evaluation; contexts truncate and range-check. Precedence, lowest
to highest:

```text
|      (bitwise or)
^      (bitwise xor)
&      (bitwise and)
<< >>  (shifts; counts must be 0..=31)
+ -
* / %  (% is modulo)
unary + - ~
```

`/` and `%` are C-like truncating operations on signed values and reject a zero divisor
(`-7 % 3 == -1`, sign follows the dividend; `ISA.md` §9 says "modulo" without specifying negative
operands). `>>` is arithmetic on the
signed 64-bit value. Operators bind tighter than between lines shown: `a | b ^ c & d` is
`a | (b ^ (c & d))`.

## Diagnostics

Every error is a `Diagnostic` with a `file`, 1-based `line`/`column`, and a message that cites the
offending range (for example "immediate 100000 does not fit a 16-bit immediate
(-32768..=65535)" or "branch target is 32772 bytes away; the signed 16-bit byte field reaches
-32768..32764"). `Diagnostic::render()` produces `file:line:col: message`.

## Disassembler

`disassemble_word(word)` returns the canonical text for one valid encoding (or `None` for reserved
encodings, which callers print as `.word`). `disassemble_image(&Image)` walks the payload using
`load_addr`, prints branches/jumps as signed byte offsets, and emits trailing partial bytes as
`.byte`. `DisasmLine::render()` is `0xADDR: 0xWORD  text`.

## Tests

```sh
cargo test -p vasm                      # unit + integration + doctest
cargo clippy -p vasm --all-targets -- -D warnings
```

`tests/assemble.rs` pins pseudo expansions (bits 11/27/31, low-12 0x800/0xFFFF), directives, `--base`
biasing, includes, and diagnostics; `tests/roundtrip.rs` checks every format/opcode encoding and a
full program disassemble → assemble; `tests/image.rs` covers the `.vbin` codec.
