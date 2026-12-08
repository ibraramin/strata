# OS/ — V-OS sources

The V-OS sources — written in V-lang (assembly only for `boot/` and the `Language/runtime/`
shims). Drivers, the shell and the real app set arrive in S6b/S7a; S6a ships the kernel plus the
two embedded apps it boots. Contract: `docs/specs/OS.md` (frozen end state); machine contracts in
`docs/specs/` (ISA, MEMORY-MAP, ABI, LANGUAGE).

## Build

```
bash OS/build.sh        # → build/apps/{demo,ticker}.vbin, OS/build/gen/embedded.vl, build/kernel.vbin
```

`OS/build.sh` anchors itself to the repo root, builds the embedded apps at their fixed slot bases,
generates `OS/build/gen/embedded.vl` (the app payloads as V-lang string literals for this no-FS
stage), then builds the kernel with `vrun lang build OS/kernel/main.vl --rt0=kernel --base 0`.
Outputs land only under `build/` (artifacts) and `OS/build/gen/` (generated source); both are
gitignored. Run it with `vrun run build/kernel.vbin [...]` (gitignored artifacts may be rebuilt any
time).

## Layout (actual, S6a)

| Path | Role |
|---|---|
| `boot/trap.s` | trap entry/exit (33-word frame, `mscratch` stack swap, MRET) + machine-register helpers (`__set_mscratch`, `__install_trap_vector`, `__set_mie`, `__disable_irq`, `__get_mcause`, `__get_mtval`, `__enter_frame`, `__enter_idle`) |
| `kernel/main.vl` | `#[entry] kmain`: the OS.md §2 S6a init order, `kbd_init` stub, `scheduler_run` |
| `kernel/console.vl` | UART (fd 1 side) + fbcon 80×30, scroll, cursor; every kernel write mirrors to both |
| `kernel/font.vl` | glyph lookup into the 8×16 asset |
| `kernel/panic.vl` | dark-red screen + `PANIC:` line on both consoles + `HALT(1)` |
| `kernel/mem.vl` | first-fit heap over `0x0008_0000–0x000D_FFFF` (384 KiB), 8-byte headers with guard magic, split + coalesce |
| `kernel/timer.vl` | MTIME/MTIMECMP/CTRL, 10-tick slice arming/ack |
| `kernel/trap.vl` | `trap_init` (mtvec + mscratch) and the cause dispatch (`trap_handler`) |
| `kernel/sched.vl` | heap-resident PCBs (OS.md §3), embedded app load/spawn, round-robin `sched_tick`, first entry + idle |
| `font/` | the 8×16 96-glyph asset (`font.vl`, generated), provenance + `gen_font.py` |
| `apps/` | `lib.vl` (putc/puts/put_u32/burn) + the embedded `demo`/`ticker` apps |
| `build/gen/` | generated sources (gitignored) |

`drivers/`, `lib/` and the disk/shell modules arrive in S6b/S7a per the OS.md §2 stage table.

## Stage table (OS.md §2; `kmain` order is the end state, staged)

| Stage | Status | Adds |
|---|---|---|
| S6a | **this session** | `uart_init → fb_init → console_init → trap_init (mtvec, mscratch=0x0010_0000) → mem_init → timer_init → kbd_init (stub) → sched_init → embedded demo/ticker → scheduler_run` |
| S6b | pending | `+ syscall_init`, embedded `shell_spawn`, embedded `crash` |
| S7a | pending | `+ gpu_init, disk_init, fs_init`, shell loads apps from VBFS |
| S7b | pending | `+ GPU shader upload path`, complete app set |

## S6a interim deviations (removed at later stages; recorded in the session handoff)

- **No syscalls yet** (S6b): the embedded apps print by writing UART `TX` directly
  (`mmio_write8(0x0070_1000, c)`). fd-1 mirroring to fbcon arrives with the syscall layer, so the
  framebuffer console shows the kernel log and scheduler switches, while the transcript shows both
  the kernel log and the app lines.
- **No `exit`** (S6b): the demo calls `HALT(0)` after its prints, which ends the run cleanly
  (`vrun` exit code 0). The ticker app is infinite and is stopped by that `HALT`.
- **Keyboard is a stub**: `kbd_init` touches nothing; the device at `0x0070_2000` is not mapped
  until S6b (`--keys` remains a rejected frozen flag).
- **No disk/FS/GPU drivers** (S7a): the two apps are embedded into the kernel image as string
  literals and copied into their slots at boot (OS.md §3's FS-based `spawn` replaces this).
- **Ticker slot**: `ticker` is an S6a-only test app at slot 7 (`0x0017_0000`); `demo` keeps slot 5
  (`0x0015_0000`, OS.md §3). The panic path exists and is exercised by the S6b `crash` app.
