# Active context — VL Stack

## Current

- **S2 verified closed (audit, 2026-12-08).** The kickoff was one phase stale: S2 is committed at
  `c3d6649` (`vasm` + `vdev` + `vrun`, `hello, vcpu` transcript, 9-case corpus). Re-verified on a
  clean worktree: brief gate 7/7 (the recursive-delete setup slot replaced with `true` under
  harness policy), 240 workspace tests, clippy clean, transcript byte-exact, corpus 9/9,
  `Cpu`/`docs/specs` untouched.
- **S3 frontend WIP is uncommitted in the tree** (modified through 04:05, after the S2 commit):
  `Cargo.toml`/`Cargo.lock` add `Language/vlang`; untracked `Language/vlang/` (4,440 lines of `src/`
  at the 03:58 snapshot) + `tests/frontend/` (47 fixtures). At 03:58 the parser was implemented and
  unit-tested (65 library unit tests), `sema::check` was the only stub, the frontend suite failed
  9/10, and no `.expected`/`.ast` goldens existed. The writer is live: by 04:03 sema was replaced by
  a `check::run` implementation and the crate was mid-refactor (14 compile errors). Re-check
  `git status`/tests; do not trust the counts. Deliberately left uncommitted for S3.
- **Next:** S3 — resume the WIP. Fresh session, paste the kickoff from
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
- (S2 audit) Stale kickoff → verify the committed tree, don't rebuild; the uncommitted S3 WIP is a
  separate writer and is not folded into S2; audit commit is bookkeeping-only.
- (S2 audit) Workspace-wide gates are RED until S3 finishes (`vlang` frontend 9/10 fail); S2 evidence came from
  a clean worktree at `c3d6649`.

## In progress

- S3 frontend WIP (uncommitted): parser implemented; sema is being written by a live writer (mid-
  refactor at 04:03, crate not compiling); no `.expected`/`.ast` goldens. Do not commit as S2; do not
  trust the counts; do not expect workspace green.

## Next up (in order)

1. S3 frontend (resume the uncommitted WIP) → S4a backend core → S4b aggregates/exec → S5 GPU/spark.
2. S6a kernel core → S6b syscalls/shell → S7a disk/FS/GPU driver → S7b apps.
3. S8 wasm exhibit → S9 buffer/hardening.

## Blockers

- None. (The workspace is red only because the unfinished S3 WIP is in the tree.)

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev` are too — host I/O lives in `vrun`.
- The tree currently holds uncommitted S3 WIP; never `git add -A` before reviewing `git status`.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
