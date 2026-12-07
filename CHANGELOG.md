# Changelog

All notable changes to this project are documented here.
Format: Keep a Changelog. Versioning: 0.x until the showcase is frozen.

## [Unreleased]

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
