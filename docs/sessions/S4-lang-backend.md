# S4 — V-lang backend + runtime (`vlang`, `vrun lang`)

## Goal

Compile V-lang to vasm, assemble, and run it on the machine: calling convention, stack frames,
globals, strings, builtins, freestanding runtime. End state: `hello.vl` prints over the emulated
UART and exits 0.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/LANGUAGE.md` §5–8 (types, builtins, entry/runtime), `docs/specs/ABI.md` §2–5
3. `docs/specs/ISA.md` (codegen target), `docs/specs/MEMORY-MAP.md` §6 (UART for the demo)
4. This brief.

## Inputs / contracts

Frozen: LANGUAGE.md v1, ABI.md v1, ISA.md v1. The runtime asm is allowed to exist only as the
contract permits (boot/runtime primitives in `Language/runtime/`).

## Tasks

1. Lowering: AST → simple linear IR (expressions → temporaries, statements → flow graph labels),
   then deterministic vasm emission. Stable symbol/string ordering; golden asm tests.
2. Codegen: function prologue/epilogue, 4-register args + stack args 4–7 exactly per ABI §2,
   locals/frames, `let`/`var`, assignment + compound ops, all binary/unary ops with correct
   signedness and wrapping, casts, short-circuit `&&`/`||`, if/while/for-range, break/continue,
   calls, recursion, globals (`static`/`static mut`/`const`), string literals in `.data`,
   array copy-on-assign, struct field layout/load/store, structs by pointer, `&`/`*`/`p[i]`,
   `null` comparisons, builtins (`syscall`, `mmio_*`, `sizeof`, `alignof`, `unreachable`, `HALT`).
3. Runtime (`Language/runtime/`): `rt0-halt.s` (`_start` → `main` → HALT(a0)), `rt0-kernel.s`
   (`_start` → `kmain`; HALT(1) if returned), `mem.s` (`__memcpy`, `__memset`, `__strlen`,
   `__streq`) with the internal symbol names documented. No allocation in runtime.
4. `vrun lang build` wiring (ABI §5): read V-lang, emit asm, prepend runtime, assemble via `vasm`,
   write `.vbin`. Stack top rule: `--base 0` → `0x000F_F000`; otherwise `base + 0x1_0000`.
   Entry = `_start`; image load address = `--base`.
5. Execution test harness in `Language/vlang/tests/exec`: compile each `tests/exec/*.vl`, run on
   `vcpu`+`vdev` (no CLI dependency), assert transcript/exit/final register state. ≥20 programs
   covering arithmetic edge cases, control flow, functions/recursion, >4 args, globals, strings,
   arrays, structs, pointers, MMIO builtins, casts, bool logic.
6. Examples: `examples/hello.vl` (UART TX via `mmio_write8`, prints `hello from v-lang\n`, returns
   0), `examples/fib.vl` (prints fib numbers), `examples/bad/*.vl` (compile errors covered by S3
   goldens — do not duplicate).
7. READMEs: `Language/vlang/README.md` (build pipeline, runtime symbols), `Language/runtime/README.md`.

## Out of scope

OS/syscalls (kernel later), spark target, GPU, optimizer, struct return, floats.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "cargo test -p vlang --test exec" \
  "cargo run -p vrun -- lang build examples/hello.vl -o /var/tmp/s4/hello.vbin" \
  "cargo run -p vrun -- run /var/tmp/s4/hello.vbin --transcript /var/tmp/s4/hello.txt --max-instr 200000" \
  "grep -q 'hello from v-lang' /var/tmp/s4/hello.txt" \
  "cargo build --workspace"
```

## Evidence / handoff

- Rows: ABI arg passing → test names; each type construct → exec test; runtime → test; determinism
  → identical-asm hash test; hello → transcript.
- Commit `S4: V-lang backend + runtime + exec suite`. EOL ritual + panel:
  R1 = codegen/ABI correctness; R2 = determinism/diagnostic-free build/scope at binary level;
  Q1 = scope; Q2 = DoD/evidence.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S4-lang-backend.md.
> Build the backend + runtime + exec goldens; wire `vrun lang build`; hello must print and exit 0.
> Contracts: LANGUAGE.md §5–8, ABI.md §2–5, ISA.md. Gate, panel, state/handoff, commit.
