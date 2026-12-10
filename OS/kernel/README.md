# OS/kernel — V-OS S7a kernel

The kernel is V-lang; the only assembly is `Language/runtime/rt0-kernel.s` (entry) and
`OS/boot/trap.s` (trap entry/exit + machine-register helpers), both composed automatically by
`vrun lang build --rt0=kernel` (ABI §4, OS.md §1–§2). Build with `bash OS/build.sh`; run with
`vrun run build/kernel.vbin --disk build/disk.img --keys "…"`.

## Boot (OS.md §2 S7a row)

`_start` → `#[entry] fn kmain()` (`main.vl`), never returns:

```
uart_init → fb_init → console_init → trap_init → mem_init → timer_init → kbd_init
          → gpu_init → disk_init → fs_init → syscall_init → sched_init → shell_spawn
          → scheduler_run
```

`gpu_init` allocates the 128-entry ring; `disk_init` reports the image size; `fs_init` mounts
VBFS and **panics** on a missing/empty disk (`PANIC: disk: missing or empty`) or any invalid
image — bad magic/version/count, malformed/duplicate names, overlapping extents, non-zero
reserved words, unknown flag bits (`PANIC: fs: …`) — OS §11. `shell_spawn` (owned by
`syscall.vl`) loads `/shell` from the disk as pid 1; a failure panics, because the machine is
useless without it. There is no embedded app table any more: every app is a file in the disk
image, and `spawn` re-validates its header at run time (OS §3).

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
| `disk.vl` | PIO disk driver (MEMORY-MAP §8): LBA + CMD + STATUS + SECTOR_COUNT, `disk_load(lba)`, `disk_word`/`disk_byte` inside the loaded sector |
| `fs.vl` | VBFS v1 (OS §6): `fs_init` (superblock + table copy + entry validation), `fs_lookup`, `fs_entry_len`, `fs_copy`, `fs_open`/`fs_read`/`fs_close`/`fs_close_all`, `fs_readdir` |
| `gpu.vl` | GPU driver (OS §7): 128-entry heap ring, `gpu_submit` (records + optional PRESENT, CMD_HEAD/SUBMIT), `gpu_upload_shader` (PROG_SEL/LEN/ADDR/DATA), `gpu_scroll_up`/`gpu_ready` console-scroll fast path |
| `syscall.vl` | syscall 0–22 dispatch (incl. ADR-0004 `wait_gen`/`pid_gen`), `-EINVAL` for unknown numbers, `ps`'s ABI §3 32-byte records, spawn-from-disk validation, the boot shell spawn |
| `sched.vl` | heap-resident PCBs, wait kinds/deadlines, round-robin switch, `sched_block`/`sched_exit`/`sched_reap`, first entry, idle |
| `bytes.vl` | `load_u32`/`store_u32`: byte-wise little-endian access, safe on unaligned caller buffers |
| `errors.vl` | the ABI §3 error values shared by syscall/fs/gpu |

## Disk and filesystem (`disk.vl`, `fs.vl`)

- **Device contract** (MEMORY-MAP §8): synchronous PIO, 512-byte sectors; `CMD` 1 loads the
  addressed sector into the DATA window; an out-of-range LBA sets STATUS error and leaves the
  window unchanged; no IRQ. The runner always maps the device; `--disk FILE` supplies the bytes and
  no flag means 0 sectors (the missing-disk panic).
- **Mount**: the superblock must be `"VBFS" | version 1 | count ≤ 64`; the table is copied into
  kernel memory with `mem_alloc(64 * 32)`; every entry is checked (non-empty NUL-terminated name,
  `base_lba ≥ 5`, `byte_len` inside `(sectors - base) * 512`). A failure panics before the shell
  exists, so a corrupt disk can never run.
- **I/O**: `open` takes an absolute `/name` and read-only flags 0, returns fd 3..18 from a
  16-entry kernel descriptor table (owner pid recorded). `read` copies a byte range through the
  DATA window (one sector load per 512-byte span) and advances the descriptor; `0` is EOF.
  `close` frees it; `exit` frees the caller's fds first, so a killed app leaks nothing. `readdir`
  returns the index-th name (length; bytes copied up to the caller's buffer length).
- **Spawn** (`syscall.vl`): looks the file up, reads the 24-byte header into a heap scratch,
  validates magic/version, `load_addr == slot base`, the 48 KiB − 24 payload cap, `entry` aligned
  and inside the image, `stack_top == base + 64 KiB`, and that the file really holds
  `24 + size` bytes; checks the slot, copies the payload straight into the slot, then creates
  the PCB (so a copy failure returns `-EINVAL` without leaking a PCB; a full table is then
  `-ENOSPC` with bytes left in the free slot). Interrupts are
  disabled inside the trap handler, so the new process cannot run half-copied.

## GPU driver (`gpu.vl`)

- `gpu_init` allocates `128 × 32 B` from the kernel heap, writes RING_BASE/RING_SIZE and resets
  CMD_HEAD. `HEAD` is a monotonic counter; the ring index is `HEAD & 127`, so wrap-around stays
  correct and `HEAD − TAIL ≤ 128` is structural (a submit larger than the ring is `-EINVAL`).
- `gpu_submit(records, count, flags)` copies each 8-word record with byte-safe loads (an app buffer
  need not be word-aligned), appends `{op = 6 (PRESENT), 0…}` when `flags` bit0 is set, writes
  CMD_HEAD and SUBMIT. The runner drains the ring right after the storing instruction retires
  (MEMORY-MAP §3), so the frame is complete when the syscall returns; the device's CMD_TAIL equals
  HEAD between submits.
- `gpu_upload_shader(slot, program, len)` selects the spark slot, writes LEN, then ADDR/DATA per
  byte (the frozen window; ADDR never auto-increments). Lengths >4096 or slots >3 are `-EINVAL`.
  `gputest` uploads a 3-instruction constant-colour program and shades a rect with it — the
  end-to-end proof that program memory reaches the VM; S7b's plasma compiles real shaders.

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
  interrupts enabled). The idle loop is reachable whenever every process is WAITING/ZOMBIE.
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
  before `run` spawns it.
- Round-robin: a switch saves the running PCB, marks it READY, and picks the next READY pid after
  `CURRENT` (wrapping 1..=8); with nothing READY, `CURRENT = 0` and the stub idles. `yield` is the
  same switch with the caller's frame already completed.

## Heap

- One first-fit free list over `0x0008_0000–0x000D_FFFF`, 4-byte aligned payloads. Blocks start
  with an 8-byte header: `size_and_magic` (top byte `0xA5`, low 24 bits = size including header)
  and `next` (free-list link; 0 = end). Minimum block 12 B; a block is split only when the
  remainder can hold another minimum block; `free` inserts in address order and coalesces with
  the next and previous neighbours. Every walk checks the magic and panics on mismatch.
- `mem_init` runs a deterministic self-test (three fragments freed to force both coalescing
  directions, then the largest possible payload must be allocatable again) and prints
  `heap: 393216 bytes` / `heap ok: first-fit, split, coalesce`.
- S7a adds two permanent allocations: the FS table (2 KiB) and the GPU ring (4 KiB). The shell
  allocates its line/ps/meminfo/path/name/IO buffers through syscall 11 and never frees them (it
  lives until the machine halts); `mem` still proves one alloc/free round-trip restores the
  accounting.

## Console

- 80×30 cells of 8×16 on 640×480, white on `#101018`. There is **no text-grid buffer** (v1 statics
  cannot be arrays): glyphs live only in VRAM, so scrolling shifts the text area up by 16 pixel
  rows and clears the bottom band, and redrawing a cell means painting its 128 pixels from the
  font table.
- Scrolling is one GPU ring submit (`gpu_scroll_up` in `gpu.vl`): a full-width SPRITE of the
  640×464 text area up 16 rows plus a FILL of the bottom band plus PRESENT. Before `gpu_init`
  publishes the ring, `fb_shift_up_cpu` (the old two-words-per-iteration pixel loop, ~4–6 M
  instructions per 1.19 MB blit) is the fallback; a full fill is also ~6 M. Measured with
  `target/release/vrun` (steps are profile-independent): the canonical boot smoke went from
  228,949,384 to 57,382,277 steps, `hexdump /README` from 435,438,137 to 57,987,435 steps
  (delta 377,450,702), and the wasmkeys script (`help`/`ls`/`cat /README`/`exit`) from
  fetched 220,884,459 to fetched 37,880,076 — all with byte-identical framebuffer PNGs
  (raw RGBA sha256 `03b7ea3b…6b96b` for the wasmkeys script) and transcripts.
- fd 1 writes go to UART + fbcon; fd 2 writes are fbcon only. Kernel logging uses fd 1. Byte 8
  (backspace) is handled by the console itself — step left and repaint the cell blank — so the
  shell's `\b space \b` sequence erases a glyph instead of drawing `?`.
- Cursor erase repaints the cell's last pixel row with the background, which also hides the bottom
  row of the glyph under the cursor (only `_` is affected); documented in `console.vl`.

## Panic path

`panic(msg)` / `panic_trap(cause, mtval, pc)` disable interrupts, fill the whole framebuffer dark
red (wiping the console), print `PANIC: …` on both consoles, then `HALT(1)` — the runner reports
exit code 1 (ABI §5). S7a exercises it through a missing disk (`PANIC: disk: missing or empty`) and
a foreign image (`PANIC: fs: bad magic`); the S6b `crash` app is gone (apps are disk files now,
and a real app fault still reaches `panic_trap`).

## Known S7a limits

- Glyphs are still pixel-painted cell by cell, but scrolling goes through the GPU ring
  (`gpu_scroll_up`); only the pre-`gpu_init` fallback scroll costs ~4–6 M instructions. A
  text-grid fast path (S9) remains possible for the per-cell painting.
- The filesystem is read-only and flat: no writes, no directories, no stat.
- `readdir` returns the full name length even when the caller's buffer is shorter.
- `read_key` blocking is only exercised by a run whose queue empties *and* refills; a single
  scripted preload drains once. The no-keys case idles (WAITING shell + idle WFI + armed timer)
  until the budget ends the run with exit 1.
- `wait` authorises by parent pid only (no generation counter); no S7a app spawns children.
- No preemption while the kernel itself runs (interrupts stay disabled inside the handler); kernel
  code is expected to be bounded/panicking, not long-running.
- No nested-trap guard (see the trap path); a fault inside the handler cannot resume a process.
