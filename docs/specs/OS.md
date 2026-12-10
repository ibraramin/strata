# V-OS v1.2 (FROZEN)

Status: **frozen v1.2 (S0; contract-panel revisions folded in before S1; v1.2 = ADR-0004 additive
minor bump: syscalls 21 `wait_gen`, 22 `pid_gen`; v1.1 was ADR-0003 syscall 20 `poll_key` +
snake self-advance)**. Changes require an ADR +
a version bump in this header. Kernel, drivers, shell, and apps are written in V-lang (assembly only
for boot/trap shims per the language contract). Machine contracts: ISA.md, MEMORY-MAP.md, ABI.md.

## 1. Build products

| Artifact | Built from | Loaded at |
|---|---|---|
| `build/kernel.vbin` | `Language/runtime/rt0-kernel.s` + `OS/kernel/` + `OS/drivers/` + `OS/lib/` + `OS/boot/trap.s` | `0x0000_0000`, stack `0x000F_0000` |
| `build/disk.img` | `build/fs/` tree + app images | disk device |
| `build/apps/<name>.vbin` | `OS/apps/<name>.vl` | fixed slot (§3) |

`bash OS/build.sh` runs the whole pipeline deterministically:
`vrun lang build ... --rt0=kernel --base 0` → `kernel.vbin`; each app with its slot base;
`vrun disk pack build/fs -o build/disk.img`. Output only under `build/`.

## 2. Boot sequence

1. Runner loads `kernel.vbin` per ABI §1, PC = `_start`, `sp = 0x000F_0000`, RAM zeroed.
2. `_start` comes from `rt0-kernel.s` (the kernel's only entry): `call kmain`; HALT(1) if it returns.
   There is **no** separate `OS/boot/boot.s` and no second `_start`.
3. `kmain` init order (each step may panic). The order is the end state; sessions stage it:

   | Stage | Adds |
   |---|---|
   | S6a | `uart_init → fb_init → console_init → trap_init (mtvec + mscratch = 0x0010_0000) → mem_init → timer_init → kbd_init (stub, no input until S6b) → sched_init → embedded demo/ticker apps → scheduler_run` |
   | S6b | + `syscall_init`, embedded `shell_spawn`, embedded `crash` app |
   | S7a | + `gpu_init`, `disk_init`, `fs_init`, shell loads apps from VBFS |
   | S7b | + GPU shader upload path used by `plasma`; app set complete |

   End state:
   `uart_init → fb_init → console_init → trap_init → mem_init → timer_init → kbd_init →
    gpu_init → disk_init → fs_init → syscall_init → sched_init → shell_spawn → scheduler_run`.
4. `kmain` never returns; if it does, HALT(1).

## 3. App slots & process model

- Slots: `slot_base(i) = 0x0010_0000 + i*0x1_0000` (8 slots, MEMORY-MAP §1). App **file** ≤48 KiB
  including the 24-byte header (payload ≤ 49,128 B); stack top = `base+0x1_0000`, grows down.
- Apps are compiled with a **fixed slot base** (no relocation): the slot is part of the build.

| App | Slot | Base | Stage | Purpose |
|---|---|---|---|---|
| `shell` | 0 | `0x0010_0000` | S6b | command loop; spawned by kernel |
| `paint` | 1 | `0x0011_0000` | S7b | GPU FILL/LINE/TRI/SPRITE demo |
| `snake` | 2 | `0x0012_0000` | S7b | timer + keyboard game |
| `plasma` | 3 | `0x0013_0000` | S7b | spark SHADE fullscreen demo |
| `vtext` | 4 | `0x0014_0000` | S7b | view `/README` with fbcon output |
| `demo` | 5 | `0x0015_0000` | S6a/S6b only | embedded scheduler demo (removed at S7a) |
| `crash` | 6 | `0x0016_0000` | S6b only | embedded panic-path app (removed at S7a) |
| `gputest` | 5 | `0x0015_0000` | S7a | GPU driver test app (takes the demo slot) |
| — | 6–7 | — | S7a+ | free after the embedded apps are removed |

- Max 8 processes; shell is pid 1. `spawn(path)` requires an **absolute `/name`** path; it copies the
  app image from the FS into its compiled slot; if the slot is occupied, return `-EBUSY`.
  One instance per app. File names are ≤15 chars and carry no extension (e.g. `/paint`).
- PCBs live in kernel memory:
  `{pid u32, state u32, slot u32, name[16], stack_top u32, saved_frame[33], exit_code i32, parent i32}`.
  States: FREE=0, READY=1, RUNNING=2, WAITING=3, ZOMBIE=4. `wait(pid)` reaps zombies; `exit` frees
  non-shell slots.
- Kernel is single-threaded on one stack; interrupts are disabled in the trap handler; all
  scheduling happens at trap exit. Blocking kernel calls: `read_key`, `wait`, `wait_gen`
  (exact match only — next bullet), `sleep` — each yields
  in a loop. `poll_key` (syscall 20, ADR-0003) is explicitly non-blocking — it returns −8 EAGAIN
  on an empty queue instead of yielding — and is not a blocking kernel call.
- `wait_gen(pid, gen)` (syscall 21, ADR-0004) is the generation-exact form of `wait`: the named
  generation must exactly match the generation of the pid's current holder, otherwise the call
  returns −7 ECHILD immediately and never blocks; on an exact match it reaps a zombie or blocks
  exactly like `wait` (syscall 9 unchanged, binding the current holder implicitly). `pid_gen(pid)`
  (syscall 22) is a non-blocking snapshot query returning the generation of the pid's current
  holder at the call instant (> 0, or −7 ECHILD when there is no holder); that generation is
  stable while the holder stays alive and unreaped.
- `spawn` validates: magic/version, `load_addr == slot base`, payload within 49,128 B
  (48 KiB − 24 B header), entry 4-byte aligned and inside the image. Any mismatch → `-EINVAL`
  (or panic at boot for shell).

## 4. Scheduling

- Preemptive round-robin, 10 ticks per slice (timer MTIMECMP = now + 10; MEMORY-MAP §5).
- Timer IRQ 0 → trap → save frame → `sched_tick` → ready queue rotate → restore next frame → MRET.
- `yield` (syscall 3) and `sleep(n)` (syscall 4) also enter the scheduler; `sleep` keeps the PCB
  in WAITING until `time() >= wake_tick`.
- Idle: if no READY process, `WFI` until the timer or keyboard IRQ.

## 5. Memory

- `mem_init`: one first-fit free list over `0x0008_0000`–`0x000D_FFFF` (384 KiB), 4-byte aligned,
  block headers 8 bytes (size + next). `alloc` returns 4-aligned; `free` coalesces adjacent blocks.
  Out of memory → `0`. `meminfo` (syscall 18) reports used/free.
- Process memory is never reclaimed by the kernel in v1 except via `free` of allocations the app
  made; app code lives in its slot for the session. No protection between processes (north-star
  non-goal).
- Kernel panic if heap metadata is corrupted (guard magic in headers).

## 6. Filesystem — VBFS v1 (read-only on disk)

Disk image is 512-byte sectors. Layout:

```
sector 0        superblock (16 B used): "VBFS" | version u32 = 1 | file_count u32 | reserved u32
sector 1..4     file table: 64 entries × 32 B
sector 5..      file data (each file starts at a sector boundary)
```

File entry (32 B): `name[16]` (NUL-padded, ≤15 chars), `flags u32` (bit0 = executable),
`base_lba u32`, `byte_len u32`, `reserved u32`. Names are paths without a leading slash on disk;
the kernel presents them as absolute `/name` (flat namespace, no directories, no writes,
case-sensitive).

- `fs_init` reads the table into kernel memory; `open` by `/name`; `read` by byte range; `close`;
  `readdir` enumerates (syscall 16).
- Build-time packer: `vrun disk pack <dir> -o disk.img` (S7a) sorts files by name, rejects oversized
  names/counts (>64 files, >15 chars), zero-pads the last sector. Disk size is sectors×512.
- The shipped image contains `/shell`, `/paint`, `/snake`, `/plasma`, `/vtext`, `/gputest`,
  `/README`.

## 7. Console, framebuffer, keyboard, GPU

- **fd 1 — mirrored console:** writes go to **both** the UART (transcript) and fbcon. Kernel logs and
  app stdout by default. `--transcript` therefore contains shell/app output, not just keystroke echo.
- **fd 2 — fbcon only:** 640×480, 8×16 font, grid 80×30 (fills the screen), white on `#101018`;
  scrolling, cursor as a 1 px underline. Font asset: `OS/font/` (8×16 bitmap, 96 printable ASCII
  glyphs), authored in S6a; kernel and apps share it.
- **Keyboard:** IRQ 1 fills the kernel queue; `read_key` pops. ASCII keys; arrows map to
  `\x1b[A/B/C/D`. Shell line editing: backspace + enter, no history (future).
- **GPU:** kernel owns one ring (128 entries in kernel heap at `build/kernel` runtime). `gpu_submit`
  (syscall 13) copies caller records, appends PRESENT when `flags bit0` is set, writes SUBMIT,
  updates HEAD/TAIL. `gpu_upload_shader` (syscall 19) writes a spark program into a device slot via
  `PROG_SEL/ADDR/DATA/LEN`. Apps never touch MMIO directly (driver boundary).
- **Panic:** disable interrupts, fill framebuffer dark red, print `PANIC: <message>` + cause/PC on
  both consoles, HALT(1). Tested by the `crash` app and by a missing/invalid disk at boot.

## 8. Shell (pid 1)

Prompt `v-os> `. Reads a line (blocking `read_key`), splits on spaces (max 4 args), dispatch.
Bare app names map to `/name`; all file commands accept `/name`.

| Command | Behavior |
|---|---|
| `help` | static command list |
| `ls` | list FS files with sizes via `readdir` + `open`/read-to-EOF (no stat syscall) |
| `cat <file>` | print file to fd 1 (mirrored) |
| `run <app>` | `spawn("/"+app)`, wait, print exit status |
| `<app>` | alias for `run <app>` (S6b: demo/crash; S7b+: paint/snake/plasma/vtext/gputest) |
| `ps` | syscall `ps` dump: pid state slot exit name |
| `clear` | syscall 17 → fbcon clear |
| `time` | print ticks |
| `hexdump <file>` | 16 bytes/line hex + ASCII |
| `echo <args>` | print args |
| `mem` | syscall 18 → print used/free |
| `exit` | print `goodbye`, then HALT(0) (pid 1 only; used by test scripts) |

Unknown command → `unknown: <cmd>`.

## 9. Apps (all V-lang, all on the machine)

- **paint:** deterministic gallery (fills, lines, triangles, sprite), keys `1`–`4` switch scenes,
  `q` exits (status 0). Uses `gpu_submit`; PRESENT per scene.
- **snake:** 20×15 grid, timer-paced movement (`sleep` + one `poll_key` per turn, ADR-0003),
  `w/a/s/d`, deterministic PRNG food, score. Once a direction key has established a heading, an
  empty poll (−8 EAGAIN) — like a non-direction or reversal key — keeps the heading and the snake
  self-advances one cell that turn; before any heading is established an empty poll does not
  advance and fabricates no heading. Game over → exit status = score; `q` quits with 0.
- **plasma:** uploads a build-time spark program via syscall 19, fullscreen 640×480 `SHADE` with
  `u0 = tick << 8` (tick scaled into 16.16), PRESENT per frame, `q` exits. Pure arithmetic shader
  (no branches — LANGUAGE §9.1).
- **vtext:** opens `/README` (no argv in v1), paginates fbcon output, `q`/space navigation, exit 0.
- **README** ships in the disk image and explains the stack from inside the machine.

## 10. Testing hooks (used by session gates)

- `--keys "ls\nrun paint\n"` preloads the keyboard queue; shell/apps consume it deterministically.
- `--transcript FILE` records UART bytes (fd-1 writes are mirrored there).
- `--frame-out FILE.png` snapshots final VRAM (after HALT or instruction budget) for screenshot
  evidence; apps that PRESENT can also be captured in window mode by the operator.
- Canonical smoke tests (staged, because features land at different sessions):
  - **S6b (embedded apps, no disk):** `help\nps\nrun demo\nexit\n` → prompt, demo output, exit 0.
  - **S7b (disk apps):** `help\nls\ncat /README\nexit\n` and the app runs.
  Both are committed as `tests/boot_smoke.keys` + transcript-fragment expectations at their stage.

## 11. Failure policy

Panic on: kernel image corrupt at boot (magic/version/size), heap corruption, FS table invalid or
missing disk, trap cause without a handler, spawn of a name not in FS, app image larger than 48 KiB,
or an app header whose `load_addr` is not its compiled slot. Panics are part of the demo's honesty:
the machine never silently ignores a fault.
