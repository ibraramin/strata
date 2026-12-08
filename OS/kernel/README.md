# OS/kernel — V-OS S6a kernel

The kernel is V-lang; the only assembly is `Language/runtime/rt0-kernel.s` (entry) and
`OS/boot/trap.s` (trap entry/exit + machine-register helpers), both composed automatically by
`vrun lang build --rt0=kernel` (ABI §4, OS.md §1–§2). Build with `bash OS/build.sh`; run with
`vrun run build/kernel.vbin`.

## Boot (OS.md §2 S6a row)

`_start` → `#[entry] fn kmain()` (`main.vl`), never returns:

```
uart_init → fb_init → console_init → trap_init → mem_init → timer_init
          → kbd_init (stub) → sched_init → scheduler_run
```

Each step may panic. The boot log is mirrored to UART and fbcon; the two embedded apps are then
preempted by the timer, which is the session's visible result.

## Modules

| File | Responsibility |
|---|---|
| `main.vl` | `kmain`, the init order, the `kbd_init` no-op stub (the keyboard device at `0x0070_2000` is not mapped until S6b) |
| `console.vl` | UART TX + fbcon 80×30; every write goes to both (fd-1 mirroring becomes the default once syscalls exist). Cursor: 1 px underline on the cell's last pixel row |
| `font.vl` | glyph lookup (`font_glyph`) over `OS/font/font.vl`; control codes/DEL render as `?` |
| `panic.vl` | disable IRQs, fill VRAM dark red `0xFF000080`, `PANIC: …` on both consoles, `HALT(1)` |
| `mem.vl` | first-fit heap over `0x0008_0000–0x000D_FFFF` (384 KiB) |
| `timer.vl` | MTIME/MTIMECMP/CTRL; 10-tick slice arming and ack |
| `trap.vl` | `trap_init` (mtvec + `mscratch = 0x0010_0000`) and the cause dispatch `trap_handler` |
| `sched.vl` | heap-resident PCBs, embedded app load/spawn, round-robin `sched_tick`, first entry, idle |

## Trap path (`OS/boot/trap.s` + `trap.vl`)

- A trap swaps `sp` with `mscratch` (the trap stack top `0x0010_0000`), saves a 33-word frame,
  calls `fn trap_handler(frame: *u32) -> *u32`, then restores the frame the handler returns and
  `MRET`s. Interrupts are disabled for the whole handler.
- Frame layout (33 words = exactly OS.md §3 `saved_frame[33]`): word *i* = register `x_i`
  (`x2` = interrupted `sp`), word 32 = `mepc`.
- Dispatch: timer IRQ 0 (`0x8000_0000`) → ack MTIMECMP = MTIME + 10 → `sched_tick(frame)`.
  Every other cause (faults, ECALL/EBREAK, keyboard/GPU IRQ lines) is fatal: `panic_trap` prints
  cause/`mtval`/`pc` and `HALT(1)` (OS.md §11). ECALL is unused in S6a (S6b owns syscalls).
- The handler always returns a **process** frame (the interrupted process's own frame is copied
  into its PCB first); returning null enters the assembly idle loop (`wfi` on the kernel stack,
  interrupts enabled), which is unexercised while the two embedded apps are always READY.
- v1 has no nested-trap guard: a fault inside the handler swaps onto the interrupted process's
  stack (mscratch still holds the interrupted sp), overwrites it from the top and panics; it cannot
  resume a corrupted process either way.

## Timer and scheduling

- Tick model: 50,000 retired CPU instructions per tick (MEMORY-MAP §5); a slice is 10 ticks =
  500,000 instructions. `timer_init` enables the timer and `mie` bit 0 but leaves `mstatus.MIE`
  clear; interrupts start when `scheduler_run` arms the first slice and `__enter_frame` MRETs into
  the first process.
- PCB (OS.md §3 order): `pid, state, slot, name[16], stack_top, saved_frame[33], exit_code,
  parent`. `slot` is the slot index 0–7 (base = `0x0010_0000 + slot·64 KiB`).
- States: FREE 0, READY 1, RUNNING 2, WAITING 3, ZOMBIE 4. Only READY/RUNNING/FREE are used in
  S6a; WAITING/ZOMBIE/syscall-driven yields arrive with S6b.
- Round-robin: on each tick the running PCB is saved and marked READY; the next READY pid after
  `CURRENT` (wrapping 1..=8) becomes RUNNING. The first 10 switches are logged as
  `switch <old> -> <new>` — the transcript's preemption evidence.

## Heap

- One first-fit free list over `0x0008_0000–0x000D_FFFF`, 4-byte aligned payloads. Blocks start
  with an 8-byte header: `size_and_magic` (top byte `0xA5`, low 24 bits = size including header)
  and `next` (free-list link; 0 = end). Minimum block 12 B; a block is split only when the
  remainder can hold another minimum block; `free` inserts in address order and coalesces with
  the next and previous neighbours. Every walk checks the magic and panics on mismatch.
- `mem_init` runs a deterministic self-test (three fragments freed to force both coalescing
  directions, then the largest possible payload must be allocatable again) and prints
  `heap: 393216 bytes` / `heap ok: first-fit, split, coalesce`.
- OOM returns null; `alloc(0)` yields a minimum block. No reclamation of process memory beyond
  `free` (OS.md §5); no locking because there is exactly one kernel thread.

## Console

- 80×30 cells of 8×16 on 640×480, white on `#101018`. There is **no text-grid buffer** (v1 statics
  cannot be arrays): glyphs live only in VRAM, so scrolling shifts all 480 pixel rows up by 16 and
  clears the bottom band, and redrawing a cell means painting its 128 pixels from the font table.
- Cursor erase repaints the cell's last pixel row with the background, which also hides the bottom
  row of the glyph under the cursor (only `_` is affected); documented in `console.vl` rather than
  papered over.
- The embedded apps print through UART MMIO until S6b's syscall layer provides the fd-1 mirror,
  so the screenshot shows the kernel log + the switch lines, while the transcript contains both
  app output and the kernel log.

## Embedded apps (S6a only)

`OS/build.sh` builds `OS/apps/{demo,ticker}.vl` at their fixed slot bases and generates
`OS/build/gen/embedded.vl` (gitignored): each app image payload as one V-lang string literal plus
its entry/size. `sched_init` copies each payload into its slot (`__memcpy`) and spawns it with
`stack_top = slot_base + 64 KiB`:

| App | Slot | Base | Behaviour |
|---|---|---|---|
| `demo` | 5 | `0x0015_0000` | prints `demo 0..2` (burning ~3.3 M instructions between lines) then `HALT(0)` — the run exit |
| `ticker` | 7 | `0x0017_0000` | prints `tick <n>` forever (~1.8 M instructions per line); stopped by demo's HALT |

Both are interim scaffolding: S6b adds syscalls/shell and S7a loads real apps from VBFS, removing
these two (OS.md §3).

## Known S6a limits

- The boot-time screen clear paints 307,200 pixels one `mmio_write32` at a time (~100 instructions
  per pixel under spill-all codegen), which is most of the 55.4 M-step run. Correct and
  deterministic, but a GPU FILL/driver path (S7a) or a word-loop fast path (S9) is the obvious fix.
- Switch logging inside the IRQ handler repaints ~14 cells and costs ~180 k instructions per line,
  so the first 10 slices are shorter than a process's own burn; capped at 10 lines on purpose.
- No preemption while the kernel itself runs (interrupts stay disabled until the first process
  entry); kernel code is expected to be bounded/panicking, not long-running.
- Panic is reachable only from trap/memory/scheduler failures in S6a; the S6b `crash` app is the
  scripted exercise.
