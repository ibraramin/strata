# Tools/ — CLI

- `vrun/` — the single operator CLI (S2+): `asm`, `disasm`, `run`, `lang build`, `disk pack`,
  `test`. Owns all host I/O for the machine (files, transcripts, PNG output, optional window).
- Flags and exit codes are frozen in `docs/specs/ABI.md` §5.
- `run` drives the same step loop as the browser exhibit: CPU step → device IRQ sampling → GPU
  `process_pending` → tick accounting; deterministic ticks, no wall clock.
- Test gates are the per-session DoD commands; `vrun test` runs the assembly conformance corpus.

Rules: no machine semantics live here — the CLI is a thin, honest driver.
