# S2 — Assembler + CLI (`vasm`, `vdev`, `vrun`)

## Goal

Make the machine usable from the outside: a two-pass assembler/disassembler with the frozen
`.vbin` format, UART + timer devices, and a runner CLI. End state: `hello.s` assembles and prints
over the emulated serial port, deterministically.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/ISA.md` §9 (assembler syntax + pseudo expansions), `docs/specs/ABI.md` (image, CLI)
3. `docs/specs/MEMORY-MAP.md` §5–6 (timer, UART)
4. This brief.

## Inputs / contracts

ISA.md v1, ABI.md v1, MEMORY-MAP.md v1 are frozen. Pseudo-instruction expansions and the image
header are asserted by tests — do not "improve" them.

## Tasks

1. `Language/vasm/` package `vasm` (lib): lexer (mnemonics, aliases, directives, expressions with
   the documented precedence), two-pass assembler (labels, `.org/.align/.byte/.half/.word/.space/
   .ascii/.asciz/.equ/.set/.include`), exact pseudo expansions, range checks with actionable
   errors (`file:line:col`), `.vbin` emit + parse, disassembler that round-trips every instruction.
2. `Drivers/` package `vdev`: UART model (TX callback/transcript sink, CTRL enable+echo, reset
   state), timer model (mtime ticks from a runner-supplied instruction count, mtimecmp, IRQ line 0,
   WFI fast-forward hook), both implementing `vcpu::Device`; area README.
3. `Tools/vrun/` package `vrun` (bin): `asm`, `disasm`, `run` subcommands per ABI §5, with
   `--max-instr`, `--tick-instrs`, `--trace`, `--transcript`, `--headless` (default headless),
   strict exit codes. `lang`/`disk` subcommands may return a clear "not implemented yet" usage
   error. Image loader lives here (validates header, RAM bounds, sets pc/sp/a0).
4. `run` loop: step until HALT/trap/deadlock/budget; deadlock = WFI with no possible wake source;
   print a one-line diagnostic with pc/cause/instruction count; transcript file captures UART TX.
5. Conformance corpus: `tests/conformance/*.s` + expected transcript/exit pairs; `vrun test` runs
   them all. Include the assembler pseudo tests and a disasm round-trip property test.
6. `tests/asm/hello.s`: writes "hello, vcpu\n" to UART TX then HALT(0).
7. READMEs for `Drivers/`, `Language/vasm/`, `Tools/vrun/`.

## Out of scope

V-lang compiler, GPU, OS, keyboard/disk models (later sessions), window mode.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "cargo test -p vasm -p vdev -p vrun" \
  "cargo build --workspace" \
  "cargo run -p vrun -- asm tests/asm/hello.s -o /var/tmp/s2/hello.vbin" \
  "cargo run -p vrun -- run /var/tmp/s2/hello.vbin --transcript /var/tmp/s2/hello.txt --max-instr 100000" \
  "grep -q 'hello, vcpu' /var/tmp/s2/hello.txt" \
  "cargo run -p vrun -- disasm /var/tmp/s2/hello.vbin | head -5"
```

Expected: all gates exit 0; transcript contains `hello, vcpu`. Record the observed transcript
excerpt in the handoff.

## Evidence / handoff

- Rows: pseudo expansion → test; image round-trip → test; hello transcript → grepped output;
  deadlock diagnostic → test; exit codes → test.
- Commit `S2: assembler, disassembler, UART/timer, vrun CLI`. EOL ritual + 4-lane panel:
  R1 = assembler correctness/round-trip; R2 = CLI contract/exit codes/determinism; Q1 = scope;
  Q2 = DoD/evidence.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S2-assembler-cli.md.
> Contracts: docs/specs/ISA.md §9, docs/specs/ABI.md, docs/specs/MEMORY-MAP.md §5–6. DoD gate must
> pass including the hello transcript. Then panel, state/handoff update, commit.
