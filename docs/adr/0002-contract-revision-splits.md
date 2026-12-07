# ADR-0002 — Contract v1 revisions + session splits (S0 panel)

- Status: Accepted (S0, 2026-12-08)
- Owners: orchestrator (author), founder (approver of the planning session)
- Supersedes: none; amends ADR-0001 and the v1 specs **before first implementation**

## Context

The S0 review panel (2 reviewer lanes + 2 requirements lanes) found contract-level defects that
would have forced S1/S2 to guess or bake wrong behavior into conformance vectors:

- `li/la` expanded via `ORI` with sign-extended immediates → wrong constants.
- Control-transfer misalignment had two possible causes (illegal instruction vs fetch fault).
- `HALT` exit mapping (`a0 & 0xFF`) contradicted the runner exit-code contract.
- `EBREAK` was both a trap and a runner abort; `WFI` deadlock had no implementable trigger.
- `a1` was declared "reads 0" while also being argument register 1.
- `--base` did not state that label values are biased.
- UART reset state contradicted itself; the conformance corpus was not gated.
- No room for the trap stack; duplicate `_start`; app path convention undefined; `ls/clear/mem`
  had no syscalls; `ps` had no name; spark upload and `vtext` argv had no channel; `sizeof` was
  unparseable; `PACK` color math was arbitrary; spark allowed constructs with no opcodes.
- Six session gates could not pass as written; S4/S6/S7 were 2.5–3× a single work-burst.

## Decisions

1. ISA: `li/la` = `LUI hi20` + `ORI lo12` (low half ≤0xFFF, so no sign bias); conformance
   asserts bits 11/27/31 and low-12=0x800. `LUI` takes the 20-bit upper-word value with no low-bit
   restriction.
2. ISA: control-transfer misalignment = cause 2, `mtval` = target, no dest write; fetch-time
   misalignment remains cause 1. `EBREAK` always traps; trap with `mtvec == 0` stops the runner with
   exit 1 ("unhandled trap"). `WFI` wake = `(mie & mip) != 0`; deterministic retire/wake rules and
   a static deadlock rule (no source can ever wake). `HALT` stops with full 32-bit status;
   runner exit = 0 iff `a0 == 0`.
3. ABI: `a1` is a secondary result register (ordinary caller-saved GPR). Loader enforces per-class
   size caps. `--base` biases labels/`.org`; disasm uses the header. `--headless` is default.
   Syscalls 16–19 added (readdir, console_clear, meminfo, gpu_upload_shader); `gpu_submit` gains a
   PRESENT flag; `ps` uses fixed 32-byte records with a PCB name field. Paths are absolute `/name`
   with no extension; no argv in v1 (`vtext` reads `/README`).
4. Memory: kernel stack `0x000E_0000–0x000E_FFFF` (top `0x000F_0000`); separate trap stack
   `0x000F_0000–0x000F_FFFF` (top `0x0010_0000`, `mscratch`); heap shrinks to 384 KiB. Tick counts
   retired **CPU** instructions only; spark does not advance time.
5. Kernel: single `_start` from `rt0-kernel.s`; no `OS/boot/boot.s`; trap stub installed from
   `kmain`. OS init is staged (S6a, S6b, S7a, S7b) toward the frozen end state.
6. Language: `sizeof`/`alignof` are EBNF special forms; spark v1 is straight-line arithmetic only;
   `PACK` converts 16.16 channels to 8-bit internally; spark arithmetic uses 64-bit intermediates
   (wrap on 32-bit store); the upload path is syscall 19.
7. Session slate split to keep each burst realistic: S4a/S4b, S6a/S6b, S7a/S7b → 11 build sessions +
   S9 buffer, calendar 4 weeks at 3 sessions/week. Gates fixed: temp dirs created, expected-failure
   steps wrapped, `sed` instead of `head` under pipefail, fixtures produced by tasks, all app runs
   gated, ABI contract clarifications for flags.

All revisions happen **before S1**, so the frozen v1 contracts stand as the implementation baseline;
no version bump is needed and no code existed to migrate. Future changes require a new ADR + bump.

## Consequences

- S1/S2 conformance vectors encode the corrected semantics (not the draft bugs).
- 12 sessions total (11 build + buffer); "few weeks" now means ~4 weeks, with a documented cut list.
- Spark is less expressive than the draft claimed (no branches); plasma is pure arithmetic and is
  cut list item #2 if the schedule slips.

## What would change these decisions

- If S4b/S6b overrun despite splits → drop structs (ADR-0001 escape) before touching the OS plan.
- If wasm32 proves unstable at S8 → native exhibit + recorded demo, after a new ADR.
