# Changelog

All notable changes to this project are documented here.
Format: Keep a Changelog. Versioning: 0.x until the showcase is frozen.

## [Unreleased]

### Added — S1 vCPU core (`vcpu`, 2026-12-08)

- `Cpu/` crate (package `vcpu`, workspace member): `no_std` + `alloc`, no `unsafe`, no
  dependencies — a deterministic machine core for frozen ISA v1, host-I/O-free.
- Decoder/executor for every format (R/I/U/S/B/J) and every opcode: ALU incl. `MUL`/`DIV`/`REM`
  edge cases, LUI/AUIPC, JAL/JALR, six branches, loads/stores, ECALL/EBREAK/MRET/WFI/HALT, CSR ops.
- Trap engine: `mtvec` direct vectoring with low-bit masking, mepc/mcause/mtval/mstatus sequencing,
  causes 1–7/11, cause 2 for taken misaligned control transfers, cause 1 fetch faults, `mtvec==0`
  unhandled stop.
- Interrupts: sampling between instructions (`mstatus.MIE & mie & mip`), lowest-line priority,
  runner-injected lines OR-ed with device levels; WFI suspend/wake/deadlock state; HALT status `a0`.
- Bus: 4 MiB RAM at 0, `Device` regions with map validation, typed device access, `Memory` trait,
  little-endian 8/16/32-bit accesses, access faults; `TestDevice` write recorder + IRQ lines.
- Public API: `Machine::{step, run_until, gpr/set_gpr/gprs, pc/set_pc, instr_count, state, bus,
  csr/set_csr, set_irq_line, wake_condition}`, deep `Clone` snapshots; `State`, `StepResult`,
  `RunStop`, `RunReport`.
- 168 conformance vectors (alu 42, control 23, memory 23, system 59, bus 21) + 1 doctest;
  `Cpu/README.md` documents the API, the nine pinned interpretations and the commands.
- `Cargo.lock` for the workspace (only `vcpu`).

### Audited — S1 verification pass (2026-12-08)

- Re-verified the S1 brief against ground truth in a fresh session instead of re-implementing it:
  `Cpu/src/*` is byte-identical to `3366e43` (`git diff -- Cpu/src` empty), the DoD gate passes 4/4,
  and the suite is 168 vectors + 1 doctest.
- Added five conformance vectors for clauses the panel found untested: `CSRRC` with `rs1 = r0`,
  the `CSRRSI` set path (`uimm4 != 0`), `CSRRCI` with `uimm4 = 0`, the U-format reserved bit 20 on
  `AUIPC` (previously covered only through `LUI`), and a device mapped exactly at `ram_size()` —
  the RAM→VRAM adjacency `MEMORY-MAP.md` §1 depends on.
- Mutation-checked the adjacency vector: `base < ram.size()` → `<=` panics at
  `Cpu/tests/bus.rs:48` (the `map(..).unwrap()`); the mutation was reverted and the tree verified
  clean.
- Documented the honest limit of the two CSR no-write vectors: v1 CSR writes are value-idempotent
  (`old & !0 == old`), so they pin `rd = old` rather than the suppressed write itself.
- Panel: R1/R2/Q1/Q2 APPROVED, R1 and R2 re-reviewed APPROVED on the new vectors; one fresh
  confirmation lane returned CHANGES_REQUESTED on EOL count drift (docs said 163), fixed here.

### Fixed — S1 panel (2026-12-08)

- `run_until` could spin forever when a guest traps into an `mtvec` outside RAM (fetch fault →
  same `mtvec`, no instruction fetched): the budget now counts machine steps (fetch attempt,
  faulted fetch, interrupt entry, WFI-wake retire), while `RunReport::executed` stays fetch-only.
  Found by the R2 lane, fixed, regression-tested and re-reviewed APPROVED.

### Changed — S0 revision (2026-12-08)

- Contract v1 revised after the 4-lane S0 panel (ADR-0002): `li/la` expand via `LUI`+`ORI`;
  control-transfer alignment traps are cause 2; `EBREAK`+`mtvec==0` stops the runner; `WFI`
  wake/deadlock rules pinned; `HALT` carries a full 32-bit status; `a1` is a secondary result
  register; `--base` biases labels; loader enforces class caps.
- Memory map: kernel stack `0x000E_0000–0x000E_FFFF` (top `0x000F_0000`), separate trap stack
  `0x000F_0000–0x000F_FFFF` (top `0x0010_0000`), heap 384 KiB; tick counts retired CPU instructions.
- ABI: syscalls 16–19 (`readdir`, `console_clear`, `meminfo`, `gpu_upload_shader`), `gpu_submit`
  PRESENT flag, `ps` fixed 32-byte records; absolute `/name` paths; no argv in v1.
- OS: single `_start` from `rt0-kernel.s`, staged init (S6a/S6b/S7a/S7b), fd 1 mirrored to both
  consoles, 8×16 font asset, VBFS `reserved u32`, spawn header/slot validation.
- Language: `sizeof`/`alignof` are grammar special forms; spark v1 is straight-line arithmetic only;
  `PACK` converts 16.16 channels internally; spark math uses 64-bit intermediates with 32-bit store.
- Sessions: S4/S6/S7 split into S4a/S4b, S6a/S6b, S7a/S7b (11 build sessions + S9 buffer);
  every DoD gate made constructible (temp dirs, expected-exit wrapping, fixtures, all app runs).

### Added — S0 (planning, 2026-12-07)

- `docs/NORTH-STAR.md` (draft for founder sign-off) and `docs/ROADMAP.md`.
- Frozen v1 contracts: `docs/specs/ISA.md`, `docs/specs/MEMORY-MAP.md`,
  `docs/specs/ABI.md`, `docs/specs/LANGUAGE.md`, `docs/specs/OS.md`.
- Session briefs S1–S9 in `docs/sessions/`, each with a runnable DoD and kickoff prompt.
- `docs/adr/0001-stack-decisions.md` recording the S0 architecture decisions.
- File-based memory skeleton: `state/session-state.json`, `state/handoff/`,
  `docs/activeContext.md`, `scripts/gates/task-gate.sh`.
- Workspace scaffold: root `Cargo.toml`, area directories with ownership READMEs.
