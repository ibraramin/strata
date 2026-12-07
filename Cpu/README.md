# Cpu/ — `vcpu`

The machine core for the VL Stack: a deterministic implementation of the frozen 32-bit RISC ISA
(`docs/specs/ISA.md` v1) — register file, decoder/executor, trap engine, interrupt sampling — plus a
bus with RAM and MMIO devices.

- **No host I/O.** `#![no_std]` (with `alloc`): no filesystem, environment, threads, clocks or
  randomness. The core uses `core` + `alloc` only, so the S8 wasm build needs no host shim from it.
- **No `unsafe`.** `#![forbid(unsafe_code)]`.
- **Deterministic.** Every state change happens inside `Machine::step`; identical images and IRQ
  sequences produce identical register, memory and trap traces.
- **Gate:** `cargo test -p vcpu` — 163 conformance vectors + 1 doctest.

## Layout

| File | Contents |
|---|---|
| `src/lib.rs` | Crate docs, re-exports, `#![no_std]` / `#![forbid(unsafe_code)]` |
| `src/bus.rs` | `Bus`, `Device`, `Memory`, `Ram`, `TestDevice`, `MapError`, `WriteRecord` |
| `src/csr.rs` | CSR addresses, `mstatus` bits, IRQ mask, trap cause codes |
| `src/machine.rs` | `Machine`, `State`, `StepResult`, `RunStop`, `RunReport` |
| `tests/` | `alu`, `control`, `memory`, `system`, `bus` vectors + `common` encoders |

## API sketch

```rust
use vcpu::{csr, Bus, Machine, RunStop, TestDevice};

fn boot() -> Result<(), vcpu::MapError> {
    let mut bus = Bus::new(); // frozen RAM map: 4 MiB at 0, no devices yet
    bus.map(0x0070_2000, 0x1000, TestDevice::new(0x0070_2000, 0x1000))?; // keyboard stand-in
    let mut machine = Machine::new(bus);

    machine.set_pc(0x1000);              // image entry (loaded by S2's vrun)
    machine.set_csr(csr::MTVEC, 0x8000); // install a handler
    machine.set_irq_line(1, true);       // inject keyboard IRQ line 1

    let report = machine.run_until(|m| m.state().is_stopped(), 1_000_000);
    match report.stop {
        RunStop::Halted { status } => println!("halt({status})"),
        RunStop::UnhandledTrap { cause, pc, .. } => println!("unhandled trap {cause} at {pc:#x}"),
        RunStop::Suspended => { /* runner decides: advance timer / deliver keys / deadlock */ }
        RunStop::MaxInstrs => { /* step budget exhausted; machine is still runnable */ }
        RunStop::ConditionMet => {}
    }

    let _halted = machine.state().is_halted();
    let _a0 = machine.gpr(4);
    let _snapshot = machine.clone(); // deep snapshot: RAM + every device
    Ok(())
}
```

`Machine` also exposes `step() -> StepResult`, `instr_count()`, `csr(addr)` / `set_csr(addr, value)`,
`wake_condition()`, `bus()` / `bus_mut()`, and `State::{Running, Suspended, Halted, UnhandledTrap}`.
`Bus::device_as::<T>(base)` gives typed device access for tests and diagnostics.

## v1 semantics notes (interpretations of the frozen spec)

The ISA is implemented literally. The points the spec leaves implicit were resolved as follows and
are covered by tests; changing them needs an ADR + contract revision:

1. **`HALT` operand fields are ignored.** ISA §4 states the "unused fields must be 0" rule for
   `ECALL`/`MRET`/`EBREAK`/`WFI` only. `HALT` stops with `a0` as the full 32-bit status; no trap.
2. **Control-transfer alignment is checked only for transfers that are taken.** JAL/JALR always
   transfer, so their targets are always checked. A not-taken branch has no target; a misaligned
   offset in its dead immediate cannot fault. A taken misaligned target raises cause 2 with
   `mtval = target` *before* any register or PC change.
3. **`mtvec == 0` stops the machine after recording the trap** (`mepc`/`mcause`/`mtval` are still
   updated). `State::UnhandledTrap` carries the record; the runner maps it to exit code 1. The same
   rule applies to interrupts taken with `mtvec == 0`.
4. **`mip` is derived.** It is the OR of every mapped device's `irq_level()` and the runner-injected
   lines (`set_irq_line`), masked to the three defined lines. `mie`/`mip` writes are ignored.
5. **Alignment faults precede access faults.** Loads/stores check alignment (causes 4/6) before bus
   decode (causes 5/7); `mtval` is the address in both cases.
6. **An access must be fully covered by RAM or a single device.** A range that crosses a region
   boundary is an access fault (no partial accesses).
7. **`instr_count` counts fetched instruction words**, including `HALT` and instructions that trap.
   A faulted fetch fetches no word and is not counted; interrupt entries are not instructions.
8. **WFI** suspends only when `(mie & mip) == 0`; the wake condition is independent of
   `mstatus.MIE`. Because enabled interrupts are sampled before the next fetch, a pending enabled
   interrupt preempts the WFI itself; the "retire then take the interrupt" path is exercised on
   wake, where `mepc` is the instruction after the WFI. When suspended without any source that can
   assert a line, the machine stays `Suspended` and `wake_condition()` stays false — the runner
   declares the deadlock (`docs/specs/ISA.md` §8).
9. **`run_until(.., max_instrs)` budgets machine steps, not only fetches.** Each step — a fetch, a
   faulted fetch, or an interrupt entry — consumes one unit, so a guest that traps into a `mtvec`
   outside RAM (fetch fault → same `mtvec` forever) still terminates. `RunReport::executed` reports
   fetches only, so it can be smaller than the budget.

## Writing a device

`Device` methods receive **absolute** bus addresses; compute register offsets against your own base
constant. Implement `read8`/`write8` (the trait provides little-endian 16/32-bit defaults) and
override the wider accessors when a single access must be atomic. `irq_level()` returns the
asserted-line bitmask.

Three boilerplate methods keep snapshots honest: `clone_device` (deep copy used by `Bus::clone`),
`as_any` / `as_any_mut` (typed access). A `Clone` device implements them in three lines:

```rust
fn clone_device(&self) -> Box<dyn Device> { Box::new(self.clone()) }
fn as_any(&self) -> &dyn Any { self }
fn as_any_mut(&mut self) -> &mut dyn Any { self }
```

`Memory` (implemented by `Ram`) is the read/write view a RAM-consuming device receives from the
runner — for example `vgpu` SPRITE in S5 gets `&mut dyn Memory` in `process_pending`. The bus never
hands out references that outlive a step, and the crate owns no host resources.

## Build and test

```sh
cargo test -p vcpu                            # 163 vectors + 1 doctest
cargo test -p vcpu -- --list                  # test inventory (gate counts this)
cargo clippy -p vcpu --all-targets -- -D warnings
cargo build --workspace
```

Rules: no opcodes outside `docs/specs/ISA.md`, no host I/O, no `unsafe`, every behavior
deterministic.
