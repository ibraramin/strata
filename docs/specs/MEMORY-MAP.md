# Memory Map & Devices v1 (FROZEN)

Status: **frozen v1 (S0)**. Changes require an ADR + version bump.
All addresses are physical (single address space). Multi-byte registers are little-endian.
Unmapped access = fault (ISA §5); writes to read-only registers are ignored.

## 1. Address space

| Range | Size | Owner | Notes |
|---|---|---|---|
| `0x0000_0000`–`0x0007_FFFF` | 512 KiB | kernel image | loaded from `kernel.vbin` at 0 |
| `0x0008_0000`–`0x000D_FFFF` | 384 KiB | kernel heap | allocator-owned after boot |
| `0x000E_0000`–`0x000E_FFFF` | 64 KiB | kernel stack | top `0x000F_0000`, grows down |
| `0x000F_0000`–`0x000F_FFFF` | 64 KiB | trap stack | top `0x0010_0000`, grows down; `mscratch` points here |
| `0x0010_0000`–`0x0017_FFFF` | 8 × 64 KiB | app slots 0–7 | slot i base = `0x0010_0000 + i*0x1_0000`; stack top = base+`0x1_0000`; image ≤ 48 KiB |
| `0x0018_0000`–`0x003F_FFFF` | 2.5 MiB | reserved RAM | zeroed, unused v1 |
| `0x0040_0000`–`0x0052_BFFF` | 1,228,800 B | framebuffer VRAM | 640×480×32 bpp, RGBA bytes |
| `0x0060_0000`–`0x0060_0FFF` | 4 KiB | GPU control regs | §3 |
| `0x0060_1000`–`0x0060_4FFF` | 16 KiB | spark program window | 4 slots × 4 KiB, §4 |
| `0x0070_0000`–`0x0070_0FFF` | 4 KiB | timer | §5 |
| `0x0070_1000`–`0x0070_1FFF` | 4 KiB | UART console | §6 |
| `0x0070_2000`–`0x0070_2FFF` | 4 KiB | keyboard | §7 |
| `0x0070_3000`–`0x0070_3FFF` | 4 KiB | disk controller | §8 |
| everything else | — | unmapped | access fault |

Pixel format: bytes in memory are `R, G, B, A`; as a little-endian `u32` that is
`0xAABBGGRR`. Alpha is stored but not blended in v1. Framebuffer row stride = 640×4 = 2560 B.

## 2. Reset state

RAM zeroed; PC = image entry; `sp` = header stack_top; `a0 = 0`; all CSRs 0; UART `CTRL` reset
value `0b11` (enabled, host echo on); frame counter = 0.

## 3. GPU control registers (`0x0060_0000`)

| Off | Name | Access | Meaning |
|---|---|---|---|
| 0x00 | STATUS | RO | bit0 busy, bit1 irq pending (reserved v1), bit2 ready (always 1) |
| 0x04 | IRQ_ACK | WO | write 1 clears IRQ/status bits |
| 0x08 | CMD_HEAD | RW | next ring entry index the CPU will publish |
| 0x0C | CMD_TAIL | RO | next ring entry to execute (GPU-owned; equals CMD_HEAD when idle) |
| 0x10 | RING_BASE | RW | RAM address of ring (must be 4-aligned) |
| 0x14 | RING_SIZE | RW | number of 32-byte entries; power of two; max 256 |
| 0x18 | FB_WIDTH | RO | 640 |
| 0x1C | FB_HEIGHT | RO | 480 |
| 0x20 | FRAME_COUNT | RO | incremented on each PRESENT |
| 0x24 | SUBMIT | WO | write 1: execute all entries `TAIL..HEAD` (synchronously) |

**Execution model:** `SUBMIT` is synchronous and deterministic — the GPU consumes every pending
entry in order (`TAIL` advances to `HEAD`), incrementing FRAME_COUNT for each PRESENT. No GPU IRQ
in v1. Ring is a circular buffer of 32-byte records; index arithmetic
is `index & (RING_SIZE-1)`. Spark instructions executed inside a `SHADE` are not CPU instructions:
they do not advance the tick counter (MTIME).

### 3.1 Command record (32 bytes = 8 × u32)

| Word | Name |
|---|---|
| 0 | `op` |
| 1 | `a` |
| 2 | `b` |
| 3 | `c` |
| 4 | `d` |
| 5 | `e` |
| 6 | `f` |
| 7 | `g` |

Coordinates are packed `u32`: `x | (y << 16)`, sizes `w | (h << 16)`, colors `0xAABBGGRR`.

| Op | Name | Arguments |
|---|---|---|
| 1 | FILL | a = xy, b = wh, c = color |
| 2 | LINE | a = x0y0, b = x1y1, c = color |
| 3 | TRI | a = x0y0, b = x1y1, c = x2y2, d = color (flat, top-left fill rule, clipped) |
| 4 | SPRITE | a = src RAM addr, b = dst xy, c = wh, d = color key (`0xFFFF_FFFF` = opaque copy); source is RGBA8888 rows of `w` pixels |
| 5 | SHADE | a = spark program 0–3, b = xy, c = wh, d–g = uniforms u0–u3 (the SHADE rect is clipped to the framebuffer) |
| 6 | PRESENT | none; flushes VRAM to the host window/exhibit (headless: counts frames only) |
| 7–255 | — | reserved: ignore + count as completed (do not fault) |

Clipping: all drawing is clipped to 640×480. Out-of-range source addresses in SPRITE = no-op
(no fault). TRI uses integer edge functions; a pixel is covered if all three edge functions are
≥ 0 (top-left convention: strictly > 0 for edges that are not top/left).

## 4. spark window (`0x0060_1000`)

Four program slots of 4 KiB each (`slot i` at `0x0060_1000 + i*0x1000`), one selected at a time.

| Off | Name | Access | Meaning |
|---|---|---|---|
| 0x00 | PROG_SEL | RW | program slot 0–3 |
| 0x04 | ADDR | RW | byte offset within the selected slot (0–4095) |
| 0x08 | DATA | WO | write one byte at ADDR; ADDR does not auto-increment (compiler emits both writes) |
| 0x0C | LEN | RW | program length in bytes for the selected slot (1–4096) |
| 0x10 | EXEC_NOTE | RO | reserved, reads 0 |

Programs are executed only via command op 5 (`SHADE`), which runs the program for each pixel of
the rect with `r0 = x<<16`, `r1 = y<<16`, `r2 = w<<16`, `r3 = h<<16`, `r4–r7 = u0–u3`,
and writes `r31` (RGBA8888) to the pixel. Spark ISA is defined in LANGUAGE.md §9.

## 5. Timer (`0x0070_0000`)

| Off | Name | Access | Meaning |
|---|---|---|---|
| 0x00 | MTIME_LO | RO | 64-bit tick counter, low word |
| 0x04 | MTIME_HI | RO | high word |
| 0x08 | MTIMECMP_LO | RW | comparator, low word |
| 0x0C | MTIMECMP_HI | RW | high word (write any half to ack/re-arm) |
| 0x10 | CTRL | RW | bit0 enable timer interrupt |

- **Time model:** deterministic. One tick = 50,000 retired **CPU** instructions by default; runner
  flag `--tick-instrs N` overrides. Spark instructions inside a synchronous `SHADE`, GPU raster
  work, and disk transfers do not advance MTIME. `MTIME` increments while the CPU runs and is
  fast-forwarded during `WFI`+armed timer / blocking sleep.
- IRQ line 0 asserted while `CTRL.enable=1` and `MTIME >= MTIMECMP`. Writing either MTIMECMP half
  clears the pending IRQ (and re-arms with the new value).
- The kernel programs MTIMECMP = now + 10 for a 10-tick (nominal 10 ms) scheduler slice.

## 6. UART console (`0x0070_1000`)

| Off | Name | Access | Meaning |
|---|---|---|---|
| 0x00 | TX | WO | write byte → host transcript/stdout (and exhibit terminal) |
| 0x04 | STATUS | RO | bit0 tx_ready (always 1), bit1 rx_ready (reserved, always 0) |
| 0x08 | CTRL | RW | bit0 enable, bit1 host echo; reset value `0b11` |
| 0x0C | RX | RO | reserved v1: reads 0 (input comes from keyboard) |

Writes while `CTRL.enable=0` are dropped. Runner captures every transmitted byte in the transcript
(file and/or exhibit terminal). Byte stream semantics: fd 1 writes are mirrored to both consoles
by the kernel (OS.md §7).

## 7. Keyboard (`0x0070_2000`)

| Off | Name | Access | Meaning |
|---|---|---|---|
| 0x00 | STATUS | RO | bit0 data available |
| 0x04 | DATA | RO | pop next byte (0…255); 0 when empty (also clears IRQ when empty) |
| 0x08 | IRQ_ACK | WO | write 1 clears pending IRQ |
| 0x0C | COUNT | RO | queued bytes |

- IRQ line 1 asserted when the queue becomes non-empty (host keypress or scripted input).
- Kernel reads DATA until empty; queue capacity 256 bytes; overflow drops newest.
- Scripted input: runner `--keys "..."` pre-fills the queue at boot; newline = `\n`.

## 8. Disk controller (`0x0070_3000`)

PIO sector device backed by a host file / embedded image (`disk.img`, 512-byte sectors).
Synchronous: a command completes before the write retires.

| Off | Name | Access | Meaning |
|---|---|---|---|
| 0x00 | LBA | RW | sector number |
| 0x04 | CMD | WO | 1 = read sector → DATA window; 2 = write DATA window → sector |
| 0x08 | STATUS | RO | bit0 busy (always 0 between ops), bit1 error, bit2 ready (always 1) |
| 0x0C | SECTOR_COUNT | RO | total sectors |
| 0x100–0x2FF | DATA | RW | 512-byte transfer window |

Out-of-range LBA → error status set, DATA unchanged, no fault. The device never raises an IRQ in v1.

## 9. IRQ assignment (frozen)

| Line | Source | Ack |
|---|---|---|
| 0 | timer | write MTIMECMP |
| 1 | keyboard | read DATA / write IRQ_ACK |
| 2 | GPU | reserved v1 |
