# Language/runtime/ — runtime assembly primitives

Freestanding assembly allowed by the language contract (`docs/specs/LANGUAGE.md` §1). The compiler
emits symbolic labels; `vrun lang build` prepends one runtime source to the compiled program source
and assembles both as a single flat unit (`docs/specs/ABI.md` §4). There is no linker.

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
- **Composition rule:** `vrun lang build` writes **runtime source + compiled program source** into
  one assembler unit. The program must not define `_start`; the runtime defines it exactly once.

## Stack top / `--base`

The assembler derives the initial `sp` from `--base` (`ABI.md` §4): `--base 0` → `0x000F_0000`,
otherwise `base + 0x1_0000`. That rule lives in `vasm`, so the runtime performs no stack setup.

## Kernel runtime

`rt0-kernel.s` — the kernel's single `_start` (`call kmain`, `HALT 1` if it returns) — lands in
S6a and is not part of this tree yet.
