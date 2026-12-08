# Active context — VL Stack

## Current

- **S7a complete: disk, VBFS, GPU driver.** V-OS boots from `build/disk.img`: the kernel mounts
  VBFS (`fs_init` panics on a missing/foreign disk), the shell (`/shell`, pid 1) loads from the
  disk, `ls`/`cat`/`hexdump` read real files, and apps spawn from the filesystem with full header
  validation. The embedded app table, `demo` and `crash` are gone.
- **Disk**: `vdev::Disk` (PIO at `0x0070_3000`, 512-byte DATA window, no IRQ, error bit on a bad
  LBA) backed by `vrun run --disk FILE`; `vrun disk pack <dir> -o <img>` builds the OS §6 VBFS
  image (superblock, 64-entry table, sector-aligned data, sorted names, validation).
- **FS**: one 16-entry descriptor table (fds 3–18, owner-checked, closed on exit), `/name` lookup,
  byte-range `read` with EOF, `readdir` enumeration; read-only and flat by contract.
- **GPU driver**: a 128-entry heap ring with a monotonic HEAD; `gpu_submit` (records + optional
  PRESENT) and `gpu_upload_shader` (PROG_SEL/LEN/ADDR/DATA). `apps/libv.vl` has GPU record
  builders; apps never touch MMIO.
- **`gputest`** (slot 5): homes the console, uploads a 3-instruction spark program, submits a
  deterministic FILL/LINE/TRI/SHADE scene with PRESENT, exits 0. Gate frame sha256 `bbd668b2…`,
  boot console sha256 `4dc61d9f…`, @vision PASS on both.
- Gate 9/9 on the final tree (boot `steps=119944975 exit=0`; missing-disk `steps=20960149 exit=1`
  with `PANIC: disk: missing or empty`); workspace 525 passed + 1 ignored; vdev+vgpu 86; clippy
  clean; corpus 11/11; 3/3 byte-identical determinism. Panel: round 1 fixed a smoke-test build race
  and two evidence gaps; rounds 2–3 APPROVED across all four lanes.
- **Next:** S7b — the four demo apps (`paint`, `snake`, `plasma`, `vtext`) from the disk. Fresh
  session, paste the kickoff from `docs/sessions/S7b-apps.md`.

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

## In progress

- Nothing. S7a is closed; S7b has not started.

## Next up (in order)

1. S7b apps (`docs/sessions/S7b-apps.md`): `paint`, `snake`, `plasma` (build-time spark compile →
   upload), `vtext`; seven-file disk; four inspected PNGs.
2. S8 wasm exhibit → S9 buffer/hardening (console scroll cost, register allocator, `__memcpy`
   word path, `wait` pid generation, FS hardening).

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
