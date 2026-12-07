# S1 — vCPU core (`vcpu`)

## Goal

Implement the frozen ISA (`docs/specs/ISA.md`) as a deterministic, testable machine core: registers,
decoder/executor, trap engine, IRQ lines, a bus with RAM + a test device. No assembler, no CLI.

## Read first (in order)

1. `state/session-state.json`, `state/handoff/latest.md`, `docs/activeContext.md`
2. `docs/specs/ISA.md` (entire, including the control-transfer alignment rule, EBREAK/mtvec==0
   rule, WFI wake/deadlock contract, HALT status), `docs/specs/MEMORY-MAP.md` §1–2
3. This brief.

## Inputs / contracts

ISA.md v1 is frozen. Do not add opcodes, CSRs, or change semantics. If something is genuinely
underspecified, choose the narrowest reading, note it in the handoff, and do NOT edit the spec.

## Tasks

1. Create `Cpu/Cargo.toml` (package `vcpu`, lib) and add it to the workspace members. Keep the
   crate host-I/O-free (no fs/env/threads).
2. Core types: `Machine` (32 GPRs, pc, CSRs, bus, irq lines), `Bus` with region decode, `Device`
   trait (`read8/16/32`, `write8/16/32`, `irq_level() -> u32`), `Memory` trait (read/write access
   used by devices like SPRITE without owning RAM), `Ram` device, `TestDevice` (records writes,
   can raise IRQs) for tests.
3. Decoder: all formats R/I/U/S/B/J; all opcodes in ISA §4 including CSR forms, ECALL/EBREAK/WFI/
   HALT. Reserved opcode/funct/CSR and reserved-field violations → illegal-instruction trap.
4. Executor: exact semantics (wrapping arithmetic, shifts mask, div/rem edge cases, LUI/AUIPC,
   control-transfer alignment = cause 2 with no rd write, load/store sizing + alignment faults,
   access faults, PC fetch fault = cause 1, EBREAK trap + mtvec==0 unhandled-stop rule).
5. Trap engine: `mtvec` direct vectoring, `mepc/mcause/mtval/mstatus` sequencing, `MRET`,
   interrupt sampling between instructions, `WFI` suspend/wake/deadlock semantics per ISA §8,
   `HALT` stop status (full 32-bit a0). Expose a `Suspended` state; deadlock is the runner's call.
6. Public API: `step()`, `run_until(stop_condition, max_instrs)`, register/PC accessors,
   `set_irq_line(line, level)`, instruction count, cloneable full state (snapshots).
7. Test suite: per-instruction vectors incl. edge cases (INT_MIN/-1, div-by-zero, shift masking,
   sign/zero extension, branch taken/not, misaligned JAL/JALR/branch targets, reserved fields),
   trap/CSR sequence tests, EBREAK/mtvec==0, IRQ entry/resume, WFI wake + impossible-wake
   deadlock state, RAM/MMIO decode + fault tests. Target ≥60 cases, machine-checked.
8. `Cpu/README.md`: API sketch + how to run tests.

## Out of scope

Assembler/disassembler, image loading, CLI, devices beyond RAM/TestDevice (UART/timer/GPU are later),
timing model, language.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "cargo test -p vcpu" \
  "cargo build --workspace" \
  "test \"$(cargo test -p vcpu -- --list 2>/dev/null | grep -c ': test')\" -ge 60"
```

If `cargo clippy --version` succeeds on this host, additionally run
`cargo clippy -p vcpu -- -D warnings`; if clippy is unavailable, record that in the handoff and
substitute `cargo build -p vcpu`.

## Evidence / handoff

- Verification table rows: each ISA group (ALU/branch/mem/JAL/system/CSR/trap/IRQ) mapped to test
  names or file:line; test count from the gate.
- Commit `S1: vCPU core + conformance vectors`. Append state, regenerate handoff, update
  activeContext + CHANGELOG.
- Review panel: R1 = ISA semantics vs spec (every opcode checked); R2 = bus/traps/determinism;
  Q1 = scope (no S2 work pulled in); Q2 = DoD/evidence actually run.

## Kickoff prompt (paste into a fresh session)

> Read AGENTS.md, state/session-state.json, state/handoff/latest.md, docs/activeContext.md, then
> execute docs/sessions/S1-vcpu-core.md exactly. Contracts: docs/specs/ISA.md and MEMORY-MAP.md §1–2.
> Implement the vcpu crate, run the DoD gate, dispatch the 4-lane review panel, then update state,
> handoff, activeContext, CHANGELOG and commit. Do not build the assembler or CLI.
