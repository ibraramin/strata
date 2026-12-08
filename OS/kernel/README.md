# OS/kernel — V-OS S6b kernel

The kernel is V-lang; the only assembly is `Language/runtime/rt0-kernel.s` (entry) and
`OS/boot/trap.s` (trap entry/exit + machine-register helpers), both composed automatically by
`vrun lang build --rt0=kernel` (ABI §4, OS.md §1–§2). Build with `bash OS/build.sh`; run with
`vrun run build/kernel.vbin --keys "…"`.

## Boot (OS.md §2 S6b row)

`_start` → `#[entry] fn kmain()` (`main.vl`), never returns:

```
uart_init → fb_init → console_init → trap_init → mem_init → timer_init
          → kbd_init → syscall_init → sched_init → spawn_boot_apps → scheduler_run
```

`spawn_boot_apps` (owned by `syscall.vl`, which owns the spawn table) spawns `/shell` as pid 1 —
a failure panics, because the machine is useless without it — then `/demo` (pid 2), both parented
on the shell's behalf (`spawn_path_from`, parent 0 for the shell itself, parent 1 for the demo) so
the shell is the only process that can `wait` for the demo. The demo runs at boot exactly as
S6a's did, now through syscalls; `run demo` joins a live instance, and it reaps a stale ZOMBIE
instance before spawning a fresh one.

## Modules

| File | Responsibility |
|---|---|
| `main.vl` | `kmain` and the init order above |
| `console.vl` | UART TX + fbcon 80×30; `console_putc` (fd 1, mirrored) and `console_putc_fb` (fd 2, framebuffer only); `console_clear` (syscall 17); cursor is a 1 px underline on the cell's last pixel row |
| `font.vl` | glyph lookup (`font_glyph`) over `OS/font/font.vl`; control codes/DEL render as `?` |
| `panic.vl` | disable IRQs, fill VRAM dark red `0xFF000080`, `PANIC: …` on both consoles, `HALT(1)` |
| `mem.vl` | first-fit heap over `0x0008_0000–0x000D_FFFF` (384 KiB); `mem_used_bytes`/`mem_free_bytes` back syscall 18 |
| `timer.vl` | MTIME/MTIMECMP/CTRL; 10-tick slice arming and ack; `timer_now` for `time`/`sleep` |
| `trap.vl` | `trap_init` (mtvec + `mscratch = 0x0010_0000`) and the cause dispatch `trap_handler` |
| `kbd.vl` | keyboard driver: `kbd_init` installs the final `mie` mask (timer bit 0 + keyboard bit 1), `kbd_ack` writes IRQ_ACK, `kbd_pop` reads COUNT before DATA |
| `syscall.vl` | syscall 0–19 dispatch, `-EINVAL` for unknown numbers, `ps`'s ABI §3 32-byte records (pid@0, state@4, name@8, slot@24, exit@28), the embedded spawn table + header validation, boot spawns |
| `sched.vl` | heap-resident PCBs, wait kinds/deadlines, round-robin switch, `sched_block`/`sched_exit`/`sched_reap`, first entry, idle |

## Trap path (`OS/boot/trap.s` + `trap.vl`)

- A trap swaps `sp` with `mscratch` (the trap stack top `0x0010_0000`), saves a 33-word frame,
  calls `fn trap_handler(frame: *u32) -> *u32`, then restores the frame the handler returns and
  `MRET`s. Interrupts are disabled for the whole handler.
- Frame layout (33 words = exactly OS.md §3 `saved_frame[33]`): word *i* = register `x_i`
  (`x2` = interrupted `sp`, `x4..x7` = `a0..a3`, `x30` = `sn`), word 32 = `mepc`.
- Dispatch (a table of three handled causes; everything else is fatal, OS.md §11):

  | Cause | Handler |
  |---|---|
  | `0x8000_0000` timer IRQ 0 | ack/arm `MTIMECMP = MTIME + 10`, wake due sleepers, rotate |
  | `0x8000_0001` keyboard IRQ 1 | `kbd_ack` (write 1), wake `read_key` waiters, rotate |
  | `11` `ECALL` | `syscall_dispatch(frame)`; the syscall layer owns the `mepc += 4` |
  | anything else | `panic_trap(cause, mtval, mepc)` → dark red, `PANIC: trap`, `HALT(1)` |

- The handler always returns a **process** frame (the interrupted process's own frame is copied
  into its PCB first); returning null enters the assembly idle loop (`wfi` on the kernel stack,
  interrupts enabled). The idle loop is now reachable: it is entered whenever every process is
  WAITING/ZOMBIE.
- `ECALL`'s `mepc` is the `ecall` itself (ISA §6). Blocking syscalls (`read_key`, `wait`) keep
  `mepc` on it so the process re-executes the syscall when it wakes; `sleep` completes eagerly
  (`a0 = 0`, `mepc += 4`) and stores a deadline, because re-executing it would restart the sleep.
- v1 has no nested-trap guard: a fault inside the handler swaps onto the interrupted process's
  stack (mscratch still holds the interrupted sp), overwrites it from the top and panics; it cannot
  resume a corrupted process either way.

## Timer and scheduling

- Tick model: 50,000 retired CPU instructions per tick (MEMORY-MAP §5); a slice is 10 ticks =
  500,000 instructions. `timer_init` enables the timer and `mie` bit 0 but leaves `mstatus.MIE`
  clear; `kbd_init` then sets `mie = 0b11`; interrupts start when `scheduler_run` arms the first
  slice and `__enter_frame` MRETs into the first process.
- PCB (OS.md §3 order): `pid, state, slot, name[16], stack_top, saved_frame[33], exit_code,
  parent`. `slot` is the slot index 0–7 (base = `0x0010_0000 + slot·64 KiB`). The frozen PCB is
  unchanged: the wait kind and sleep deadline live in two 8-entry heap arrays parallel to the
  table.
- States: FREE 0, READY 1, RUNNING 2, WAITING 3, ZOMBIE 4. `exit` frees the slot (a zombie no
  longer occupies it) but the PCB stays ZOMBIE until `wait` reaps it; `wait` requires
  `parent == caller` and returns `-ECHILD` otherwise. The shell reaps a stale ZOMBIE of an app
  before `run` spawns it, so the canonical smoke's second demo reuses pid 2 instead of leaving an
  orphan row.
- Round-robin: a switch saves the running PCB, marks it READY, and picks the next READY pid after
  `CURRENT` (wrapping 1..=8); with nothing READY, `CURRENT = 0` and the stub idles. `yield` is the
  same switch with the caller's frame already completed. The S6a first-10-switches log was removed
  in S6b: the shell transcript is the visible evidence now, and the log cost ~180 k instructions
  per line inside the IRQ.

## Heap

- One first-fit free list over `0x0008_0000–0x000D_FFFF`, 4-byte aligned payloads. Blocks start
  with an 8-byte header: `size_and_magic` (top byte `0xA5`, low 24 bits = size including header)
  and `next` (free-list link; 0 = end). Minimum block 12 B; a block is split only when the
  remainder can hold another minimum block; `free` inserts in address order and coalesces with
  the next and previous neighbours. Every walk checks the magic and panics on mismatch.
- `mem_init` runs a deterministic self-test (three fragments freed to force both coalescing
  directions, then the largest possible payload must be allocatable again) and prints
  `heap: 393216 bytes` / `heap ok: first-fit, split, coalesce`.
- The shell allocates its line/ps/meminfo/path buffers through syscall 11 and never frees them
  (it lives until the machine halts); the `mem` command additionally proves one alloc/free
  round-trip returns the accounting to the same numbers.
- `ps` self-checks its ABI §3 record: the shell fills its buffer with `0xEE` first, so an
  unwritten byte or a field at the wrong offset is detected (`ps: layout ok` / `ps: layout BAD`).
  Mutation-verified: moving `slot` back to offset 16 makes the shell print `ps: layout BAD` and
  show `4008636142` (`0xEEEEEEEE`) as the slot.

## Console

- 80×30 cells of 8×16 on 640×480, white on `#101018`. There is **no text-grid buffer** (v1 statics
  cannot be arrays): glyphs live only in VRAM, so scrolling shifts the text area up by 16 pixel
  rows and clears the bottom band, and redrawing a cell means painting its 128 pixels from the
  font table.
- Both blits use address accumulators and the scroll copies two words per iteration: a scroll is
  a 1.19 MB blit (~4–5 M instructions) and a full fill ~6 M, which is why the canonical smoke
  (~87 M steps, 5–6 scrolls) fits a 200 M budget and the panic run (~24 M) fits 50 M. A GPU fill
  (S7a) or a bulk-copy device is still the real fix for the S9 hardening list.
- fd 1 writes go to UART + fbcon; fd 2 writes are fbcon only (the demo prints one fd-2 line that
  appears in the screenshot but not in `--transcript`). Kernel logging uses fd 1. Byte 8
  (backspace) is handled by the console itself — step left and repaint the cell blank — so the
  shell's `\b space \b` sequence erases a glyph instead of drawing `?`.
- Cursor erase repaints the cell's last pixel row with the background, which also hides the bottom
  row of the glyph under the cursor (only `_` is affected); documented in `console.vl`.

## Panic path

`panic(msg)` / `panic_trap(cause, mtval, pc)` disable interrupts, fill the whole framebuffer dark
red (wiping the console), print `PANIC: …` on both consoles, then `HALT(1)` — the runner reports
exit code 1 (ABI §5). The S6b `crash` app reaches it through a real `EBREAK` (cause 3), so the
screenshot shows only the panic diagnosis: everything before the fill is deliberately gone.

## Embedded apps (S6b)

`OS/build.sh` builds `OS/apps/{shell,demo,crash}.vl` at their fixed slot bases and generates
`OS/build/gen/embedded.vl` (gitignored): each app's **complete `.vbin`** (24-byte header +
payload) as one V-lang string literal plus entry/size consts. `spawn_path` validates that header
at run time exactly like the future FS loader (OS.md §3) — magic/version, `load_addr` equals a
slot base, entry 4-byte aligned and inside the image, payload within 48 KiB − 24 — then copies
the payload into the slot and creates the PCB. The header must also agree with OS §3's fixed
`stack_top = base + 64 KiB`; a disagreement is `-EINVAL` (a bad `sp` would corrupt the kernel on
the first push). Embedded images live inside a string literal, so the header is read with byte
loads (`load_u32`) and app buffers are written with `store_u32` — a misaligned caller buffer is
honoured instead of trapping the kernel.

| App | Slot | Base | Behaviour |
|---|---|---|---|
| `shell` | 0 | `0x0010_0000` | pid 1, prompt loop, built-ins (`OS/README.md`) |
| `demo` | 5 | `0x0015_0000` | fd-2 banner, `demo <pid> <n> t=<ticks>` ×3 with `yield` + `sleep(1)` between lines, `exit(0)` |
| `crash` | 6 | `0x0016_0000` | prints a line, then `EBREAK` → the kernel panic |

Slot 7 is free (the S6a ticker was removed). `ticker.vl` and the S6a `lib.vl` (direct UART MMIO)
are deleted; `apps/libv.vl` is the app runtime now.

## Known S6b limits

- The console is pixel-painted: every scroll costs ~4–5 M instructions. Output-heavy apps (S7b)
  will want the GPU fill/blit path or a text-grid fast path (S9).
- `read_key` blocking is only exercised by a run whose queue empties *and* refills; a single
  scripted preload drains once. The no-keys case idles (WAITING shell + idle WFI + armed timer)
  until the budget ends the run with exit 1.
- The boot demo is parented to the shell, so its ZOMBIE is reaped by `run demo` (join or the
  pre-spawn reap) rather than by the kernel. If the shell never runs it, the zombie keeps one of the
  eight PCB entries (not heap) until then; S7a's FS loader makes boot spawns transient.
- No preemption while the kernel itself runs (interrupts stay disabled inside the handler); kernel
  code is expected to be bounded/panicking, not long-running.
- No nested-trap guard (see the trap path); a fault inside the handler cannot resume a process.
