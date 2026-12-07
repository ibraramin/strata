# Active context — VL Stack

## Current

- **S2 complete: assembler + CLI.** `Language/vasm` (two-pass fixpoint assembler, exact
  `li`/`la` = `LUI`+`ORI`, all v1 directives/pseudos, `--base` biasing, `.vbin` codec, disassembler
  round-trip, injected `.include` resolver, `file:line:col` diagnostics), `Drivers/` (`vdev`: UART
  transcript sink + deterministic instruction-derived timer with WFI fast-forward), `Tools/vrun`
  (`asm`/`disasm`/`run`/`test`, loader validation/caps, step loop handling HALT/trap/deadlock/budget,
  trace/transcript). `tests/asm/hello.s` prints `hello, vcpu`; the 9-case corpus is green.
- DoD gate 8/8 (7 brief commands + workspace clippy); workspace suite 240 tests (vcpu 168, vasm 36,
  vdev 19, vrun 15, doctests 2); 9/9 corpus cases. `Cpu/src` untouched; `docs/specs/*` untouched.
  Panel round 1 found and closed two real device defects: UART STATUS bit1 and the WFI time base;
  R1/R2 re-reviews APPROVED, Q1 APPROVED, Q2 evidence fixes re-reviewed.
- **Next:** S3 — V-lang frontend. Fresh session, paste the kickoff from
  `docs/sessions/S3-lang-frontend.md`.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S1) `run_until` budgets machine steps; `executed` counts fetches only; deep `Clone` snapshots.
- (S2) `vasm`/`vdev` stay `no_std` + `alloc`, zero deps; `.include` only through `IncludeResolver`.
- (S2) `li`/`la` = `LUI`+`ORI` (ORI omitted when low 12 bits are zero) — brief erratum honored;
  layout is a size fixpoint because forward labels decide the `ORI` size.
- (S2) Header: entry = `_start` or base; stack_top = `0xF0000` at base 0 else `base+0x10000`.
- (S2) Runner owns the step loop (timer synced per retired instruction); deadlock = suspended WFI
  with no armed+enabled timer visible to `mie` bit 0; exit codes 0/1/2 per ABI.
- (S2) UART = transcript sink (STATUS `0b01`, CTRL reset `0b11`); timer MTIME = retired instrs /
  `--tick-instrs` **plus a WFI tick offset** (the retired count is never falsified), level IRQ 0,
  both comparator halves re-arm.
- (S2) Corpus case = `<name>.s` + exact `.out` transcript + `.exit` code; 9 cases include timer-IRQ,
  timer-tick/time-base, and trap round-trip.

## In progress

- Nothing. S2 is closed; S3 has not started.

## Next up (in order)

1. S3 frontend → S4a backend core → S4b aggregates/exec → S5 GPU/spark.
2. S6a kernel core → S6b syscalls/shell → S7a disk/FS/GPU driver → S7b apps.
3. S8 wasm exhibit → S9 buffer/hardening.

## Blockers

- None.

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev` are too — host I/O lives in `vrun`.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
