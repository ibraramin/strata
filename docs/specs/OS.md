# V-OS v1 (FROZEN)

Status: **frozen v1 (S0)**. Kernel, drivers, shell, and apps are written in V-lang (assembly only
for boot/trap shims per the language contract). Machine contracts: ISA.md, MEMORY-MAP.md, ABI.md.

## 1. Build products

| Artifact | Built from | Loaded at |
|---|---|---|
| `build/kernel.vbin` | `OS/boot/` + `OS/kernel/` + `OS/drivers/` + `OS/lib/` | `0x0000_0000`, stack `0x000F_F000` |
| `build/disk.img` | `build/fs/` tree + app images | disk device |
| `build/apps/<name>.vbin` | `OS/apps/<name>.vl` | fixed slot (§3) |

`bash OS/build.sh` runs the whole pipeline deterministically:
`vrun lang build ... --rt0=kernel --base 0` → `kernel.vbin`; each app with its slot base;
`vrun disk pack build/fs -o build/disk.img`. Output only under `build/`.

## 2. Boot sequence

1. Runner loads `kernel.vbin` per ABI §1, PC = entry, `sp` = `0x000F_F000`, RAM zeroed.
2. `OS/boot/boot.s` (`_start`): clear `gp`, set `mscratch` to the kernel trap stack top, `call kmain`.
3. `kmain` init order (each step may panic):
   `uart_init → fb_init → console_init → trap_init (mtvec) → mem_init (heap) → timer_init →
    kbd_init → gpu_init → disk_init → fs_init → sched_init → shell_spawn → scheduler_run`.
4. `kmain` never returns; if it does, HALT(1).

## 3. App slots & process model

- Slots: `slot_base(i) = 0x0010_0000 + i*0x1_0000` (8 slots, MEMORY-MAP §1). Image ≤48 KiB,
  stack top = `base+0x1_0000`, grows down.
- Apps are compiled with a **fixed slot base** (no relocation): the slot is part of the build.

| App | Slot | Base | Purpose |
|---|---|---|---|
| `shell` | 0 | `0x0010_0000` | command loop; spawned by kernel |
| `paint` | 1 | `0x0011_0000` | GPU FILL/LINE/TRI/SPRITE demo |
| `snake` | 2 | `0x0012_0000` | timer + keyboard game |
| `plasma` | 3 | `0x0013_0000` | spark SHADE fullscreen demo |
| `vtext` | 4 | `0x0014_0000` | view files with fbcon output |
| — | 5–7 | — | free |

- Max 8 processes; shell is pid 1. `spawn(path)` copies the app image from the FS into its slot;
  if the slot is occupied, return `-EBUSY`. One instance per app.
- PCBs live in kernel memory: `{pid, state, slot, stack_top, saved_frame[33], exit_code, parent}`.
  States: FREE, READY, RUNNING, WAITING, ZOMBIE. `wait(pid)` reaps zombies; returning from `exit`
  frees non-shell slots.
- Kernel is single-threaded on one stack; interrupts are disabled in the trap handler; all
  scheduling happens at trap exit (`iret_to_process`). No blocking inside the kernel except
  `read_key`/`wait`, which yield in a loop.

## 4. Scheduling

- Preemptive round-robin, 10 ticks per slice (timer MTIMECMP = now + 10; MEMORY-MAP §5).
- Timer IRQ 0 → trap → save frame → `sched_tick` → ready queue rotate → restore next frame → MRET.
- `yield` (syscall 3) and `sleep(n)` (syscall 4) also enter the scheduler; `sleep` keeps the PCB
  in WAITING until `time() >= wake_tick`.
- Idle: if no READY process, `WFI` until the timer or keyboard IRQ.

## 5. Memory

- `mem_init`: one first-fit free list over `0x0008_0000`–`0x000E_FFFF` (448 KiB), 4-byte aligned,
  block headers 8 bytes (size + next). `alloc` returns 4-aligned; `free` coalesces adjacent blocks.
  Out of memory → `0`.
- Process memory is never freed by the kernel in v1 except via `free` of allocations the app made;
  app code lives in its slot for the session. No protection between processes (north-star non-goal).
- Kernel panic if heap metadata is corrupted (guard magic in headers).

## 6. Filesystem — VBFS v1 (read-only on disk)

Disk image is 512-byte sectors. Layout:

```
sector 0        superblock (16 B used): "VBFS" | version u32 = 1 | file_count u32 | reserved u32
sector 1..4     file table: 64 entries × 32 B
sector 5..      file data (each file starts at a sector boundary)
```

File entry (32 B): `name[16]` (NUL-padded, ≤15 chars), `flags u32` (bit0 = executable),
`base_lba u32`, `byte_len u32`, `reserved[4]`.

- Flat namespace (`/` only); no directories, no writes, no timestamps. Case-sensitive names.
- `fs_init` reads the table into kernel memory; `open` by name; `read` by byte range; `close`.
- Build-time packer: `vrun disk pack <dir> -o disk.img` (S7) sorts files by name, rejects
  oversized names/counts, zero-pads the last sector.

## 7. Console, framebuffer, keyboard

- **Serial (UART, fd 1):** kernel log + app stdout when fd 1 chosen. Runner captures to transcript.
- **fbcon (fd 2):** 640×480, 8×8 font, grid 80×30, white on `#101018`, 1 px cell padding is part
  of the font bitmap. Scrolling at the bottom; cursor drawn as a 1 px underline. Both consoles
  receive kernel `print` (serial always, fb only after `fb_init`).
- **Keyboard:** IRQ 1 fills the kernel queue; `read_key` pops. Keys are ASCII (host maps arrows to
  `A/B/C/D` escape sequences `\x1b[A` etc.). Shell line editing: backspace, enter, no history
  (stretch: up-arrow later; not v1 contract).
- **GPU:** kernel owns one ring (128 entries in kernel heap). `gpu_submit` copies the caller's
  records, appends PRESENT if requested by the app, writes SUBMIT, updates HEAD/TAIL. Apps never
  touch MMIO directly (driver boundary).
- **Panic:** disable interrupts, fill framebuffer with a dark red, print `PANIC: <message>` and
  the trap cause/PC on both consoles, then HALT(1). Acceptance: panic path tested by a deliberate
  `unreachable()` in an app.

## 8. Shell (pid 1)

Prompt `v-os> `. Reads a line (blocking `read_key` loop), splits on spaces (max 4 args), dispatch:

| Command | Behavior |
|---|---|
| `help` | static command list |
| `ls` | list FS files with sizes |
| `cat <file>` | print file to fd 2 |
| `run <app>` | spawn app by name (adds `.vbin` path), wait, print exit status |
| `ps` | syscall `ps` dump: pid state name |
| `clear` | fbcon clear |
| `time` | print ticks |
| `hexdump <file>` | 16 bytes/line hex + ASCII |
| `echo <args>` | print args |
| `mem` | heap used/free (kernel counters via `ps`? v1: print static counters) |
| `exit` | print `goodbye`, then HALT(0) (pid 1 only; used by test scripts) |

Apps are also directly runnable (`paint`, `snake`, ... ) as shell aliases that spawn+wait.
Unknown command → `unknown: <cmd>`.

## 9. Apps (all V-lang, all on the machine)

- **paint:** draws a deterministic gallery (fills, lines, triangles, sprite) to the framebuffer,
  then a small interactive mode: keys `1`–`4` switch scenes, `q` exits. Uses GPU ring via
  `gpu_submit`; PRESENT each scene. Exit 0.
- **snake:** 20×15 grid on the framebuffer, timer-driven movement (sleep), keyboard turns
  (`w/a/s/d`), food, score, game-over → exit status = score; `q` quits with status 0. Deterministic
  food placement (seeded PRNG from tick + snake head, no host randomness).
- **plasma:** fullscreen 640×480 `SHADE` rect running a generated spark program (sin/cos field,
  animated by uniform u0 = tick); PRESENT per frame; runs until `q`.
- **vtext:** opens the file named by its single argument (default `/README`), paginates fbcon
  output, `q`/space navigation, exit 0.
- **README** file content ships in the disk image explaining the stack inside the machine itself.

## 10. Testing hooks (used by S6–S9 gates)

- `--keys "ls\nrun paint\n"` preloads the keyboard queue; shell/apps consume it deterministically.
- `--transcript FILE` records UART bytes; gates grep for `v-os>` and command output.
- `--frame-out FILE.png` snapshots final VRAM (after HALT or instruction budget) for screenshot
  evidence; apps that PRESENT can also be captured in window mode by the operator.
- Canonical smoke test: `tests/boot_smoke.keys` = `help\nls\nrun paint\n` and
  `tests/boot_smoke.expected` (transcript fragments). Committed in S6.

## 11. Failure policy

Panic on: kernel image corrupt at boot (magic/size), heap corruption, FS table invalid, trap cause
without a handler, spawn of a name not in FS, or app image larger than 48 KiB. Panics are part of
the demo's honesty: the machine never silently ignores a fault.
