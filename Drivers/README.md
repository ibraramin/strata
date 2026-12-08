# Drivers/ — `vdev`

Deterministic models of the machine's simple devices, implementing `vcpu::Device`. The crate
ships the UART console, the timer, the keyboard and the PIO disk controller.

- **Host-I/O-free:** `#![no_std]` (+ `alloc`), no `unsafe`. The runner feeds the timer, drains
  the UART's transcript, preloads the keyboard and hands the disk its image bytes; nothing here
  reads files, clocks or threads.
- **Registers are frozen** in `docs/specs/MEMORY-MAP.md` §5–8. Multi-byte registers are
  little-endian; wide CPU accesses are handled atomically per register.

## UART console (`0x0070_1000`) — `uart::Uart`

| Off | Name | Access | Behaviour |
|---|---|---|---|
| 0x00 | TX | WO | write byte → transcript (dropped while `CTRL.enable = 0`) |
| 0x04 | STATUS | RO | `0b01`: tx_ready always 1, rx_ready always 0 (reserved v1) |
| 0x08 | CTRL | RW | bit0 enable, bit1 host echo; **reset value `0b11`** |
| 0x0C | RX | RO | reserved v1, reads 0 |

`SH`/`SW` to a byte-wide register transmit **one** byte (the low byte), matching a hardware latch.
`transcript()` / `take_transcript()` are the sink `vrun --transcript` uses. Input comes from the
keyboard model (`0x0070_2000`); v1 UART RX is reserved.

## Timer (`0x0070_0000`) — `timer::Timer`

| Off | Name | Access | Behaviour |
|---|---|---|---|
| 0x00 | MTIME_LO | RO | tick counter low word |
| 0x04 | MTIME_HI | RO | tick counter high word |
| 0x08 | MTIMECMP_LO | RW | comparator low word |
| 0x0C | MTIMECMP_HI | RW | comparator high word |
| 0x10 | CTRL | RW | bit0 enable timer interrupt |

**Tick model.** One tick = `tick_instrs` retired CPU instructions (default 50,000). The runner calls
`set_retired(machine.instr_count())` before every step; `MTIME = tick_offset + retired /
tick_instrs`, where `tick_offset` only grows with the WFI fast-forward. Time is a pure function of
the instruction stream plus skipped idle ticks (no wall clock). Spark/GPU/disk work never advances
it.

**IRQ line 0** is level-asserted while `CTRL.enable = 1`, a comparator value has been written
(`armed`), and `MTIME >= MTIMECMP`. Writing either comparator half re-arms with the new value; a
value above `MTIME` de-asserts the line (the level-model reading of "writing either half clears the
pending IRQ"). Byte and halfword writes perform a read-modify-write of the addressed half and
re-arm.

**WFI hook.** `fast_forward_to_deadline()` adds the skipped ticks to `tick_offset` so `MTIME`
reaches `MTIMECMP` without falsifying the retired-instruction count — after a wake a tick still
costs `tick_instrs` instructions. It refuses when the timer is disabled/unarmed or already pending.
The runner uses it after `WFI` suspends the CPU; if the timer cannot ever assert line 0 (or `mie`
bit 0 is clear), the suspend is a deadlock instead.

## Keyboard (`0x0070_2000`) — `keyboard::Keyboard`

| Off | Name | Access | Behaviour |
|---|---|---|---|
| 0x00 | STATUS | RO | bit0 data available |
| 0x04 | DATA | RO | pop one byte (0–255); reads 0 when empty, and an empty read clears the IRQ |
| 0x08 | IRQ_ACK | WO | write 1 clears the pending IRQ |
| 0x0C | COUNT | RO | queued bytes |

Queue capacity 256 bytes; overflow **drops the newest** byte (MEMORY-MAP §7). **IRQ line 1** is
asserted when a byte arrives on an empty queue; it stays asserted through DATA pops until IRQ_ACK
is written or DATA is read while empty. DATA is read-only (writes are ignored). Bytes arrive only
from `Keyboard::push` or `Keyboard::with_keys` — the runner's `--keys` preload at boot — so input
is deterministic and host-independent.

## Disk (`0x0070_3000`) — `disk::Disk`

| Off | Name | Access | Behaviour |
|---|---|---|---|
| 0x00 | LBA | RW | sector number for the next command |
| 0x04 | CMD | WO | 1 = read sector → DATA window; 2 = write DATA window → sector |
| 0x08 | STATUS | RO | bit0 busy (always 0), bit1 error, bit2 ready (always 1) |
| 0x0C | SECTOR_COUNT | RO | total sectors |
| 0x100–0x2FF | DATA | RW | 512-byte transfer window |

Commands complete synchronously (a command retires before the CPU's write does). An out-of-range
`LBA` sets the error bit and leaves the DATA window unchanged; a successful command clears it.
Reserved command values are ignored. The device raises **no IRQ** in v1 and never faults.
`Disk::with_image(base, bytes)` zero-pads a partial image to a whole sector
(`sector_count = ceil(len / 512)`); an empty image has 0 sectors, which the kernel's `fs_init`
reports as a missing disk. Byte, halfword and word accesses to the window are supported (a wide
access whose byte range would leave the window is dropped whole); the kernel reads sectors with
word loads (`disk_word`).

Writes exist for the frozen contract (`CMD 2`) but the v1 filesystem is read-only, so the kernel
never issues them; `--disk` images are built by `vrun disk pack` and treated as immutable at run
time.

## Tests

```sh
cargo test -p vdev
cargo clippy -p vdev --all-targets -- -D warnings
```

Unit tests cover the reset CTRL value, dropped writes while disabled, byte-order of TX, wide-write
single-byte behaviour, `MTIME` derivation, monotonic retired counts, level IRQ assertion, comparator
half writes/re-arm, byte writes into a comparator half, fast-forward behaviour, the keyboard queue
rules (in-order pops, count/status, empty-read and IRQ_ACK line clearing, zero-ack no-op,
newest-dropped overflow, preload, 8/16-bit access, clone independence), and the disk controller
(sector read into the window, word/byte window access, out-of-range read/write error + unchanged
data, window→sector writes, reserved commands, whole-word window bounds, empty and partial images,
no IRQ, clone independence).
