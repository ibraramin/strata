# Tools/vrun/ — `vrun`

The operator CLI for the vCPU machine. It is the only place host I/O touches the stack: file reads
for assembly and images, transcript/trace writes, stdout/stderr. Machine semantics live in `vcpu`;
the shared loader/step core lives in `vmachine` (`Vm/`, also used by the wasm exhibit);
the CLI is a thin, deterministic driver.

```text
vrun asm <src.s> -o <out.vbin> [--base ADDR]
vrun disasm <in.vbin>
vrun run <in.vbin> [--headless] [--max-instr N] [--tick-instrs N]
                   [--trace FILE] [--transcript FILE] [--frame-out FILE.png]
                   [--keys "..."] [--disk FILE]
vrun lang build <main.vl> -o <out.vbin> [--base ADDR] [--rt0=halt|kernel]
                [--emit=asm|ir|ast] [--target=cpu|spark]
vrun disk pack <dir> -o <disk.img>
vrun test
```

## Commands

- **`asm`** — reads a source file, assembles it (with filesystem `.include` resolution relative to
  the including file), writes a `.vbin`, and prints the header summary to stderr. Assembler
  diagnostics are printed as `file:line:col: message`.
- **`disasm`** — decodes a `.vbin` and prints `0xADDR: 0xWORD  instruction` per word, using the
  header's `load_addr`. Reserved encodings print as `.word`; trailing payload bytes as `.byte`.
- **`run`** — validates the image, boots a machine with the timer, UART, keyboard, disk, GPU and
  framebuffer mapped, runs until HALT/trap/deadlock/budget, writes `--transcript` (every UART TX
  byte) and echoes those bytes to stdout. `--disk FILE` backs the disk controller with the file's
  bytes (512-byte sectors, zero-padded to a whole sector); without it the machine boots with a
  0-sector disk, which V-OS's `fs_init` rejects with a panic (the missing-disk path). `--frame-out`
  writes the final VRAM as a PNG (ABI §5: at run end, including HALT, budget and error ends) and
  prints `fnv=0x…` — a 64-bit FNV-1a of the 1,228,800 framebuffer bytes, the deterministic frame
  hash used by the golden tests. `--trace` writes one line per machine step:
  `STEP PC WORD -> NEXT TAG` (`exec`, `trap`, `irq`, `halt`, `unhandled`, `wfi`, `stopped`).
- **`disk pack <dir> -o <disk.img>`** (S7a) — builds a VBFS image (OS §6): a 16-byte superblock
  (`"VBFS" | version 1 | file_count | reserved`), a 64-entry table at sectors 1–4 (32-byte entries:
  `name[16]` NUL-padded, `flags` bit0 = executable, `base_lba`, `byte_len`, `reserved`), and data
  from sector 5 with each file starting on a sector boundary. Files are packed in **byte order of
  their names**, so the image is a pure function of the directory's contents; the last sector is
  zero-padded. A file whose first four bytes are the `.vbin` magic is marked executable (the kernel
  still validates the image header at spawn time). Rejected: >64 files, names longer than 15 bytes,
  names containing `/` or NUL, and non-regular files (`VBFS is a flat file store`).
- **`test`** — runs the `.s` conformance corpus from `tests/conformance` (located by walking up
  from the current directory). A case is `<name>.s` + `<name>.out` (exact transcript, missing =
  empty) + `<name>.exit` (expected exit code, missing = 0) + `<name>.keys` (optional `--keys`
  preload, same escapes as the CLI flag, missing = empty queue). Prints `PASS`/`FAIL` per case and a
  summary; exits 0 iff every case passes.
- **`lang build`** (S4a/S4b/S6a) — compiles a V-lang program to a `.vbin` (ABI §5): the frontend
  (`vlang::analyze`, imports resolved relative to the importing file), then the S4a backend
  (`vlang::backend::compile`), then the embedded runtime preludes are prepended and the combined
  unit is assembled with `vasm`. `--rt0=halt` (default) prepends `Language/runtime/rt0-halt.s`
  (`_start: call main; halt`) then `Language/runtime/mem.s` (`__memcpy`, `__memset`, `__strlen`,
  `__streq`); `--rt0=kernel` (S6a) prepends `Language/runtime/rt0-kernel.s` (`_start: call kmain;
  HALT 1` if it returns), then `OS/boot/trap.s` (trap entry/exit + machine-register helpers) and
  `mem.s`. All preludes are embedded with `include_str!`, so no build depends on the working
  directory. A kernel image must define `trap_handler(frame: *u32) -> *u32`; the entry is
  `#[entry] fn kmain() -> void`. `--rt0=kernel` with a non-zero `--base` still produces a coherent
  flat image at that base (the loader classes an image by `load_addr`, ABI §1); the kernel proper
  is base 0 (OS §1).
  `--emit=ast|ir|asm` prints the AST dump, the backend IR, or the exact final assembly unit to
  stdout and writes no image (`-o` then optional); otherwise `-o` is required; successful builds
  print the header summary like `asm`.
  `--target=spark` (S5) switches to the GPU shader dialect (`LANGUAGE.md` §9): one `shade`
  function, parse-only frontend plus the restricted spark checker, raw little-endian instruction
  words written to `-o <out.spark>` (no header, no runtime preludes). `--emit=asm` prints the spark
  listing, `--emit=ir` the words in hex, `--emit=ast` the parsed AST. `--base` and `--rt0=kernel`
  are usage errors for spark.

`--keys "..."` (S6b) preloads the keyboard queue at boot (MEMORY-MAP §7): the text is a byte
string with `\n`, `\t`, `\r`, `\0`, `\\` and `\xNN` escapes; anything else is a usage error
(exit 2). Scripted runs must carry their input here — a machine with an empty queue idles at the
prompt until the step budget ends the run. `--disk` (S7a) is implemented; the frozen `--window`
flag is still accepted by the parser and **rejected** with "not implemented yet" rather than
silently ignored (S8 owns it).

## Exit codes (frozen, ABI §5)

| Code | Meaning |
|---|---|
| 0 | success: the machine executed `HALT` with `a0 == 0` (and `asm`/`disasm`/`test` succeeded) |
| 1 | machine/run or tool failure: trap, deadlock, instruction budget, non-zero HALT, unreadable file, assembler diagnostics, bad image header |
| 2 | CLI usage error: unknown command/flag, missing argument, or a frozen flag this session does not implement |

## GPU and frame capture (S5)

`vgpu` is mapped in every boot: the framebuffer device at `0x0040_0000` (640×480 RGBA, 1,228,800 B)
and the GPU register block at `0x0060_0000` (control `0x0000`–`0x0FFF`, spark window
`0x1000`–`0x4FFF`). `SUBMIT` is synchronous (MEMORY-MAP §3): after the step that wrote it, the
shared `vmachine` drain borrows RAM plus both GPU regions (`Bus::split_mut`) and calls `process_pending`, which
drains `TAIL..HEAD` in order — spark work never advances `MTIME`. `--frame-out` reads the
framebuffer device after the run and encodes a PNG in `src/png.rs`: RGBA8, filter 0, zlib with
stored deflate blocks — byte-identical for identical pixels, by construction (no compressor
version or hash seed is involved).

## Loader rules (ABI §1)

Enforced by `vmachine::validate`/`boot` (`Vm/`), the shared core both this CLI and the wasm
exhibit boot through.

1. Header magic `0x4E49_4256` ("VBIN"), version 1, `image_size ≤ 4 MiB − 24`, and the declared size
   must equal the bytes after the header.
2. The payload must lie entirely in RAM (`0x0000_0000`–`0x003F_FFFF`); MMIO/VRAM targets are
   rejected.
3. Class caps by `load_addr`: `0x0` → kernel, ≤ 512 KiB; a slot base
   (`0x0010_0000 + i*0x1_0000`) → app, ≤ 48 KiB − 24; any other RAM base → generic, ≤ 4 MiB − 24 and
   no overlap with the kernel/slot region (`< 0x0018_0000` is rejected).
4. The payload is copied into zeroed RAM; `pc = entry`, `sp = stack_top`, `a0 = 0`, CSRs = 0.

## Run loop

The shared `vmachine::step_once` core owns the step loop (rather than `Machine::run_until`) so the timer's `MTIME` advances
with every retired CPU instruction: the timer is synced from `Machine::instr_count()` before each
step, exactly where interrupts are sampled. The budget still counts **machine steps** — one per
`Machine::step` call, including faulted fetches and WFI wake retires (the `run_until` rule from
`Cpu/README.md` v1 note 9).

- **HALT** → exit 0 iff `a0 == 0`; otherwise exit 1 with the status.
- **Unhandled trap** (`mtvec == 0`) → exit 1 naming cause/`mtval`/`pc`.
- **Suspended WFI** → if an enabled timer is armed and `mie` bit 0 is set, the runner fast-forwards
  `MTIME` to `MTIMECMP` and lets the wake retire; otherwise it is a **deadlock** (exit 1). No
  instruction budget is involved in the deadlock decision (ISA §8).
- **Budget** (`--max-instr`, default 10,000,000) → exit 1 naming the pc.

Defaults: `--headless` (the only mode in S2), `--max-instr 10000000`, `--tick-instrs 50000`
(MEMORY-MAP §5). `MTIME` advances with retired CPU instructions; the only extra term is the tick
offset granted by the WFI fast-forward, so a wake never falsifies the instruction time base.

## Determinism

Same image + same flags = same transcript, trace, step count and exit code. There is no wall clock,
no randomness, no thread timing: the tick source is the retired-instruction count divided by
`--tick-instrs`.

## Tests

```sh
cargo test -p vrun
cargo clippy -p vrun --all-targets -- -D warnings
```

`tests/cli.rs` covers the hello transcript, disassembly, every exit-code path (halt 3, trap,
deadlock, budget, usage, bad header, class caps), partial transcripts on failure, the corpus
runner, and `lang build` argument/exit-code behavior (including the `--rt0=kernel` image build and
its composed preludes).
