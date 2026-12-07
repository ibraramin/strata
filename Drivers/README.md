# Drivers/ — `vdev`

Deterministic models of the machine's simple devices, implementing `vcpu::Device`. S2 ships the
UART console and the timer; the keyboard (S6b) and disk controller (S7a) land later.

- **Host-I/O-free:** `#![no_std]` (+ `alloc`), no `unsafe`. The runner feeds the timer and drains
  the UART's transcript; nothing here reads files, clocks or threads.
- **Registers are frozen** in `docs/specs/MEMORY-MAP.md` §5–6. Multi-byte registers are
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
keyboard model in S6b; v1 RX is reserved.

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

## Tests

```sh
cargo test -p vdev
cargo clippy -p vdev --all-targets -- -D warnings
```

Unit tests cover the reset CTRL value, dropped writes while disabled, byte-order of TX, wide-write
single-byte behaviour, `MTIME` derivation, monotonic retired counts, level IRQ assertion, comparator
half writes/re-arm, byte writes into a comparator half, and fast-forward behaviour.
