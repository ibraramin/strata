# Active context — VL Stack

## Current

- **S6b complete: V-OS syscalls + shell.** The frozen syscall table 0–19 is live
  (`OS/kernel/syscall.vl`): `exit`/`write`/`read_key`/`yield`/`sleep`/`spawn`/`wait`/`time`/
  `alloc`/`free`/`getpid`/`ps`/`console_clear`/`meminfo` are functional; `open`/`read`/`close`
  return staged errors (VBFS is S7a) and `gpu_submit`/`gpu_upload_shader` return `-EINVAL` (driver is
  S7a). `ECALL` (cause 11) dispatches through the trap handler, which advances `mepc` by 4;
  `read_key`/`wait` block by leaving `mepc` on the `ecall` and re-executing on wake, `sleep`
  completes eagerly with a deadline.
- **Keyboard**: `vdev::Keyboard` (`0x0070_2000`, 256-byte queue, IRQ 1, IRQ_ACK) is mapped in every
  boot; `vrun run --keys "…"` preloads it (`\n \t \r \0 \\ \xNN`), the corpus understands
  `<name>.keys`, and `tests/conformance/keyboard.s` pins the register rules.
- **Scheduler**: WAITING/ZOMBIE are in use (block/wake/exit/reap), the frozen PCB is unchanged
  (wait kind + sleep deadline live in two parallel heap arrays), and the S6a switch log is gone.
- **Shell** (`OS/apps/shell.vl`, pid 1, slot 0): `v-os> ` prompt, `help ps clear time echo mem ls
  run <app> <app> exit`; `ps` shows `pid state slot exit name`, `mem` proves an alloc/free
  round-trip, `run` joins a live instance on `-EBUSY`, `exit` → `goodbye` + `HALT(0)`.
- **Apps**: `libv.vl` (syscall wrappers/formatting/strings/panic), `shell` (slot 0), `demo`
  (slot 5, pre-spawned at boot, fd-2 banner + `sleep`/`yield` lines, `exit(0)`), `crash` (slot 6,
  `EBREAK` → real `PANIC: trap`, runner exit 1). `ticker` and the S6a `lib.vl` are removed.
- Gate 10/10 on the final tree (boot `steps=75811242 exit=0`; panic `steps=23870477 exit=1`);
  workspace 506 passed + 1 ignored; clippy clean; corpus 11/11; both runs byte-identical over three
  repetitions; `s6b-boot.png` sha256 `dbb0902f…e995efa`, `s6b-panic.png` sha256 `b90c87fa…4da3a0`,
  @vision PASS on both.
- **Next:** S7a — disk/FS/VBFS + the GPU driver. Fresh session, paste the kickoff from
  `docs/sessions/S7a-disk-fs-gpu-driver.md`.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S2) `vasm`/`vdev` stay `no_std` + `alloc`, zero deps; `.include` only through `IncludeResolver`.
- (S2) `li`/`la` = `LUI`+`ORI`; layout is a size fixpoint.
- (S3) `vlang` library is I/O-free; imports via injected `SourceProvider`; deterministic dumps.
- (S4a) Spill-all codegen (`frame = 40 + 4·nregs`), ABI §2 calls, typed sub-word accesses.
- (S4b) Aggregates are memory-only; copy-on-assign via `__memcpy`; typed loads/stores.
- (S5) vgpu is two devices (`Vram` + `Gpu`); `Bus::split_mut` is the runner hook; SUBMIT drains
  synchronously; spark work never advances MTIME.
- (S6a) Trap frame = 33 words (`x0`–`x31` + `mepc`) matching OS §3 `saved_frame[33]`; the stub
  always restores a PCB frame (the interrupted one is copied first) or idles on null.
- (S6a) Kernel preludes are `include_str!`-embedded (`rt0-kernel.s`, `OS/boot/trap.s`, `mem.s`);
  `trap_entry` must never sit at address 0 (`mtvec == 0` = no handler).
- (S6a) Heap header = `{size_and_magic (0xA5 top byte | 24-bit size incl. header), next}`; min
  block 12 B; split when the remainder ≥ 12; free coalesces next then previous; magic mismatch
  panics.
- (S6b) Completed syscalls write `frame[4]` and advance `frame[32]` by 4; `read_key`/`wait` block
  with `mepc` on the `ecall` and re-execute on wake; `sleep` completes eagerly + a deadline.
- (S6b) Wait kind/deadline are two 8-entry heap arrays beside the frozen PCB; wake by kind on
  keyboard IRQ / child exit / timer deadline (wrap-safe compare).
- (S6b) `exit` frees the slot (zombies do not occupy it) and leaves the PCB ZOMBIE for `wait`;
  `wait` requires `parent == caller`, else `-ECHILD`.
- (S6b) `OS/build.sh` embeds each app's complete `.vbin`; `spawn_path` re-validates magic/version/
  load/entry/size like the future FS loader, and reads the header with byte loads (embedded blobs
  are string literals, not word-aligned).
- (S6b) Boot spawns shell (pid 1) + demo (pid 2), the demo parented to the shell: `run demo` joins a
  live instance and reaps a stale zombie before spawning (the smoke's second demo reuses pid 2).
- (S6b) `ticker` and the direct-UART `lib.vl` are removed; `apps/libv.vl` is the only app runtime.
- (S6b) Console blits use address accumulators (two-word scroll), which took the smoke from ~190 M
  to ~76 M steps; the shell `help` is three compact lines for the same budget reason.
- (S6b) Unknown syscall numbers return `-EINVAL` (a legal app action must not panic the kernel).
- (S6b) `ps` writes ABI §3's 32-byte record (pid@0, state@4, name@8, slot@24, exit@28) and the shell
  self-checks it with a sentinel fill (`ps: layout ok`), mutation-verified against the old 16/20 bug.

## In progress

- Nothing. S6b is closed; S7a has not started.

## Next up (in order)

1. S7a disk/FS/GPU driver (`docs/sessions/S7a-disk-fs-gpu-driver.md`) → S7b apps (paint, plasma,
   snake, vtext).
2. S8 wasm exhibit → S9 buffer/hardening (register allocator, raster fast path, console scroll
   cost, word-wise `__memcpy`).

## Blockers

- None. Founder action: `docs/NORTH-STAR.md` "Current stage" still says S1 (founder-owned; agents
  must not edit it).

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev`/`vgpu` are too; `vlang`'s library has no
  I/O and file handling lives in its bin and `vrun`; the kernel is V-lang + two asm shims.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
