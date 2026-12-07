# S4a — V-lang backend core (`vlang`, `vrun lang`)

## Goal

Compile the core of V-lang to vasm and run it: functions, arguments, stack frames, globals,
constants, strings, all scalar expressions/control flow, casts, and builtins. End state:
`examples/hello.vl` compiles, prints over the emulated UART, and exits 0.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/LANGUAGE.md` §5–8 (types, builtins, entry/runtime), `docs/specs/ABI.md` §2–5
3. `docs/specs/ISA.md` (codegen target; `li` expands via ADDI), `docs/specs/MEMORY-MAP.md` §6
4. This brief.

## Inputs / contracts

Frozen: LANGUAGE.md v1, ABI.md v1, ISA.md v1. Runtime asm is allowed only as the contract permits
(`Language/runtime/`).

## Tasks

1. Lowering: AST → simple linear IR (expressions → temporaries, statements → labeled flow), then
   deterministic vasm emission. Stable symbol/string ordering; golden asm tests.
2. Codegen core: function prologue/epilogue, 4-register args + stack args 4–7 exactly per ABI §2,
   locals/frames, `let`/`var`, assignment + compound ops, all scalar binary/unary ops with correct
   signedness/wrapping, casts (`as`), short-circuit `&&`/`||`, if/else, while, for-range,
   break/continue, calls, recursion, `const`/`static`/`static mut` globals, string literals in
   `.data`, and builtins (`syscall`, `mmio_*`, `sizeof`, `alignof`, `unreachable`, `HALT`).
3. Runtime: `Language/runtime/rt0-halt.s` (`_start` → `call main` → `HALT` with `a0`), plus
   `__halt`/`__syscall` primitive if needed; document symbol names.
4. `vrun lang build` wiring (ABI §5): compile → emit asm → prepend runtime → assemble via `vasm` →
   write `.vbin`; `--base` biasing per ISA §9; stack-top rule (`0` → `0x000F_0000`, else
   `base+0x1_0000`).
5. Backend unit tests (`tests/backend_core.rs`): golden asm for a representative program, calling
   convention checks (≤4 and >4 args), control-flow and short-circuit tests, plus a small execution
   helper that runs compiled programs on `vcpu`+`vdev` and asserts the transcript.
6. `examples/hello.vl`: writes `hello from v-lang\n` via `mmio_write8` to UART TX, returns 0.
7. READMEs: `Language/vlang/README.md` (pipeline, runtime symbols), `Language/runtime/README.md`.

## Out of scope

Arrays, structs, pointers (`&`/`*`/`p[i]`), aggregate copies — all in S4b. No optimizer, no spark.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s4a && mkdir -p /var/tmp/opencode/s4a" \
  "cargo test -p vlang --test backend_core" \
  "cargo build --workspace" \
  "cargo run -p vrun -- lang build examples/hello.vl -o /var/tmp/opencode/s4a/hello.vbin" \
  "cargo run -p vrun -- run /var/tmp/opencode/s4a/hello.vbin --transcript /var/tmp/opencode/s4a/hello.txt --max-instr 200000" \
  "grep -q 'hello from v-lang' /var/tmp/opencode/s4a/hello.txt"
```

## Evidence / handoff

- Rows: arg passing (≤4 / >4) → test names; control flow → tests; determinism → identical-asm hash;
  hello → transcript and exit 0.
- Commit `S4a: V-lang backend core`. EOL ritual + panel (R1 codegen/ABI, R2 determinism/errors,
  Q1 scope, Q2 evidence).

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S4a-backend-core.md.
> Build IR + core codegen + rt0-halt + `vrun lang build`; hello must print and exit 0. Contracts:
> LANGUAGE.md §5–8, ABI.md §2–5, ISA.md §9. Gate, panel, state/handoff, commit.
