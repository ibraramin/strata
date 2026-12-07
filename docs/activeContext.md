# Active context — VL Stack

## Current

- **S1 complete — vCPU core.** `Cpu/` (package `vcpu`) implements ISA v1: 32 GPRs, every opcode,
  traps/CSRs/IRQs, WFI/HALT, and a bus with 4 MiB RAM + `Device` regions + `TestDevice`. `no_std`,
  no `unsafe`, zero deps, deep `Clone` snapshots. 163 conformance vectors + 1 doctest; DoD gate
  4/4; 4-lane panel + fresh confirmation all APPROVED.
- **Next:** S2 — assembler + CLI (`vasm`, `vrun`, `vdev`). Fresh session, paste the kickoff from
  `docs/sessions/S2-assembler-cli.md`.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S1) `Device` absolute addresses + LE 16/32-bit defaults; `Memory` is the runner-injected RAM view.
- (S1) `Machine: Clone` is a deep snapshot (RAM + every device); no Rc/RefCell.
- (S1) `run_until` budgets machine steps so a fetch-fault trap loop terminates (`executed` stays
  fetch-only) — R2 panel fix, re-reviewed APPROVED.
- (S1) Nine spec interpretations pinned in `Cpu/README.md` §"v1 semantics notes" (HALT fields,
  taken-only control-transfer alignment check, `mtvec==0` records CSRs then stops, derived `mip`,
  alignment before access faults, region-crossing = access fault, `instr_count` = fetched words,
  WFI wake independent of `mstatus.MIE`, step budget).

## In progress

- Nothing. S1 is closed; S2 has not started.

## Next up (in order)

1. S2 assembler + CLI → `vasm` round-trip, `vrun` hello transcript, `.s` conformance corpus.
2. S3 frontend → S4a backend core → S4b aggregates/exec → S5 GPU/spark.
3. S6a kernel core → S6b syscalls/shell → S7a disk/FS/GPU driver → S7b apps.
4. S8 wasm exhibit → S9 buffer/hardening.

## Blockers

- None.

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic: S2 extends the bus/runner, it never forks the core.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
