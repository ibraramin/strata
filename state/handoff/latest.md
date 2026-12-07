# Handoff — S1 — vCPU core (`vcpu`), 163 conformance vectors

## Objective (what this session was asked to deliver)

Implement the frozen ISA (`docs/specs/ISA.md` v1) as a deterministic, testable machine core:
registers, decoder/executor, trap engine, IRQ lines, and a bus with RAM plus a test device. No
assembler, no CLI (that is S2). Contracts: `ISA.md` and `MEMORY-MAP.md` §1–2.

## Phase / status

- Phase: S1 — **GREEN**. DoD gate 4/4; 163 vectors + 1 doctest; clippy clean.
- Commit: `3366e43` `S1: vCPU core + conformance vectors`; this handoff is the closing state commit.
- Contracts touched: **none** — `docs/specs/ISA.md` and `MEMORY-MAP.md` v1 are unchanged; no ADR
  needed. Eight underspecified corners were resolved in `Cpu/README.md` (see decisions).

## Decisions made (append-only; also mirrored into state/session-state.json)

- `Cpu/` = package `vcpu`: `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, zero dependencies.
  RAM is the frozen 4 MiB at address 0; every other region is a `Device` registered with
  `Bus::map`. The crate is host-I/O-free and deterministic (all state changes in `Machine::step`).
- Public surface: `Machine` (`step`, `run_until`, `gpr/set_gpr/gprs`, `pc/set_pc`,
  `instr_count`, `state`, `bus/bus_mut`, `csr/set_csr`, `set_irq_line`, `wake_condition`),
  `State`, `StepResult`, `RunStop`, `RunReport`; `Bus`, `Device`, `Memory`, `Ram`, `TestDevice`,
  `MapError`, `BusError`, `WriteRecord`; `csr::*` addresses, masks and cause codes.
  `Machine: Clone` is a **deep** snapshot (manual `Region::clone` → `clone_device`; no
  `Rc`/`RefCell`/statics).
- `Device` methods take **absolute** addresses; `read16/32` and `write16/32` default to
  little-endian byte composition; `clone_device`/`as_any`/`as_any_mut` are the boilerplate.
  `Memory` is the runner-injected RAM view for RAM-consuming devices (S5 `vgpu` SPRITE), not a
  reference stored by the bus.
- **Nine spec interpretations pinned** in `Cpu/README.md` §"v1 semantics notes", each covered by
  tests: HALT operand fields ignored (the "unused fields must be 0" rule is stated only for
  ECALL/MRET/EBREAK/WFI); control-transfer alignment checked only for transfers that are taken;
  `mtvec == 0` stops after recording mepc/mcause/mtval (also for interrupts); `mip` is derived from
  device levels OR runner-injected lines; alignment faults precede access faults; an access must be
  fully covered by RAM or one region (crossing = access fault); `instr_count` counts fetched words
  only; WFI wake is independent of `mstatus.MIE` and a pending enabled interrupt preempts the WFI;
  `run_until` budgets machine steps.
- **`run_until` liveness fix** (R2 panel, round 1): a guest can trap into an `mtvec` outside RAM,
  producing fetch fault → same `mtvec` forever with no instruction fetched. The budget now consumes
  one unit per machine step (fetch attempt, faulted fetch, interrupt entry, WFI-wake retire), while
  `RunReport::executed` stays fetch-only. Regression vector
  `system::run_until_is_bounded_when_fetch_faults_repeat`; re-reviewed APPROVED.
- Coverage was broadened after the panel: interrupt with `mtvec == 0`, unused-field vectors for
  MRET/EBREAK/WFI, `REMU` by zero, `LHU` misaligned, `SB`/`SH` access faults, `BNE`/`BLTU`/`BGEU`
  not-taken, `wake_condition()` true/false, `instr_count` across a trapping instruction.

## Open risks / known debt

- **Wasm parity unverified** — the crate is `core` + `alloc` only and has no pointer-width
  assumptions, but no `wasm32-unknown-unknown` build was made. S8 owns that check; nothing here
  blocks it.
- **`Memory` not yet wired into a device** — S5 `vgpu` receives `&mut dyn Memory` from the runner
  (`process_pending`); S2's `vrun` must pass `bus.ram_mut()` without holding it across a step.
- **Suite is unit-level** — every opcode and the required edge cases are covered, but the first
  cross-tool test is S2's `.s` conformance corpus.
- **Hang-based regression signal** — the fetch-fault test detects the old defect by timing out, so
  CI should run `cargo test` with a per-test timeout; `cargo test` has none built in.
- **`TestDevice::new` base duplicates `Bus::map` base** — documented; a mismatch silently reads
  zeros. Test helpers should share one base constant.
- **S2 must not fork the core** — `vrun` extends the bus with devices (UART/timer) and uses
  `run_until`; changing vcpu semantics or the budget contract needs a new brief/ADR.

## Blockers

- None.

## Next actions (ordered)

1. Start a **fresh** session and paste the S2 kickoff prompt from `docs/sessions/S2-assembler-cli.md`
   (`vasm` + `vrun`, UART/timer devices, hello transcript, conformance corpus).
2. S2 must read `Cpu/README.md` §"v1 semantics notes" first; `run_until` is the runner loop and its
   budget counts machine steps, not only fetches.
3. Keep `vcpu` host-I/O-free: devices live in `vdev`/`vrun`, not in the core.

## Uncommitted files

- None at close (this file is committed with the closing state commit).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full conformance suite green | `cargo test -p vcpu` | 163 vectors passed (alu 41, control 23, memory 23, system 56, bus 20) + 1 doctest; 0 failed |
| Workspace builds | `cargo build --workspace` | `Finished` dev profile, 0 warnings |
| Test count ≥ 60 | `cargo test -p vcpu -- --list \| grep -c ': test'` | 164 listed (163 vectors + 1 doctest) |
| Clippy clean (clippy available on host) | `cargo clippy -p vcpu --all-targets -- -D warnings` | clippy 0.1.92, `Finished`, no warnings |
| DoD gate, 4/4 | `scripts/gates/task-gate.sh "cargo test -p vcpu" "cargo build --workspace" "test \"$(cargo test -p vcpu -- --list 2>/dev/null \| grep -c ': test')\" -ge 60" "cargo clippy -p vcpu --all-targets -- -D warnings"` | `GATE PASSED (4 command(s))`, exit 0 |
| R2 blocking fix (trap-loop termination) | `cargo test -p vcpu --test system run_until_is_bounded_when_fetch_faults_repeat` | `1 passed; 0 failed; 55 filtered out` |
| ISA groups mapped to vectors | per-file `cargo test --test <f> -- --list` counts | ALU 41 / control 23 / memory 23 / system 56 / bus 20 |
| Required edge cases present | named tests in `Cpu/tests/{alu,control,memory,system}.rs` | INT_MIN/−1, div/rem-by-zero, shift masking, sext/zext, taken/untaken branches, misaligned JAL/JALR/branch (cause 2), reserved fields, trap/CSR sequencing, EBREAK+`mtvec==0`, IRQ entry/resume, WFI wake + impossible-wake deadlock, RAM/MMIO decode + causes 4/5/6/7 |
| Host-I/O boundary | `grep -rn "std::\|unsafe\|thread\|Instant\|SystemTime" Cpu/src Cpu/Cargo.toml`; `cat Cargo.lock` | only `#![no_std]`, the `forbid(unsafe_code)` line and doc prose; no deps beyond `vcpu` |
| Contracts untouched | `git status --short docs/specs docs/sessions` | empty (ISA v1 / MEMORY-MAP v1 / briefs unchanged) |
| Determinism | static audit + repeatable traces | no clocks/threads/random/env/statics; regions sorted; `Bus::clone` deep-copies RAM + devices |
| Review panel | 4 lanes + R2 round 2 + 1 fresh confirmation | R1 APPROVED (0 blocking; every opcode mapped), R2 CHANGES_REQUESTED → fixed → APPROVED, Q1 APPROVED, Q2 APPROVED, fresh confirmation APPROVED; zero unresolved blocking findings |
| Visual evidence | n/a | no visual/UI/GPU work this session (screenshot gate not triggered) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S2-assembler-cli.md` → `Cpu/README.md` (semantics notes before writing `vrun`).
- Do not: change `docs/specs/*` without an ADR, add opcodes/CSRs, pull S3+ work forward, or put
  host I/O inside `vcpu`. S2 owns `vasm`/`vrun`/`vdev`; the core stays a library.
