# S4b — V-lang aggregates + execution suite

## Goal

Complete the language for OS/app work: arrays, structs, pointers and dereference assignment, array
and struct copies, the runtime primitives the OS needs, and a 20-program execution golden suite.
End state: the compiler handles every construct the kernel and apps use, verified on the machine.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/LANGUAGE.md` §5 (aggregates, pointers, arrays, struct layout), §6 builtins, §7 runtime
3. `docs/specs/ABI.md` §2 (aggregate passing by pointer, sub-word widening), §4 runtime variants
4. This brief + the S4a handoff/commit.

## Inputs / contracts

Same frozen contracts. The runtime may add `__memcpy/__memset/__strlen/__streq`; these symbol names
are consumed by codegen and must be documented in the S4b handoff.

## Tasks

1. Codegen: arrays (locals/globals/struct fields, indexing, address-of, copy-on-assign), structs
   (layout, literals, field access, copy-on-assign), pointers (`&x`, `*p`, deref-assign `*p = v`,
   `p[i]` scaled indexing, `null` comparisons, `u32 ↔ *T` casts), and sub-word load/store.
2. Runtime: `Language/runtime/mem.s` (`__memcpy`, `__memset`, `__strlen`, `__streq`), 4-byte
   aligned, no allocation; document the ABI (args in `a0–a2`, return `a0`).
3. `vrun lang build`: no changes to the frozen CLI; ensure arrays/structs survive `--base` biasing
   (absolute addresses resolved at assembly time).
4. Execution suite: `tests/exec.rs` harness + `tests/exec/*.vl` data programs (≥20) covering
   arithmetic edge cases, control flow, recursion, >4 args, globals, strings, arrays, structs,
   pointers, casts, bool logic, `sizeof`/`alignof`, and a `--base 0x0015_0000` slot test.
   Assert transcript, exit code, and final framebuffer where relevant (no GPU yet: transcript only).
5. Examples: `examples/fib.vl` (iterative + recursive fib, prints results), keep `hello.vl` green.
6. README updates: `Language/vlang/README.md` (aggregate passing, runtime symbols),
   `Language/runtime/README.md`.

## Out of scope

OS/syscalls (kernel later), spark target, GPU, optimizer, struct return by value, floats.

## DoD (run through the gate)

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

## Evidence / handoff

- Rows: each aggregate construct → exec test; runtime → test; base biasing → slot run; determinism →
  identical-asm hash test; fib → transcript.
- Commit `S4b: V-lang aggregates + exec suite`. EOL ritual + panel (R1 codegen correctness incl.
  ABI aggregate rules, R2 determinism/runtime, Q1 scope, Q2 evidence).

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md and the S4a handoff, then execute
> docs/sessions/S4b-aggregates-exec.md. Complete aggregates/pointers + runtime + 20 exec goldens,
> keep hello green, prove the slot-base build. Gate, panel, state/handoff, commit.
