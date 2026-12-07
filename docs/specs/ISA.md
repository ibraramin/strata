# ISA v1 — vCPU (FROZEN)

Status: **frozen v1 (S0)**. Changes require an ADR + version bump. Implemented in S1, conformance
suite in S2. This document is the single source of truth for instruction semantics.

## 1. Machine summary

- 32-bit little-endian machine, 32 general-purpose 32-bit registers, 32-bit PC.
- Fixed 32-bit instructions, 4-byte aligned fetch. No delay slots, no FPU, no atomics, no caches.
- Machine mode only (no U-mode, no paging). Memory protection is by convention — see OS spec.
- Byte-addressable flat address space; MMIO devices decoded by bus (MEMORY-MAP.md).
- Traps via `ECALL`/`EBREAK`/faults; interrupts from devices via the IRQ lines.

## 2. Register file & ABI names

| Reg | ABI name | Role |
|---|---|---|
| r0 | `zero` | hardwired 0; writes ignored |
| r1 | `ra` | return address (caller-saved) |
| r2 | `sp` | stack pointer, 4-byte aligned (callee-saved) |
| r3 | `fp` | frame pointer (callee-saved; v1 codegen treats it as an ordinary callee-saved register, may be unused) |
| r4–r7 | `a0`–`a3` | arguments 0–3, return value(s) in `a0` (caller-saved) |
| r8–r13 | `t0`–`t5` | caller-saved temporaries |
| r14–r19 | `s0`–`s5` | callee-saved |
| r20–r27 | `t6`–`t13` | caller-saved temporaries |
| r28 | `gp` | reserved, must read 0 in v1 (toolchain may claim later via ADR) |
| r29 | — | reserved, must read 0 |
| r30 | `sn` | syscall number (set before `ECALL`) |
| r31 | `t14` | caller-saved temporary |

`r28`, `r29` read 0; writes are ignored. `r0` always reads 0.

## 3. Instruction formats

All fields little-endian within the 32-bit word, bit 31 = MSB.

```
R:  op[31:26] rd[25:21] rs1[20:16] rs2[15:11] funct[10:0]
I:  op[31:26] rd[25:21] rs1[20:16] imm16[15:0]              (imm sign-extended)
U:  op[31:26] rd[25:21] imm20[19:0]                         (bit 20 reserved, must be 0)
S:  op[31:26] rs2[25:21] rs1[20:16] imm16[15:0]             (imm sign-extended)
B:  op[31:26] rs1[25:21] rs2[20:16] imm16[15:0]             (imm = byte offset, sign-extended)
J:  op[31:26] rd[25:21] imm21[20:0]                         (imm = byte offset, sign-extended)
```

Note: `U` instructions carry a 20-bit upper immediate (`imm20`) in bits `[19:0]`; bit 20 must
encode as 0 (illegal instruction otherwise). This keeps `LUI`+`ORI` able to materialize any 32-bit
constant.

General rule: every arithmetic/logic operation produces a 32-bit two's-complement result with
**wrapping** overflow. Shifts use the low 5 bits of the shift amount.

## 4. Opcode map

| Op | Mnemonic | Format | Semantics |
|---|---|---|---|
| 0x00 | ALU_R | R | `funct` selects: 0 ADD, 1 SUB, 2 AND, 3 OR, 4 XOR, 5 SLL, 6 SRL, 7 SRA, 8 SLT, 9 SLTU, 10 MUL, 11 DIV, 12 DIVU, 13 REM, 14 REMU; 15+ reserved (illegal) |
| 0x01 | ADDI | I | `rd = rs1 + sext(imm)` |
| 0x02 | ANDI | I | `rd = rs1 & sext(imm)` |
| 0x03 | ORI | I | `rd = rs1 \| sext(imm)` |
| 0x04 | XORI | I | `rd = rs1 ^ sext(imm)` |
| 0x05 | SLTI | I | `rd = (rs1 < sext(imm)) ? 1 : 0` (signed) |
| 0x06 | SLTIU | I | `rd = (rs1 < sext(imm)) ? 1 : 0` (unsigned) |
| 0x07 | SLLI | I | `rd = rs1 << (imm[4:0])`; imm[15:5] must be 0 else illegal |
| 0x08 | SRLI | I | `rd = rs1 >> (imm[4:0])` logical; imm[15:5] must be 0 |
| 0x09 | SRAI | I | `rd = rs1 >> (imm[4:0])` arithmetic; imm[15:5] must be 0 |
| 0x0A | LUI | U | `rd = imm20 << 12` (imm20 unsigned) |
| 0x0B | AUIPC | U | `rd = pc + (imm20 << 12)`; `pc` = address of this instruction |
| 0x0C | JAL | J | `rd = pc + 4; pc = pc + sext(imm21)`; target must be 4-aligned (see note below) |
| 0x0D | JALR | I | `rd = pc + 4; pc = rs1 + sext(imm16)`; target must be 4-aligned (see note below) |
| 0x0E | BEQ | B | `if (rs1 == rs2) pc += sext(imm16)` |
| 0x0F | BNE | B | `if (rs1 != rs2) pc += sext(imm16)` |
| 0x10 | BLT | B | `if ((i32)rs1 < (i32)rs2) pc += sext(imm16)` |
| 0x11 | BGE | B | `if ((i32)rs1 >= (i32)rs2) pc += sext(imm16)` |
| 0x12 | BLTU | B | `if (rs1 < rs2) pc += sext(imm16)` unsigned |
| 0x13 | BGEU | B | `if (rs1 >= rs2) pc += sext(imm16)` unsigned |
| 0x14 | LB | I | `rd = sext8(mem8[rs1+sext(imm16)])` |
| 0x15 | LH | I | `rd = sext16(mem16[rs1+sext(imm16)])`, address must be 2-aligned |
| 0x16 | LW | I | `rd = mem32[rs1+sext(imm16)]`, address must be 4-aligned |
| 0x17 | LBU | I | `rd = zext8(mem8[...])` |
| 0x18 | LHU | I | `rd = zext16(mem16[...])`, 2-aligned |
| 0x19 | SB | S | `mem8[rs1+sext(imm16)] = rs2 & 0xFF` |
| 0x1A | SH | S | `mem16[...] = rs2 & 0xFFFF`, 2-aligned |
| 0x1B | SW | S | `mem32[...] = rs2`, 4-aligned |
| 0x1C | ECALL | I | trap: cause 11; `mepc = pc`; all unused fields must be 0 |
| 0x1D | MRET | I | `pc = mepc; MIE = MPIE; MPIE = 1`; all unused fields must be 0 |
| 0x1E | EBREAK | I | breakpoint trap: cause 3; `mepc = pc`; all unused fields must be 0 |
| 0x1F | WFI | I | suspend until a wake condition exists (see §8); unused fields must be 0 |
| 0x20 | CSRRW | I | `t = csr[imm12]; csr[imm12] = rs1; rd = t`; imm[15:12] must be 0 |
| 0x21 | CSRRS | I | `t = csr[imm12]; csr[imm12] |= rs1; rd = t` (no write when rs1==r0); imm[15:12] must be 0 |
| 0x22 | CSRRC | I | `t = csr[imm12]; csr[imm12] &= ~rs1; rd = t` (no write when rs1==r0); imm[15:12] must be 0 |
| 0x23 | CSRRWI | I | `rd = csr[imm12]; csr[imm12] = uimm4(rs1 field)`; imm[15:12] must be 0 |
| 0x24 | CSRRSI | I | `rd = csr[imm12]; csr[imm12] \|= uimm4` (no write when uimm4==0); imm[15:12] must be 0 |
| 0x25 | CSRRCI | I | `rd = csr[imm12]; csr[imm12] &= ~uimm4` (no write when uimm4==0); imm[15:12] must be 0 |
| 0x26 | HALT | I | stop the emulator; `a0` is the full 32-bit machine stop status. Not a trap. |
| 0x27–0x3F | — | — | reserved (illegal) |

`SLT/SLTI` return 0/1. `MUL` low 32 bits. Division semantics:

| Case | DIV/DIVU | REM/REMU |
|---|---|---|
| divisor == 0 | result `0xFFFF_FFFF` | result = dividend |
| INT_MIN / -1 (DIV) | result `0x8000_0000` | result 0 |
| otherwise | truncating quotient | sign follows dividend |

**Control transfer alignment (single rule):** if a branch/JAL/JALR target is not 4-byte aligned,
the instruction traps with **cause 2 (illegal instruction)**, `mtval` = target, `mepc` = the
control-transfer instruction; the destination register is **not** written and the branch is not
taken. This check happens at execution, before any state change. (A misaligned PC that reaches
fetch some other way — e.g. via `mepc`+`MRET` — is cause 1; see §5.)

## 5. Loads, stores, fetch faults

- Misaligned `LH/LHU/SH` (addr % 2 != 0) → cause 4 (load) / 6 (store), `mtval` = address.
- Misaligned `LW/SW` (addr % 4 != 0) → cause 4 / 6, `mtval` = address.
- Address that decodes to no device and no RAM → cause 5 / 7, `mtval` = address.
- Instruction fetch: fetch from a non-RAM region, or a PC that is not 4-aligned **at fetch time**
  (e.g. after writing `mepc` then `MRET`) → cause 1, `mtval` = PC. Control-transfer
  misalignment never reaches fetch: it is caught at execution as cause 2 (§ above).
  Instructions execute only from RAM; VRAM/MMIO fetch faults.
- Loads/stores to MMIO use the same instructions; device semantics are in MEMORY-MAP.md.

## 6. Traps

`mtvec` is direct-mode only: on trap, `pc = mtvec & ~3` (low 2 bits masked on CSR write).
Hardware trap sequence:

```
mepc = faulting pc (for ECALL/EBREAK: the instruction itself)
mcause = cause
mtval = value per cause (0 if unused)
mstatus.MPIE = mstatus.MIE; mstatus.MIE = 0
pc = mtvec
```

Trap cause codes (`mcause`, exceptions):

| Code | Meaning | mtval |
|---|---|---|
| 1 | instruction fetch fault | PC |
| 2 | illegal instruction | instruction word |
| 3 | breakpoint (`EBREAK`) | 0 |
| 4 | load address misaligned | address |
| 5 | load access fault | address |
| 6 | store address misaligned | address |
| 7 | store access fault | address |
| 11 | environment call from M-mode (`ECALL`) | 0 |

Interrupt `mcause` = `0x8000_0000 | code`; `mepc` = next instruction to execute (resume after MRET).
Interrupt codes: **0 timer, 1 keyboard, 2 GPU** (GPU unused in v1, reserved).

`ECALL` contract: syscall number in `r30` (`sn`), arguments in `a0–a3`, return in `a0`. The
handler owns advancing `mepc` by 4 before `MRET`.

`EBREAK` is a normal architectural trap (cause 3). If a trap is taken while `mtvec == 0` (no
handler installed — bare-metal tests), the runner stops immediately with an "unhandled trap"
diagnostic and exit code 1. In the kernel (`mtvec` set), EBREAK becomes a kernel panic. There is
no `--allow-break` flag in v1.

## 7. CSRs

| Addr | Name | Access | Bits |
|---|---|---|---|
| 0x300 | mstatus | RW | bit 3 MIE, bit 7 MPIE; other bits read 0, writes ignored |
| 0x304 | mie | RW | bit 0 timer, bit 1 keyboard, bit 2 GPU; others read 0 |
| 0x305 | mtvec | RW | trap handler address; low 2 bits masked to 0 |
| 0x340 | mscratch | RW | scratch (trap entry uses it for stack swap) |
| 0x341 | mepc | RW | trap PC |
| 0x342 | mcause | RW | last cause |
| 0x343 | mtval | RO | last trap value; writes ignored |
| 0x344 | mip | RO | pending interrupt bits; set by devices, cleared by device ack rules |

Unknown CSR address → illegal-instruction trap (cause 2), `mtval` = instruction.
`CSRRS/CSRRC` with `rs1 = r0` performs no write (including no side effects). Immediate forms
use the `rs1` field as a 4-bit unsigned immediate.

## 8. Interrupts and idle

- An interrupt is taken when `mstatus.MIE = 1`, the corresponding `mie` bit is 1, and the device
  has raised its line (visible in `mip`). Taken between instructions, before the next instruction
  executes.
- **WFI:** wake condition = `(mie & mip) != 0` (per-source enable and pending), independent of
  `mstatus.MIE`.
  - If the wake condition already holds when WFI executes, it is a no-op and retires (`pc += 4`);
    if `MIE` is 1 the interrupt is then taken.
  - Otherwise the machine suspends with PC still at the WFI. The runner may advance the time
    source (if a timer interrupt is armed, MEMORY-MAP §5) or deliver host/scripted input. When the
    wake condition becomes true, WFI retires (`pc += 4`); if `MIE = 1` the interrupt is taken with
    `mepc` = the instruction after WFI.
  - **Deadlock:** if suspended and no source can ever make `(mie & mip) != 0` (no armed timer, no
    input source, no pending device), the runner stops with a deadlock diagnostic and exit code 1.
    No instruction budget is involved.
- `HALT` stops immediately, ignores pending interrupts, and ends the run with status `a0` (full
  32 bits). Runner exit code is 0 iff `a0 == 0`, else 1.

## 9. Assembler syntax (implemented by `vasm`, S2)

- One instruction or directive per line. Comments: `;` to end of line. Case-insensitive mnemonics,
  case-sensitive labels.
- Registers: `r0`–`r31` or ABI aliases from §2 (`zero`, `ra`, `sp`, `fp`, `a0`…`a3`, `t0`…`t14`,
  `s0`…`s5`, `gp`, `sn`).
- Immediates: decimal, `0x` hex, `0b` binary, char literal `'A'` (with `\n \t \\ \' \0 \xNN`),
  label reference, and constant expressions with `+ - * / % << >> & | ^ ~` and parentheses.
  `%` is modulo; no precedence surprises — document the table in the assembler README.
- Directives: `.org expr`, `.align n` (next multiple of `n` bytes; `n` a power of two), `.byte`,
  `.half`, `.word`, `.space n[,fill]`, `.ascii "str"`, `.asciz "str"`, `.equ NAME, expr`,
  `.set NAME, expr`, `.include "path"`, `.global name` (no-op for flat images; accepted for clarity).
  `.half`/`.word` auto-align to 2/4 bytes with zero fill; `.org` may only move forward.
- Labels: `name:` at line start. With `--base B` (default 0), every label and `.org` value is an
  offset from B: final address = `B + offset`. The emitted header's `entry`/`load_addr`/`stack_top`
  use final addresses. Without `--base`, offsets are absolute (B = 0).
- Pseudo-instructions (exact expansions; the conformance suite asserts them):

| Pseudo | Expansion |
|---|---|
| `nop` | `addi r0, r0, 0` |
| `li rd, imm32` | `lui rd, (imm >> 12) & 0xFFFFF` ; `ori rd, rd, imm & 0xFFF` (the low half is 0–0xFFF, so `ORI`'s sign-extension is a no-op). Second instruction omitted when `imm & 0xFFF == 0`. |
| `la rd, label` | `li rd, base + label_offset` (final absolute address) |
| `mv rd, rs` | `addi rd, rs, 0` |
| `not rd, rs` | `xori rd, rs, -1` |
| `neg rd, rs` | `sub rd, r0, rs` |
| `j label` | `jal r0, label` |
| `jr rs` | `jalr r0, rs, 0` |
| `ret` | `jalr r0, ra, 0` |
| `call label` | `jal ra, label` |
| `beqz rs, label` | `beq rs, r0, label` |
| `bnez rs, label` | `bne rs, r0, label` |

`li`/`la` always emit at most 2 instructions and must produce the exact 32-bit value (conformance
tests assert round-trip for constants with bits 11, 27 and 31 set, plus low-12 = 0x800 and
0xFFFF_FFFF). `lui rd, imm20` takes the 20-bit upper-word value (`rd = imm20 << 12`, range
[0, 2^20)); there is no low-bit restriction on the operand. `auipc` uses the same operand
convention.

Branch/JAL ranges: signed byte offset of the field — B: ±2^15, J: ±2^20. With 4-byte alignment the
furthest positive target is 4 bytes short of the nominal limit; the assembler errors on out-of-range
with the exact label and distance. Larger reach requires a `JALR` sequence.

Decoder note: the B-format places `rs1` in bits [25:21] and `rs2` in [20:16] — the reverse of R/S
format field positions. Decoders must extract per-format, not share register-field extraction.

## 10. Non-goals (v1, do not implement)

U-mode/privilege separation, MMU/paging, atomics/LL-SC, FPU, compressed instructions, caches,
pipeline timing, misaligned accesses, cycle counters, vectored traps, multiple harts.
These are listed in the north star as locked non-goals.
