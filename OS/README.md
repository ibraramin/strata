# OS/ — V-OS sources

The V-OS sources — written in V-lang (assembly only for `boot/` and the `Language/runtime/`
shims). S7b boots from a real disk with the complete app set: `shell` (pid 1) plus `paint`, `snake`,
`plasma`, `vtext`, `gputest` and `edit` load from the VBFS image, the kernel owns the GPU command ring, and every
effect goes through the frozen syscall table. Contract: `docs/specs/OS.md` (frozen end state);
machine contracts in `docs/specs/` (ISA, MEMORY-MAP, ABI, LANGUAGE).

## Build

```
bash OS/build.sh        # → build/plasma.spark, build/gen/plasma_bytes.vl,
                        #   build/apps/{shell,paint,snake,plasma,vtext,gputest,edit}.vbin,
                        #   build/fs/, build/disk.img, build/kernel.vbin
```

`OS/build.sh` anchors itself to the repo root, compiles the plasma shader
(`vrun lang build OS/apps/shader.vl --target=spark -o build/plasma.spark`) and generates
`build/gen/plasma_bytes.vl` (the compiled words as a `\xNN` byte string plus `PLASMA_SHADER_LEN`,
which `OS/apps/plasma.vl` imports — LANGUAGE §5 has no array literals). It then builds the seven apps
at their fixed slot bases, checks each `.vbin` header (`check_image`: magic/version/entry == load ==
slot base/payload cap), copies the complete images plus `OS/fs/README` into `build/fs/`, packs
`build/disk.img` with `vrun disk pack`, and builds the kernel with `vrun lang build
OS/kernel/main.vl --rt0=kernel --base 0`. Outputs land only under `build/` (gitignored); the S6b
`OS/build/gen/embedded.vl` generator is gone, and a bare `vrun lang build OS/apps/plasma.vl` fails
until this script has generated the byte array.

The canonical smoke is committed (`tests/boot_smoke.keys` + `tests/boot_smoke.expect`, OS §10)
and re-run by `cargo test -p vrun --test smoke`; the same script by hand (ABI §5 `--keys`):

```
cargo run --release -p vrun -- run build/kernel.vbin --disk build/disk.img --headless \
  --max-instr 600000000 --keys "run plasma\nq\nexit\n" \
  --transcript /var/tmp/opencode/s7b/plasma.txt --frame-out /var/tmp/opencode/shots/s7b-plasma.png
```

Use `--release` for the app runs: plasma shades 640×480 per frame, which is host-heavy in a debug
build (the emulated CPU cost is small either way — SHADE is device work and never advances MTIME).

A run **without** `--disk` (or with an unreadable/foreign image) panics in `fs_init` —
`PANIC: disk: missing or empty` / `PANIC: fs: bad magic` — and `vrun` exits **1** (OS §11).

## Layout (actual, S7b)

| Path | Role |
|---|---|
| `boot/trap.s` | trap entry/exit (33-word frame, `mscratch` stack swap, MRET) + machine-register helpers (`__set_mscratch`, `__install_trap_vector`, `__set_mie`, `__disable_irq`, `__get_mcause`, `__get_mtval`, `__enter_frame`, `__enter_idle`) |
| `kernel/main.vl` | `#[entry] kmain`: the OS.md §2 S7a/S7b init order, then `scheduler_run` |
| `kernel/console.vl` | mirrored UART + fbcon 80×30 (fd 1), fbcon-only (fd 2), scroll, cursor, clear |
| `kernel/font.vl` | glyph lookup into the 8×16 asset |
| `kernel/panic.vl` | dark-red screen + `PANIC:` line on both consoles + `HALT(1)` |
| `kernel/mem.vl` | first-fit heap over `0x0008_0000–0x000D_FFFF` (384 KiB), 8-byte headers with guard magic, split + coalesce, `meminfo` accounting |
| `kernel/timer.vl` | MTIME/MTIMECMP/CTRL, 10-tick slice arming/ack |
| `kernel/trap.vl` | `trap_init` (mtvec + mscratch) and the cause dispatch (`trap_handler`): timer IRQ, keyboard IRQ, `ECALL` |
| `kernel/kbd.vl` | keyboard driver (`kbd_init` → `mie = 0b11`, ack, pop) |
| `kernel/disk.vl` | PIO disk driver (MEMORY-MAP §8): LBA/CMD/STATUS/SECTOR_COUNT, 512-byte DATA window, sector loads |
| `kernel/fs.vl` | VBFS v1 (OS §6): superblock + 64-entry table in kernel memory, `fs_init` (panics on a missing/bad disk), lookup, open/read/close/readdir, owned descriptors, `fs_copy` for spawn |
| `kernel/gpu.vl` | GPU driver (OS §7): one 128-entry ring in kernel heap, `gpu_submit` + PRESENT, `gpu_upload_shader` through the spark window |
| `kernel/syscall.vl` | syscall 0–22 dispatch over the FS/GPU drivers, spawn-from-disk validation, boot shell spawn |
| `kernel/sched.vl` | heap-resident PCBs (OS.md §3), wait kinds/deadlines, round-robin switch, block/exit/reap, first entry + idle |
| `kernel/bytes.vl` | `load_u32`/`store_u32`: alignment-free little-endian access for ABI-frozen fields |
| `kernel/errors.vl` | the ABI §3 negative error constants, shared by syscall/fs/gpu |
| `font/` | the 8×16 96-glyph asset (`font.vl`, generated), provenance + `gen_font.py` |
| `fs/README` | the `/README` shipped in the disk image (readable with `cat /README`) |
| `apps/libv.vl` | app syscall wrappers, `puts`/`put_u32`/`put_hex`/hex helpers, string helpers, GPU record builders, `panic` |
| `apps/shell.vl` | pid 1, slot 0: `help ps clear time echo mem ls cat hexdump run <app> <app> exit` |
| `apps/paint.vl` | slot 1: four GPU scenes (fills / line fan / four-way triangle sunburst / 64×64 sprite gallery), keys `1`–`4`, `q` exits 0 |
| `apps/snake.vl` | slot 2: 20×15 grid through the GPU ring, sleep-paced turns, `w/a/s/d`, deterministic LCG apple, wall/self → exit = score, `q` exits 0 |
| `apps/shader.vl` | the plasma spark source (compiled by build.sh, not an app image) |
| `apps/plasma.vl` | slot 3: `gpu_upload_shader` + full-screen 640×480 SHADE (`u0 = tick << 8`), 3 PRESENTed frames, `q` exits 0; imports the generated `build/gen/plasma_bytes.vl` |
| `apps/vtext.vl` | slot 4: paginates `/README` on the fbcon (26 rows/page, space next, `q` exits 0) |
| `apps/gputest.vl` | slot 5: spark upload (syscall 19) + FILL/LINE/TRI/SHADE scene + PRESENT (syscall 13), exit 0 |
| `apps/edit.vl` | slot 6: RAM-only modeless insert editor over a sanitized copy of `/README` (fd 2 screen; Ctrl+S dumps the buffer to the terminal, never to disk; Esc quits with a discard confirm when modified) |

## Filesystem (VBFS v1, OS §6)

```
sector 0        superblock: "VBFS" | version 1 | file_count | reserved (16 B used)
sector 1..4     file table: 64 × 32 B  (name[16] | flags | base_lba | byte_len | reserved)
sector 5..      data, one file per sector boundary
```

The shipped image holds `/shell`, `/paint`, `/snake`, `/plasma`, `/vtext`, `/gputest`, `/edit` and
`/README` (8 files, 270 sectors, 138,240 B currently; 213 sectors/109,056 B in S7b). `vrun disk pack` sorts by name bytes, marks a file executable
(`flags` bit0) when its first four bytes are `VBIN`, and rejects >64 files or names >15 bytes.
The kernel presents bare disk names as absolute `/name`; `fs_init` copies the table to kernel
memory and validates every entry (terminated non-empty name, base after sector 4, byte range
inside the image) before the shell can run. `open` validates `/name` + read-only flags, `read`
is a byte range against the entry, `close` frees the descriptor, `readdir` enumerates in table
order (`0` = end). `exit` releases the caller's descriptors; a descriptor is only usable by its
owner.

## Shell (OS.md §8)

`v-os> ` prompt, line input through blocking `read_key` (backspace + enter, echo to fd 1, no
history; the console treats byte 8 as backspace — step left and blank the cell — so editing is
visible on screen, OS §7), space-split into at most 4 arguments.

| Command | Behaviour |
|---|---|
| `help` | static command list (names the apps; `<app>` is an alias for `run <app>`) |
| `ps` | syscall 15 dump: `pid state slot exit name` (free slots skipped), then `ps: layout ok` — a sentinel-fill self-check that the 32-byte record really covers ABI §3's fields |
| `clear` | syscall 17 → blank the text area |
| `time` | syscall 10, ticks since boot |
| `echo <args>` | print the arguments |
| `mem` | syscall 18 used/free, then an alloc/free round-trip that must restore the numbers |
| `ls` | syscall 16 listing + a size per file from `open` + read-to-EOF (ABI §3 has no stat) |
| `cat <file>` | open `/name`, stream it to fd 1 (mirrored) |
| `hexdump <file>` | 16 bytes/line: offset, hex pairs, printable ASCII |
| `run <app>` | syscalls 8 + 22 + 21: spawn `/app` from the disk, snapshot its generation (`pid_gen`), generation-exact wait (`wait_gen`, ADR-0004), print `exit <status>`; joins an already-live instance instead of failing `-EBUSY`; reaps a stale zombie first (legacy `wait` on the ps-scanned pid) |
| `<app>` | alias for `run <app>` |
| `exit` | print `goodbye`, `HALT(0)` (pid 1 only) |

Unknown command → `unknown: <cmd>` (a bare token is tried as an app first). `cat`/`hexdump`
require an absolute `/name`; `ls` takes no argument.

## Syscall table (ABI §3; full 0–22 table implemented)

| # | Name | S7a/S7b behaviour |
|---|---|---|
| 0 | `exit` | releases the caller's fds, ZOMBIE + status; the slot is freed for reuse; never returns |
| 1 | `write` | fd 1 mirrored UART+fbcon, fd 2 fbcon only, fd 0/3+ → `-EBADF` |
| 2 | `read_key` | pop one byte; blocks (WAITING) on an empty queue until IRQ 1 |
| 3 | `yield` | complete, then switch to the next READY process |
| 4 | `sleep` | complete now, WAITING until `time() >= now + ticks` (timer IRQ) |
| 5 | `open` | absolute `/name`, flags 0 → fd 3..18; non-absolute/flags ≠ 0 `-EINVAL`, missing `-ENOENT`, 16 open files `-ENOSPC` |
| 6 | `read` | byte range from the descriptor; `0` at EOF, `-EBADF` for a foreign/closed fd |
| 7 | `close` | frees the descriptor; `-EBADF` as above |
| 8 | `spawn` | `/name` from VBFS; validates magic/version/load/entry/size/`stack_top` and that the file holds the whole payload; slot busy → `-EBUSY`, unknown → `-ENOENT`, missing/foreign → `-EINVAL` |
| 9 | `wait` | reap a ZOMBIE child, block while it runs, `-ECHILD` for non-children |
| 10 | `time` | MTIME (ticks) |
| 11 | `alloc` | S6a first-fit heap; 0 on failure |
| 12 | `free` | coalescing free |
| 13 | `gpu_submit` | copies 1..128 records into the driver ring, appends PRESENT on `flags` bit0, publishes HEAD + SUBMIT (synchronous drain); bad count/ptr → `-EINVAL` |
| 14 | `getpid` | CURRENT pid |
| 15 | `ps` | 32-byte records (`pid, state, name[16], slot, exit_code`) |
| 16 | `readdir` | index → name bytes (length returned, `0` = end); index past the end returns 0 |
| 17 | `console_clear` | blank the framebuffer text area, home the cursor |
| 18 | `meminfo` | two u32s: used, free |
| 19 | `gpu_upload_shader` | slot 0–3, 1..4096 bytes into the spark window; `-EINVAL` otherwise |
| 20 | `poll_key` | next queued key byte, or `-EAGAIN` when empty; never blocks (ADR-0003) |
| 21 | `wait_gen` | `wait` pinned to an exact holder generation; mismatch → `-ECHILD` immediately, never blocks (ADR-0004) |
| 22 | `pid_gen` | generation of the pid's current holder, or `-ECHILD` if none; non-blocking snapshot (ADR-0004) |

Unknown syscall numbers return `-EINVAL` without trapping. Apps never touch MMIO: every device
effect goes through these calls (OS §7's driver boundary).

## Stage table (OS.md §2; `kmain` order is the end state, staged)

| Stage | Status | Adds |
|---|---|---|
| S6a | done | `uart_init → fb_init → console_init → trap_init → mem_init → timer_init → kbd_init (stub) → sched_init → embedded apps → scheduler_run` |
| S6b | done | `+ syscall_init`, keyboard IRQ 1 + `--keys`, embedded shell/demo/crash, spawn/wait/exit, fd 1/2 console, shell, panic path |
| S7a | done | `+ gpu_init, disk_init, fs_init`, VBFS disk + shell `ls`/`cat`/`hexdump`, spawn from disk (`/shell` at boot), GPU ring + spark upload, `gputest`; embedded demo/crash removed |
| S7b | done | `+ plasma's build-time shader pipeline` (`shader.vl` → spark → generated byte array → syscall 19), `paint`/`snake`/`plasma`/`vtext` on the disk, shell help lists the app set |

## S7b limits (recorded; carried in the handoff)

- The console is still pixel-painted: a scroll is a 1.19 MB blit (~4–6 M instructions). `cat
  /README` costs ~22 M and `hexdump /README` ~310 M steps because every line scrolls; the S7a gate
  script (`help ls cat /README run gputest exit`) needs ~120 M of its 400 M budget. A GPU fill/blit
  or a text-grid fast path is the S9 fix. S7b's app runs stay clear of it by homing the console
  (syscall 17) before drawing and printing only a few short lines: paint ≈ 29.3 M, snake ≈ 27.5 M,
  plasma ≈ 27.0 M, vtext ≈ 35.1 M steps (release).
- The plasma SHADE is 640×480 per frame at ~69 spark instructions per pixel; it is correct and
  deterministic but host-heavy in a debug `vrun` (release: the whole 3-frame run is ~1.6 s wall
  clock). A VRAM-slice fast path is still an S9 candidate.
- `snake` cannot self-advance: ABI §3's `read_key` blocks, and there is no non-blocking poll
  syscall, so the game is turn-based at a timer-paced minimum interval (one `sleep` + one key per
  move). A poll would be a new syscall — out of scope.
- The FS is read-only: `open` flags must be 0; there is no write/unlink/mkdir, no directories, no
  stat (sizes come from read-to-EOF), and names are ≤15 chars.
- `readdir` copies up to the caller's length but returns the full name length, so a caller must
  size its buffer for 15 bytes + NUL.
- One file per app slot and one instance per app (OS §3): `spawn` returns `-EBUSY` while the slot
  is live; the shell's `run` joins instead of failing.
- `wait` authorises by parent pid only; a reused pid could theoretically let a stale waiter collect
  a new child's status. No S7a app spawns children, so the case is unreachable; S9 hardening.
