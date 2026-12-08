# OS/ — V-OS sources

The V-OS sources — written in V-lang (assembly only for `boot/` and the `Language/runtime/`
shims). S6b ships the kernel with the frozen syscall table, the keyboard driver, the pid-1 shell
and three embedded apps. Contract: `docs/specs/OS.md` (frozen end state); machine contracts in
`docs/specs/` (ISA, MEMORY-MAP, ABI, LANGUAGE).

## Build

```
bash OS/build.sh        # → build/apps/{shell,demo,crash}.vbin, OS/build/gen/embedded.vl, build/kernel.vbin
```

`OS/build.sh` anchors itself to the repo root, builds the embedded apps at their fixed slot bases,
generates `OS/build/gen/embedded.vl` (each app's complete `.vbin` — header included — as one
V-lang string literal plus its entry/size consts), then builds the kernel with
`vrun lang build OS/kernel/main.vl --rt0=kernel --base 0`. Outputs land only under `build/`
(artifacts) and `OS/build/gen/` (generated source); both are gitignored.

The canonical smoke is committed (`tests/boot_smoke.keys` + `tests/boot_smoke.expect`, OS §10)
and re-run by `cargo test -p vrun --test smoke`; the same script by hand (ABI §5 `--keys`):

```
cargo run -p vrun -- run build/kernel.vbin --headless --max-instr 200000000 \
  --keys "help\nps\nrun demo\nexit\n" \
  --transcript /var/tmp/opencode/s6b/boot.txt --frame-out /var/tmp/opencode/shots/s6b-boot.png
```

The panic path is a second run with `--keys "run crash\n"` and a 50 M-step budget: the `crash` app
executes `EBREAK`, the kernel prints `PANIC: trap` and `HALT(1)`, so `vrun` exits **1**.

## Layout (actual, S6b)

| Path | Role |
|---|---|
| `boot/trap.s` | trap entry/exit (33-word frame, `mscratch` stack swap, MRET) + machine-register helpers (`__set_mscratch`, `__install_trap_vector`, `__set_mie`, `__disable_irq`, `__get_mcause`, `__get_mtval`, `__enter_frame`, `__enter_idle`) |
| `kernel/main.vl` | `#[entry] kmain`: the OS.md §2 S6b init order, then `scheduler_run` |
| `kernel/console.vl` | mirrored UART + fbcon 80×30 (fd 1), fbcon-only (fd 2), scroll, cursor, clear |
| `kernel/font.vl` | glyph lookup into the 8×16 asset |
| `kernel/panic.vl` | dark-red screen + `PANIC:` line on both consoles + `HALT(1)` |
| `kernel/mem.vl` | first-fit heap over `0x0008_0000–0x000D_FFFF` (384 KiB), 8-byte headers with guard magic, split + coalesce, `meminfo` accounting |
| `kernel/timer.vl` | MTIME/MTIMECMP/CTRL, 10-tick slice arming/ack |
| `kernel/trap.vl` | `trap_init` (mtvec + mscratch) and the cause dispatch (`trap_handler`): timer IRQ, keyboard IRQ, `ECALL` |
| `kernel/kbd.vl` | keyboard driver (`kbd_init` → `mie = 0b11`, ack, pop) |
| `kernel/syscall.vl` | syscalls 0–19, the embedded spawn table (`/shell`, `/demo`, `/crash`), boot spawns |
| `kernel/sched.vl` | heap-resident PCBs (OS.md §3), wait kinds/deadlines, round-robin switch, block/exit/reap, first entry + idle |
| `font/` | the 8×16 96-glyph asset (`font.vl`, generated), provenance + `gen_font.py` |
| `apps/libv.vl` | app-side syscall wrappers, `puts`/`put_u32`/`put_hex`, `strlen`/`streq`, `panic` |
| `apps/shell.vl` | pid 1, slot 0: `help ps clear time echo mem ls run <app> <app> exit` |
| `apps/demo.vl` | slot 5: prints `demo <pid> <n> t=<ticks>` with `sleep(1)`, then `exit(0)` |
| `apps/crash.vl` | slot 6: `EBREAK` → the kernel panic path |
| `build/gen/` | generated sources (gitignored) |

## Shell (OS.md §8, S6b subset)

`v-os> ` prompt, line input through blocking `read_key` (backspace + enter, echo to fd 1, no
history; the console treats byte 8 as backspace — step left and blank the cell — so editing is
visible on screen, OS §7), space-split into at most 4 arguments.

| Command | Behaviour |
|---|---|
| `help` | static command list |
| `ps` | syscall 15 dump: `pid state slot exit name` (free slots skipped), then `ps: layout ok` — a sentinel-fill self-check that the 32-byte record really covers ABI §3's fields (name NUL-padded at 8..24, slot at 24) |
| `clear` | syscall 17 → blank the text area |
| `time` | syscall 10, ticks since boot |
| `echo <args>` | print the arguments |
| `mem` | syscall 18 used/free, then an alloc/free round-trip that must restore the numbers |
| `ls` | syscall 16 (empty until VBFS lands in S7a) |
| `run <app>` | syscall 8 + 9: spawn `/app`, wait, print `exit <status>`; joins an already-live instance instead of failing on `-EBUSY` |
| `<app>` | alias for `run <app>` |
| `exit` | print `goodbye`, `HALT(0)` (pid 1 only) |

Unknown command → `unknown: <cmd>` (a bare token is tried as an embedded app first).

## Syscall stage table (ABI §3; full 0–19 table implemented)

| # | Name | S6b behaviour |
|---|---|---|
| 0 | `exit` | ZOMBIE + status; the slot is freed for reuse (the PCB itself stays ZOMBIE until `wait` reaps it, so the zombie keeps a table entry — never for pid 1); never returns |
| 1 | `write` | fd 1 mirrored UART+fbcon, fd 2 fbcon only, fd 0/3+ → `-EBADF` |
| 2 | `read_key` | pop one byte; blocks (WAITING) on an empty queue until IRQ 1 |
| 3 | `yield` | complete, then switch to the next READY process |
| 4 | `sleep` | complete now, WAITING until `time() >= now + ticks` (timer IRQ) |
| 5 | `open` | `-ENOENT` — VBFS lands in S7a |
| 6 | `read` | `-EBADF` |
| 7 | `close` | `-EBADF` |
| 8 | `spawn` | embedded `/shell`, `/demo`, `/crash` only; validates magic/version/load/entry/size and `stack_top == base + 64 KiB` (OS §3); slot busy → `-EBUSY`, unknown → `-ENOENT` |
| 9 | `wait` | reap a ZOMBIE child, block while it runs, `-ECHILD` for non-children |
| 10 | `time` | MTIME (ticks) |
| 11 | `alloc` | S6a first-fit heap; 0 on failure |
| 12 | `free` | coalescing free |
| 13 | `gpu_submit` | `-EINVAL` — the S7a driver owns the ring |
| 14 | `getpid` | CURRENT pid |
| 15 | `ps` | 32-byte records (`pid, state, name[16], slot, exit_code`) |
| 16 | `readdir` | 0 = end of list (empty until S7a) |
| 17 | `console_clear` | blank the framebuffer text area, home the cursor |
| 18 | `meminfo` | two u32s: used, free |
| 19 | `gpu_upload_shader` | `-EINVAL` — the S7a driver |

Unknown syscall numbers return `-EINVAL` without trapping.

## Stage table (OS.md §2; `kmain` order is the end state, staged)

| Stage | Status | Adds |
|---|---|---|
| S6a | done | `uart_init → fb_init → console_init → trap_init → mem_init → timer_init → kbd_init (stub) → sched_init → embedded apps → scheduler_run` |
| S6b | done | `+ syscall_init`, keyboard IRQ 1 + `--keys`, `spawn /shell` (pid 1) and the embedded `demo`, `spawn`/`wait`/`exit`, fd 1/2 console, shell, `crash` app |
| S7a | pending | `+ gpu_init, disk_init, fs_init`, shell loads apps from VBFS |
| S7b | pending | `+ GPU shader upload path`, complete app set |

## S6b interim deviations (removed at later stages; recorded in the session handoff)

- **No filesystem** (S7a): `open`/`read`/`close` return `-ENOENT`/`-EBADF`, `readdir` reports an
  empty list, and `spawn` resolves only the embedded images. `apps/libv.vl` already wraps every
  file syscall, so S7a changes the kernel, not the apps.
- **No GPU driver** (S7a): `gpu_submit`/`gpu_upload_shader` return `-EINVAL`.
- **`ticker` removed**: the S6a-only slot-7 app is gone; its preemption role is subsumed by the
  shell (pid 1) and the embedded demo (pid 2), and slot 7 is free per OS.md §3.
- **The demo is pre-spawned at boot** so the canonical smoke's `ps` shows both `shell` and `demo`
  (brief task 6). It is parented to the shell (pid 1), not the kernel, so the shell can `wait` for
  it: `run demo` joins a live instance, and it reaps a stale ZOMBIE instance of the app before
  spawning a fresh one (the canonical smoke's second demo reuses pid 2). Without that reap the
  zombie would hold one of the eight PCB entries for the whole boot (the table is a fixed
  8-entry allocation, not heap).
- **A run with no `--keys` cannot progress past the prompt**: the shell blocks in `read_key`, the
  scheduler idles on `WFI`, and the timer keeps waking it until the step budget ends the run
  (exit 1). Scripted runs must preload input (ABI §3, MEMORY-MAP §7).
