# Active context — VL Stack

## Current

- **S7b complete: the four demo apps run inside the machine.** `paint` (slot 1: fills / line fan /
  96-triangle sunburst / 64×64 sprite gallery), `snake` (slot 2: 20×15 timer-paced turns, LCG
  apple, exit = score), `plasma` (slot 3: the shader is compiled at build time to spark and
  uploaded through the driver, full-screen 640×480 SHADE with `u0 = tick << 8`) and `vtext` (slot
  4: `/README` paginated on the fbcon) all load from `build/disk.img` as pid-1 children.
- **Spark pipeline**: `OS/build.sh` runs `vrun lang build OS/apps/shader.vl --target=spark` (69
  instructions / 276 B) and generates `build/gen/plasma_bytes.vl` (a `\xNN` byte string +
  `PLASMA_SHADER_LEN`), which `plasma.vl` imports; the app uploads it with syscall 19. The
  generator fails closed on empty/short spark output.
- **Disk**: seven files (`/shell`, `/paint`, `/snake`, `/plasma`, `/vtext`, `/gputest`, `/README`),
  213 sectors. Shell help names the app set; bare names and `run <app>` both work.
- **Smoke**: OS §10's S7b script + one app run (`help\nls\ncat /README\nrun vtext\nq\nexit\n`),
  committed with its transcript fragments; `cargo test -p vrun --test smoke` = 2 passed.
- Gate 9/9 on the final tree (paint 29.3 M, snake 27.5 M, plasma 27.0 M, vtext 35.1 M steps, all
  exit 0); workspace 525 passed + 1 ignored; 3/3 byte-identical determinism for all four apps;
  @vision PASS on all four required PNGs (plus the two extra paint scenes). Panel: R1/R2/Q1
  APPROVED, Q2 evidence findings closed and re-gated.
- **Next:** S8 — the wasm32 exhibit (`docs/sessions/S8-showcase.md`). Fresh session.

## Recent decisions

- (S0) Rust workspace; custom 32-bit RISC ISA, machine mode only (ADR-0001).
- (S0) GPU MMIO + 32-byte ring + spark; V-lang strict C-like; V-OS single space, 8 slots, VBFS.
- (S1) `vcpu` = `no_std` + `alloc`, no unsafe, zero deps; devices are bus regions over 4 MiB RAM.
- (S2) `vasm`/`vdev` stay `no_std` + `alloc`, zero deps; `.include` only through `IncludeResolver`.
- (S2) `li`/`la` = `LUI`+`ORI`; layout is a size fixpoint.
- (S3) `vlang` library is I/O-free; imports via injected `SourceProvider`; deterministic dumps.
- (S4a) Spill-all codegen (`frame = 40 + 4·nregs`), ABI §2 calls, typed sub-word accesses.
- (S4b) Aggregates are memory-only; copy-on-assign via `__memcpy`; typed loads/stores.
- (S5) vgpu is two devices (`Vram` + `Gpu`); `Bus::split_mut` is the runner hook; SUBMIT drains
  synchronously; spark work never advances MTIME.
- (S6a) Trap frame = 33 words (`x0`–`x31` + `mepc`) matching OS §3 `saved_frame[33]`; the stub
  always restores a PCB frame (the interrupted one is copied first) or idles on null.
- (S6a) Kernel preludes are `include_str!`-embedded (`rt0-kernel.s`, `OS/boot/trap.s`, `mem.s`);
  `trap_entry` must never sit at address 0 (`mtvec == 0` = no handler).
- (S6a) Heap header = `{size_and_magic (0xA5 top byte | 24-bit size incl. header), next}`; min
  block 12 B; split when the remainder ≥ 12; free coalesces next then previous; magic mismatch
  panics.
- (S6b) Completed syscalls write `frame[4]` and advance `frame[32]` by 4; `read_key`/`wait` block
  with `mepc` on the `ecall` and re-execute on wake; `sleep` completes eagerly + a deadline.
- (S6b) Wait kind/deadline are two 8-entry heap arrays beside the frozen PCB; wake by kind on
  keyboard IRQ / child exit / timer deadline (wrap-safe compare).
- (S6b) `exit` frees the slot (zombies do not occupy it) and leaves the PCB ZOMBIE for `wait`;
  `wait` requires `parent == caller`, else `-ECHILD`.
- (S6b) `ps` writes ABI §3's 32-byte record and the shell self-checks it with a sentinel fill.
- (S7a) `vdev::Disk` is a synchronous PIO model; a partial image is zero-padded, an empty image is
  0 sectors (the missing-disk panic), a bad LBA sets the error bit and leaves DATA unchanged.
- (S7a) `vrun disk pack` writes exactly OS §6 (superblock sector 0, 64×32 B table at 1–4, data from
  5, sorted names, sector-aligned, zero-padded); `--disk FILE` is a host-file load; no `--disk`
  means an empty disk.
- (S7a) `fs_init` validates the superblock and every table entry before the shell exists and panics
  with `PANIC: disk: missing or empty` / `PANIC: fs: bad …`.
- (S7a) One 16-entry kernel descriptor table (fds 3–18) with owner pids; `exit` closes the caller's
  fds; `readdir` returns the full name length, copying up to the caller's buffer length.
- (S7a) Spawn validates everything before copying, creates the PCB before the payload copy so a
  full table is `-ENOSPC` with no slot write, and copies the payload last.
- (S7a) GPU: 128-entry heap ring, monotonic HEAD (`HEAD & 127`), CMD_HEAD then SUBMIT; spark upload
  through PROG_SEL/LEN/ADDR/DATA; apps stay behind syscalls.
- (S7a) `gputest` homes the console (syscall 17) before drawing so the shell's trailing lines do
  not scroll the scene; its red band is a hand-encoded MOVI/PACK/HALT spark program.
- (S7a) `OS/build.sh` packs `build/fs/{shell,gputest,README}` into `build/disk.img`; the embedded
  image generator and the demo/crash apps are removed (OS §3 S7a).
- (S7a) The committed smoke is the S7a stage script; a second smoke test boots four bad disks to pin
  the spawn/FS panic paths, and both tests hold the build mutex for their whole body.
- (S7b) plasma's shader is compiled at build time (`--target=spark`, 69 instructions) into
  `build/gen/plasma_bytes.vl` (a `\xNN` byte string, since v1 has no array literals) and uploaded
  via syscall 19; `u0 = tick << 8`, three sleep-paced full-screen SHADEs with PRESENT, `q` exits.
- (S7b) paint's four scenes are one submit each (≤97 records of the 128-entry ring); scene 4
  repaints the full frame first and keeps its sprites below a header strip so text never overprints.
- (S7b) snake is turn-based at a timer pace because v1 has no non-blocking key poll; a tail-vacate
  move is legal, walls/body exit with the score, allocations are freed on every exit path.
- (S7b) vtext paginates 26 newline rows per page with a `console_clear` before each page; the
  shipped `/README` wraps at 78 columns so nothing wraps on the 80-column console.
- (S7b) every app homes the console before drawing (no self-scroll) and prints only a few lines;
  the four app runs are 27–35 M steps in release.

## In progress

- Nothing. S7b is closed; S8 has not started.

## Next up (in order)

1. S8 wasm exhibit (`docs/sessions/S8-showcase.md`): wasm32 raw-C-ABI build + static exhibit
   (screen, terminal, trace, docs), node smoke, browser PNG inspected.
2. S9 buffer/hardening (console scroll cost, register allocator, `__memcpy` word path, `wait` pid
   generation, FS hardening, a non-blocking key poll if needed).

## Blockers

- None. Founder action: `docs/NORTH-STAR.md` "Current stage" still says S1 (founder-owned; agents
  must not edit it).

## Guardrails

- Frozen contracts in `docs/specs/`; changes need an ADR + version bump.
- One session = one brief; cuts only from the ROADMAP ordered list; stop at ~2× a brief.
- Every session ends with gate → 4-lane panel → handoff/state/CHANGELOG → commit → fresh session.
- `vcpu` is host-I/O-free and deterministic; `vasm`/`vdev`/`vgpu` are too; `vlang`'s library has no
  I/O and file handling lives in its bin and `vrun`; the kernel is V-lang + two asm shims.
- Visual sessions require an inspected screenshot + vision verdict + sha256 in the handoff.
- Kernel runs need `--disk build/disk.img` (no disk = the deliberate panic path).
