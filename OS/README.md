# OS/ — V-OS sources

The kernel, drivers, shell, and apps — written in V-lang (assembly only for `boot/` shims).

- Contract: `docs/specs/OS.md` (frozen end state); machine contracts in `docs/specs/`.
- Build: `bash OS/build.sh` → `build/kernel.vbin`, `build/apps/*.vbin`, `build/disk.img`.
- Layout (target):
  - `boot/` — `trap.s` (kernel trap entry/exit + `__set_mscratch`); the kernel entry is
    `Language/runtime/rt0-kernel.s`
  - `kernel/` — main, console/fb, panic, mem, trap, sched, syscalls, fs, shell
  - `drivers/` — uart, timer, keyboard, gpu, disk
  - `lib/` — libv: syscalls, print/format, string helpers, GPU helpers
  - `apps/` — shell, paint, snake, plasma, vtext
  - `build/` — generated sources (embedded images, shader bytes) — gitignored under build/
- App slots are fixed at build time (OS.md §3); one app per slot, no relocation.
- Tests: scripted `--keys` runs + transcript greps + PNG captures (OS.md §10).

Rules: kernel/apps stay in V-lang; no host shortcuts that bypass the machine.
