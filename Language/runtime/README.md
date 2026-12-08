# Language/runtime/ — runtime assembly primitives

Freestanding assembly allowed by the language contract (`docs/specs/LANGUAGE.md` §1). The compiler
emits symbolic labels; `vrun lang build` prepends the runtime sources to the compiled program source
and assembles all of them as a single flat unit (`docs/specs/ABI.md` §4). There is no linker.

**Composition rule** (`vrun lang build`, `Tools/vrun/src/lang.rs`; every prelude is embedded with
`include_str!`, so a build does not depend on the working directory):

| `--rt0` | Preludes, in order | Program entry |
|---|---|---|
| `halt` (default) | `rt0-halt.s`, `mem.s` | `#[entry] fn main() -> i32 \| void` |
| `kernel` | `rt0-kernel.s`, `OS/boot/trap.s`, `mem.s` | `#[entry] fn kmain() -> void` |

## `rt0-halt.s` — the `_start` shim for apps and tests

Defines the only symbol the image boots through:

```
_start:
    call main
    halt
```

- `_start` is the image entry point: `vasm` sets the `.vbin` header `entry` to `_start` when it is
  defined (`Language/vasm/README.md`).
- `call main` transfers to the program's `#[entry] fn main() -> i32 | void`. The result is already
  in `a0` on return, and `HALT` uses `a0` as the machine exit status (`ABI.md` §2, §4).
- **Composition rule:** `vrun lang build` writes **`rt0-halt.s` + `mem.s` + compiled program
  source** into one assembler unit, in that order. The program must not define `_start`; the
  runtime defines it exactly once.

## `mem.s` — memory and string primitives

Four freestanding functions implemented byte by byte (`ISA.md` §9 instruction set). They use only
caller-saved registers (`t0`/`t1`, `a0`–`a2`) and need no stack frame; loop targets are dotted
local labels (`__memcpy.loop`, …) that cannot collide with V-lang identifiers.

| Symbol | Arguments | Return | Semantics |
|---|---|---|---|
| `__memcpy` | `a0` = dst, `a1` = src, `a2` = len | `a0` = dst | Copy `len` bytes from src to dst (no overlap handling). |
| `__memset` | `a0` = dst, `a1` = fill byte, `a2` = len | `a0` = dst | Store the low byte of `a1` into `len` bytes at dst. |
| `__strlen` | `a0` = NUL-terminated `*u8` | `a0` = length | Byte length excluding the terminating NUL. |
| `__streq` | `a0`, `a1` = NUL-terminated strings | `a0` = 1 / 0 | 1 if byte-equal including the NUL, else 0. |

The codegen emits calls to `__memcpy` for every aggregate copy (struct/array assignment and
struct-literal initialisation, `vlang::backend::ir` → `Op::MemCopy`). `__memset`, `__strlen` and
`__streq` are runtime primitives available to V-lang programs through `extern fn` declarations, for
example:

```v
extern fn __strlen(s: *u8) -> u32;
```

All four are **byte-granular**: 4-byte aligned callers, but the implementation makes no alignment
or whole-word assumptions, so odd lengths and unaligned pointers are copied correctly.

## Stack top / `--base`

The assembler derives the initial `sp` from `--base` (`ABI.md` §4): `--base 0` → `0x000F_0000`,
otherwise `base + 0x1_0000`. That rule lives in `vasm`, so the runtime performs no stack setup.

## `rt0-kernel.s` — the `_start` shim of a kernel image (S6a)

```
_start:
    call kmain
    li a0, 1
    halt
```

- `kmain` is the kernel's `#[entry] fn kmain() -> void` (`LANGUAGE.md` §7); it never returns. If it
  does, the machine stops with status 1 (`OS.md` §2.4).
- `--rt0=kernel` also composes `OS/boot/trap.s` (the trap entry/exit stub, the 33-word frame and
  the `__set_mscratch`/`__install_trap_vector`/`__set_mie`/`__disable_irq`/`__get_mcause`/
  `__get_mtval`/`__enter_frame`/`__enter_idle` helpers) after this file, so `trap_entry` is never
  at address 0 — `mtvec == 0` means "no handler" (ISA §6). The kernel must define
  `trap_handler(frame: *u32) -> *u32`; the stub restores the frame the handler returns (null =
  idle) and MRETs.
- The kernel image is loaded at 0 with `sp = 0x000F_0000` (`ABI.md` §1, `MEMORY-MAP.md` §1).
