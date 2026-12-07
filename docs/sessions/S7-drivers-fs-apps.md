# S7 — Drivers + disk/FS + apps (`OS/`)

## Goal

Complete the machine's user experience: keyboard and disk host models, the VBFS disk filesystem
with a packer, kernel GPU driver, and the four demo apps (`paint`, `snake`, `plasma`, `vtext`)
running from the disk image. End state: scripted boot → `ls` shows files → each app runs and is
captured as a PNG that was actually inspected.

## Read first

1. `state/*`, `docs/activeContext.md`
2. `docs/specs/OS.md` §3–10 (slots, scheduler, FS format, console, shell, apps, tests)
3. `docs/specs/MEMORY-MAP.md` §4, §7, §8 (spark window, keyboard, disk)
4. `docs/specs/LANGUAGE.md` §9 (shader source), `docs/specs/ABI.md` §5 (`disk pack` CLI)
5. This brief.

## Inputs / contracts

OS.md v1 end state. S6's embedded-app deviation is now replaced: `spawn` loads **from VBFS**
(embedded table removed except as a build-time fallback if the disk is missing — kernel must panic
clearly on a missing/invalid superblock).

## Tasks

1. `vdev`: keyboard model (queue 256, IRQ 1, scripted injection from `--keys`, live window later)
   and disk model (PIO, 512-byte sectors, backing bytes; runner `--disk FILE`).
2. `vrun disk pack <dir> -o <disk.img>` per OS.md §6: deterministic ordering, VBFS superblock +
   64-entry table, sector-aligned data, validation errors for long names/too many files.
3. Kernel: keyboard driver + IRQ handler; disk driver; `fs_init`/`fs_open`/`fs_read`/`fs_close`;
   `spawn` path resolution + image validation (<48 KiB, VBFS flag exec, slot table); keep the
   S6 scheduler/syscall surface unchanged. Build script now packs `/shell`, `/paint`, `/snake`,
   `/plasma`, `/vtext`, `/README` and no longer embeds shell.
4. GPU driver: ring (128 entries in kernel heap), `gpu_submit` copies caller records + appends
   PRESENT when requested via syscall flag/arg convention (document the exact libv helper), MMIO
   writes, error handling. `libv` GPU helpers: `gpu_fill/line/tri/sprite/shade/present` building
   command records in a caller buffer.
5. Apps in V-lang:
   - `paint`: deterministic gallery scenes (fills, lines, triangles, sprite) + keys `1`–`4`, `q`.
   - `snake`: 20×15 grid, timer pacing, `w/a/s/d`, deterministic PRNG, score, `q`.
   - `plasma`: build-time spark compile (`shader.vl` → `build/plasma.spark` → generated
     `plasma_shader.vl` byte array) uploaded via the driver, fullscreen SHADE, `q`.
   - `vtext`: file viewer (fbcon), `q`/space.
   - Shell: add `ls`, `cat`, `hexdump`, app aliases; keep `exit` clean-halt.
6. Tests + artifacts:
   - `tests/boot_smoke.keys`: `help\nls\ncat README\nexit\n`; transcript asserts file listing and
     prompt; `--frame-out` at HALT.
   - App runs: paint (`2\n3\nq\n`), snake (few moves + `q`), plasma (let 3 frames pass + `q`),
     vtext (`q`), each with `--frame-out` to `/var/tmp/opencode/shots/s7-*.png`.
   - Panic path: missing disk → `PANIC:` transcript.
7. READMEs: `OS/README.md` (filesystem map, app table, how to rebuild disk), `Drivers/README.md`,
   `Gpu/README.md` (shader upload flow).

## Out of scope

WASM/browser exhibit (S8), new language features, GPU async/IRQs, directories.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "bash OS/build.sh" \
  "cargo run -p vrun -- run build/kernel.vbin --disk build/disk.img --headless --max-instr 400000000 --keys \"help\\nls\\ncat README\\nexit\\n\" --transcript /var/tmp/s7/boot.txt --frame-out /var/tmp/opencode/shots/s7-boot.png" \
  "grep -q 'README' /var/tmp/s7/boot.txt" \
  "cargo run -p vrun -- run build/kernel.vbin --disk build/disk.img --headless --max-instr 600000000 --keys \"run paint\\n2\\n3\\nq\\nexit\\n\" --transcript /var/tmp/s7/paint.txt --frame-out /var/tmp/opencode/shots/s7-paint.png" \
  "test -s /var/tmp/opencode/shots/s7-paint.png" \
  "cargo test --workspace"
```

Repeat the app runs for snake/plasma/vtext (own transcript + PNG), then **inspect every PNG**
(`@vision` with paths) and record per-image observations in the handoff: boot console text, paint
scene shapes/colors, snake grid, plasma gradient, vtext text.

## Evidence / handoff

- Rows: each app → transcript + PNG + observation; FS → listing + read-back; disk → error path;
  GPU driver → frame content; scheduler still green → prior tests.
- Commit `S7: disk FS, keyboard, GPU driver, apps`. EOL ritual + panel:
  R1 = FS/driver/app correctness; R2 = disk/format contract/determinism; Q1 = scope; Q2 = DoD
  incl. inspected screenshots.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S7-drivers-fs-apps.md.
> Contracts: OS.md, MEMORY-MAP.md §4/§7/§8, LANGUAGE.md §9. Build disk+FS+drivers+apps, run every
> app headless with frame captures, inspect them, then panel/state/handoff/commit.
