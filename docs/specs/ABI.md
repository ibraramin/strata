# ABI & Image Format v1.2 (FROZEN)

Status: **frozen v1.2 (S0; v1.2 = ADR-0004 additive minor bump: syscalls 21 `wait_gen`, 22
`pid_gen`; v1.1 was ADR-0003 syscall 20 `poll_key`, error −8)**.
Changes require an ADR in `docs/adr/` + a version bump in this header.
Covers the binary image header, boot protocol, calling convention, syscall ABI, and the build
pipeline contract. Instruction semantics: ISA.md. Devices: MEMORY-MAP.md. The CLI surface is
frozen for existing flags; new flags may be added without an ADR as long as existing invocations
and exit codes keep working.

## 1. `.vbin` image format

Header (24 bytes, little-endian), immediately followed by the payload:

| Off | Field | Type | Meaning |
|---|---|---|---|
| 0x00 | magic | u32 | `0x4E49_4256` (bytes `56 42 49 4E` = "VBIN" LE) |
| 0x04 | version | u32 | 1 |
| 0x08 | entry | u32 | absolute entry address |
| 0x0C | load_addr | u32 | payload load address |
| 0x10 | image_size | u32 | payload length in bytes |
| 0x14 | stack_top | u32 | initial `sp` |

Loader rules (implemented by `vrun`, S2):

1. Validate magic/version and `image_size <= 4 MiB - 24`; RAM is zeroed first.
2. Payload must lie entirely in the RAM region (`0x0000_0000`–`0x003F_FFFF`); reject MMIO/VRAM targets.
3. Enforce class caps by `load_addr`: `0x0` → kernel, payload ≤ 512 KiB; a slot base
   (`0x0010_0000 + i*0x1_0000`) → app, payload ≤ 48 KiB − 24 B; any other RAM base → generic,
   payload ≤ 4 MiB − 24 and must not overlap the kernel/slot regions declared in MEMORY-MAP §1.
4. Copy payload to `load_addr`; set PC = `entry`, `sp = stack_top`, `a0 = 0`, CSRs = 0.
5. The image is flat — no segments, no relocations, no linker. One image = one bootable unit.

Kernel image: `load_addr = 0x0000_0000`, `stack_top = 0x000F_0000`, max payload 512 KiB.
App image: `load_addr = slot_base`, `stack_top = slot_base + 0x1_0000`, max payload 48 KiB − 24 B.

## 2. Calling convention

- **Arguments:** args 0–3 in `a0`–`a3`; args 4–7 pushed right-to-left (arg7 first, arg4 last)
  so that arg4 sits at `0(sp)` on entry. Caller removes stack arguments after return.
- **Return:** `a0` (all v1 types are ≤32-bit or pointers); `a1` is a secondary result register,
  normally unused by v1 codegen (reserved for future 64-bit values), and is an ordinary
  caller-saved GPR otherwise.
- **Callee-saved:** `sp`, `fp`, `s0`–`s5`. **Caller-saved:** `ra`, `a0`–`a3`, `t0`–`t14`, `sn`.
  `gp`, `r29` are reserved and read 0. The compiler uses `fp` as a normal callee-saved register
  (may be unused).
- **Stack:** grows down, always 4-byte aligned; frame sizes are multiples of 4. No 16-byte rule.
- **Aggregates** (structs/arrays) are passed and returned **by pointer** to caller-owned storage;
  a function may not return an aggregate by value (compile error in v1). Callees must not retain
  pointer arguments beyond the call.
- **Sub-word values** (`i8/u8/bool/char`, `i16/u16`) are widened to 32 bits in argument/return
  registers (zero-extended for unsigned, sign-extended for signed) and narrowed on store.
- **Symbols:** no mangling; `extern fn name(...)` binds to the assembly symbol `name`. Duplicate
  top-level symbol = compile error. Language functions and assembly share one namespace.
- **Trap/syscall boundary:** `ECALL` preserves all registers except `a0`/`a1` (results) — the trap
  handler saves and restores the full frame, so the handler only mutates the saved `a0`/`a1` slots.
  `sn` carries the syscall number. The handler advances `mepc` by 4 before `MRET`.

## 3. Syscall ABI (frozen numbers)

`sn` = number, args in `a0`–`a3`, return in `a0`. Errors are negative values; the only non-negative
failure convention is `alloc` returning 0.
FDs: `1` = serial+fbcon (mirrored), `2` = fbcon only, `3+` = files. `0` is invalid (EBADF).

| # | Name | Arguments | Returns |
|---|---|---|---|
| 0 | exit | a0 = status | does not return; status is the app exit status (i32), reported to the parent |
| 1 | write | a0 = fd, a1 = buf ptr, a2 = len | bytes written, or negative error |
| 2 | read_key | — | next byte 0–255 (blocks), or negative error |
| 3 | yield | — | 0 |
| 4 | sleep | a0 = ticks | 0 |
| 5 | open | a0 = path ptr (`*u8`, NUL-terminated, absolute `/name`), a1 = flags (0 = read) | fd ≥ 3 or negative error |
| 6 | read | a0 = fd, a1 = buf ptr, a2 = len | bytes read (0 = EOF) or negative error |
| 7 | close | a0 = fd | 0 or negative error |
| 8 | spawn | a0 = path ptr (absolute `/name`) | pid ≥ 1 or negative error |
| 9 | wait | a0 = pid | exit status or negative error; binds the pid's current holder generation implicitly (ADR-0004) |
| 10 | time | — | ticks since boot (i32, wraps) |
| 11 | alloc | a0 = bytes | pointer to 4-byte-aligned block, or 0 |
| 12 | free | a0 = block ptr | 0 |
| 13 | gpu_submit | a0 = command record ptr, a1 = count, a2 = flags (bit0 = append PRESENT) | 0 or negative error |
| 14 | getpid | — | pid ≥ 1 |
| 15 | ps | a0 = buffer ptr, a1 = max entries | entries written, or negative error; entry format below |
| 16 | readdir | a0 = index (0-based), a1 = name buffer ptr, a2 = buffer len | name length (0 = end of list), or negative error |
| 17 | console_clear | — | 0 |
| 18 | meminfo | a0 = buffer ptr (2 × u32: used, free) | 0 or negative error |
| 19 | gpu_upload_shader | a0 = slot (0–3), a1 = program ptr, a2 = byte length | 0 or negative error |
| 20 | poll_key | — | next byte 0–255, or −8 EAGAIN if the queue is empty (never blocks) |
| 21 | wait_gen | a0 = pid, a1 = generation (≥ 1) | exit status or negative error; the generation must exactly match the pid's current holder or the call returns −7 ECHILD immediately and never blocks (ADR-0004) |
| 22 | pid_gen | a0 = pid | the generation of the pid's current holder (> 0), or −7 ECHILD if there is no holder (ADR-0004) |

Error values: `-1` ENOENT, `-2` EBADF, `-3` ENOMEM, `-4` EINVAL, `-5` EBUSY, `-6` ENOSPC,
`-7` ECHILD (wait on non-child / unknown pid), `-8` EAGAIN (`poll_key` on an empty queue).
New syscalls are append-only (20, 21, …). Syscalls 21/22 reuse −7 ECHILD; no new error code
(ADR-0004). Syscall 9 (`wait`) is unchanged: it binds the pid's current holder generation
implicitly, whereas `wait_gen` (21) requires the caller to name that generation exactly.

`ps` entry format (32 bytes, packed): `pid u32`, `state u32` (0 FREE, 1 READY, 2 RUNNING,
3 WAITING, 4 ZOMBIE), `name[16]` (NUL-padded), `slot u32`, `exit_code u32`.
`readdir` returns the name bytes for the index-th file (no NUL required); 0 means end of list.
`meminfo` writes two u32s (`used`, `free`) into the caller buffer.

`read_key` semantics: block until a byte is available. With interrupts enabled the kernel sleeps
(`WFI` until keyboard IRQ / timer slice); kbd queue empties only when the host has no input, so
headless scripts must preload `--keys` (tests do).

`poll_key` (syscall 20, ADR-0003) is the non-blocking sibling of `read_key`: it returns the next
queued byte 0–255 immediately, or −8 EAGAIN when the queue is empty, and never blocks (it does not
read `DATA` on an empty queue). Callers that poll in a loop own the pacing (pair with `sleep`).

## 4. Boot / runtime contract

Two runtime entry variants ship in `Language/runtime/` (assembly, allowed by the language contract):

- `rt0-halt.s` — `_start`: `call main`, `HALT` with `a0` = main's return value. Used by apps/tests.
- `rt0-kernel.s` — the kernel's only entry shim: `_start` → `call kmain`; if it returns, `HALT`
  with status 1. The kernel does not define a second `_start`; its trap stub lives in
  `OS/boot/trap.s` and is installed via `mtvec` from `kmain`.

`vrun lang build` builds the final assembly as: runtime source + compiled program source in one
assembler unit (single flat image). The compiler emits symbolic labels; the assembler resolves
them. `--base` sets the image load address (kernel 0, app slot bases per OS spec). Stack-top rule
for both `asm` and `lang build`: `--base 0` → `0x000F_0000`; otherwise `base + 0x1_0000`.

## 5. Toolchain CLI contract (frozen surface; flags may be added)

```
vrun asm <src.s> -o <out.vbin> [--base ADDR]
vrun disasm <in.vbin>
vrun run <in.vbin> [--headless] [--window]      ; default: --headless
                   [--max-instr N] [--tick-instrs N]
                   [--trace FILE] [--transcript FILE]
                   [--frame-out FILE.png] [--keys "..."]
                   [--disk FILE]
vrun lang build <main.vl> -o <out.vbin> [--base ADDR] [--rt0=halt|kernel]
                [--emit=asm|ast|ir]
                [--target=cpu|spark]     ; spark emits raw spark program bytes
vrun disk pack <dir> -o <disk.img>
vrun test
```

`--headless` is the default; `--window` is opt-in. `disasm` uses the header's `load_addr` (no
`--base`). `asm`/`lang build` bias labels and `.org` by `--base` (ISA §9); the header carries the
final addresses.

Exit codes: `0` = success (machine HALTed with `a0 == 0`), `1` = machine/run failure
(trap, deadlock, instruction budget, non-zero HALT), `2` = CLI usage error. Diagnostics → stderr.
`--transcript FILE` captures every UART TX byte; `--frame-out` writes the final VRAM as PNG at
run end (HALT, budget, or error).

## 6. Determinism requirements

Same image + same flags + same input bytes = identical transcript, framebuffer, instruction count,
and trap sequence. No wall clock, no host randomness, no thread timing in machine behavior.
The tick model (MEMORY-MAP §5) is the only time source; `--tick-instrs` is the only knob.
