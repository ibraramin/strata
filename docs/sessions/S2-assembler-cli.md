# S2 — Assembler + CLI (`vasm`, `vdev`, `vrun`)

## Goal

Make the machine usable from the outside: a two-pass assembler/disassembler with the frozen
`.vbin` format, UART + timer devices, and a runner CLI. End state: `hello.s` assembles and prints
over the emulated serial port, deterministically, and the conformance corpus is gated.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/ISA.md` §9 (assembler syntax, pseudo expansions, `--base` biasing, `li` via ADDI),
   `docs/specs/ABI.md` (image, loader caps, CLI, exit codes)
3. `docs/specs/MEMORY-MAP.md` §5–6 (timer, UART; UART CTRL resets to `0b11`)
4. This brief.

## Inputs / contracts

ISA.md, ABI.md, MEMORY-MAP.md v1 are frozen. Pseudo-instruction expansions, `--base` label biasing
and the image header are asserted by tests — do not "improve" them.

## Tasks

1. `Language/vasm/` package `vasm` (lib): lexer (mnemonics, aliases, directives, expressions),
   two-pass assembler (labels, `.org/.align/.byte/.half/.word/.space/.ascii/.asciz/.equ/.set/
   `.include/.global`), exact pseudo expansions, `--base` label/`.org` biasing, range checks with
   actionable `file:line:col` errors, `.vbin` emit + parse, disassembler round-trip.
   `.include` is resolved through an **injected resolver** (`assemble_with_includes(src, &mut impl
   IncludeResolver)`); the library never touches the filesystem — `vrun` supplies file reads.
2. `Drivers/` package `vdev`: UART model (TX callback/transcript sink, CTRL enable+echo, reset
   `0b11`), timer model (mtime from retired CPU instructions, mtimecmp, IRQ 0, WFI fast-forward
   hook), both implementing `vcpu::Device`; area README.
3. `Tools/vrun/` package `vrun` (bin): `asm`, `disasm`, `run`, `test` subcommands per ABI §5, with
   `--max-instr`, `--tick-instrs`, `--trace`, `--transcript`, `--headless` (default), strict exit
   codes. `lang`/`disk` may return "not implemented yet" usage errors. Image loader validates
   header, class caps, RAM bounds; sets pc/sp/a0.
4. `run` loop: step until HALT/trap/deadlock/budget; deadlock = suspended WFI with no possible wake
   source (per ISA §8, not an instruction-budget rule); diagnostic with pc/cause/instr count;
   transcript captures UART TX.
5. Conformance corpus: `tests/conformance/*.s` + expected transcript/exit pairs; `vrun test` runs
   them all and is part of the gate. Include assembler pseudo tests (constants with bits 11/27/31
   set), `--base 0x100000` label biasing test, and a disasm round-trip property test.
6. `tests/asm/hello.s`: writes "hello, vcpu\n" to UART TX then HALT(0).
7. READMEs for `Drivers/`, `Language/vasm/`, `Tools/vrun/`.

## Out of scope

V-lang compiler, GPU, OS, keyboard/disk models (later sessions), window mode.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s2 && mkdir -p /var/tmp/opencode/s2" \
  "cargo test -p vasm -p vdev -p vrun" \
  "cargo run -p vrun -- asm tests/asm/hello.s -o /var/tmp/opencode/s2/hello.vbin" \
  "cargo run -p vrun -- run /var/tmp/opencode/s2/hello.vbin --transcript /var/tmp/opencode/s2/hello.txt --max-instr 100000" \
  "grep -q 'hello, vcpu' /var/tmp/opencode/s2/hello.txt" \
  "cargo run -p vrun -- disasm /var/tmp/opencode/s2/hello.vbin | sed -n '1,5p'" \
  "cargo run -p vrun -- test"
```

Expected: all gates exit 0; transcript contains `hello, vcpu`; corpus runs.

## Evidence / handoff

- Rows: pseudo expansion → test; `--base` biasing → test; image round-trip → test; hello transcript →
  grepped output; conformance corpus → `vrun test` output; deadlock diagnostic → test; exit codes →
  test.
- Commit `S2: assembler, disassembler, UART/timer, vrun CLI`. EOL ritual + 4-lane panel:
  R1 = assembler correctness/round-trip; R2 = CLI contract/exit codes/determinism; Q1 = scope;
  Q2 = DoD/evidence.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S2-assembler-cli.md.
> Contracts: docs/specs/ISA.md §9, docs/specs/ABI.md, docs/specs/MEMORY-MAP.md §5–6. DoD gate must
> pass including the hello transcript and `vrun test`. Then panel, state/handoff update, commit.
