# S6a — Kernel core: boot, traps, console, heap, scheduler

## Goal

Boot a real kernel written in V-lang: `rt0-kernel` entry, trap stub, serial + framebuffer console,
8×16 font, panic, first-fit heap, timer preemption, round-robin scheduler, and two embedded test
apps proving context switches. No syscalls, no shell, no disk/FS.

## Read first

1. `state/*`, `docs/activeContext.md`, the S5 handoff.
2. `docs/specs/OS.md` §2 (staged init; S6a row), §3–5, §7 (console/panic), §10 (smoke stage).
3. `docs/specs/ABI.md` §1–4 (image, boot, calling convention), `MEMORY-MAP.md` (stacks, timer,
   IRQ numbers), `ISA.md` §6–8 (trap sequence, WFI).
4. This brief.

## Inputs / contracts

OS.md v1 end state; this session implements the **S6a stage** only. Interim deviations to record in
the handoff: embedded `demo`/`ticker` apps (no FS/disk yet); `exit` is not available — the demo app
calls `HALT(0)` after N prints to end the run cleanly; no syscalls yet.

## Tasks

1. `OS/build.sh` skeleton + `OS/build/gen/embedded.vl` generation for the embedded apps; build
   kernel via `vrun lang build --rt0=kernel --base 0`.
2. `Language/runtime/rt0-kernel.s`: the only `_start` (call `kmain`; HALT(1) if returns). No
   separate boot.s.
3. `OS/boot/trap.s`: `__set_mscratch(value)` helper, trap entry/exit — swap to trap stack
   (`mscratch` = `0x0010_0000`) saving the process sp, save 32 GPRs + `mepc`, call
   `trap_handler(frame)`; restore, `MRET`. Timer IRQ ack via MTIMECMP; ECALL not used yet.
4. Kernel V-lang modules: `main` (S6a init order), `console` (UART + fbcon 80×30, fd1 mirror later),
   `font` (8×16 96-glyph asset under `OS/font/`, loadable), `panic` (dark red screen + dual console
   + HALT(1)), `mem` (first-fit over `0x0008_0000–0x000D_FFFF`, coalescing), `timer` (10-tick slice),
   `trap` dispatch (cause table), `sched` (PCBs with name, ready queue, RR, idle WFI).
5. Embedded apps: `demo` prints `demo <n>` and yields via loop; `ticker` prints `tick <n>`;
   the demo calls `HALT(0)` after enough iterations. Transcript must show interleaving (proof of
   preemption), then a clean exit 0.
6. Tests/evidence: scripted run (no keys needed), transcript grep for both app names, screenshot of
   the framebuffer console; panic NOT in this session (S6b exercises it via shell).
7. READMEs: `OS/README.md` (layout, stage table), `OS/kernel/README.md`, `OS/font/README.md`.

## Out of scope

Syscalls, shell (S6b), keyboard host model/IRQ/`--keys` (S6b; S6a has only a no-input `kbd_init`
stub), disk/FS/GPU drivers (S7a), disk apps (S7b), wasm.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "rm -rf /var/tmp/opencode/s6a && mkdir -p /var/tmp/opencode/s6a /var/tmp/opencode/shots" \
  "bash OS/build.sh" \
  "cargo run -p vrun -- run build/kernel.vbin --headless --max-instr 200000000 --transcript /var/tmp/opencode/s6a/boot.txt --frame-out /var/tmp/opencode/shots/s6a-boot.png" \
  "grep -Eq 'demo [0-9]+' /var/tmp/opencode/s6a/boot.txt" \
  "grep -Eq 'tick [0-9]+' /var/tmp/opencode/s6a/boot.txt" \
  "test -s /var/tmp/opencode/shots/s6a-boot.png" \
  "cargo test --workspace"
```

Then inspect the PNG (`@vision`) and record what is visible (prompt? console text? garbage?) and
its sha256 in the handoff.

## Evidence / handoff

- Rows: scheduler interleaving → transcript excerpt; app context switch → transcript; heap → unit
  test or transcript; boot → screenshot + vision verdict; stage deviation → explicit note.
- Commit `S6a: kernel core — traps, console, heap, scheduler`. EOL ritual + panel:
  R1 = trap/scheduler/memory correctness; R2 = asm shims/ABI/determinism; Q1 = stage scope;
  Q2 = DoD incl. screenshot.

## Kickoff prompt

> Read AGENTS.md, state/, docs/activeContext.md, the S5 handoff, then execute
> docs/sessions/S6a-kernel-core.md. Implement the S6a stage only: rt0-kernel + trap stub, console+font,
> heap, timer, RR scheduler, embedded demo/ticker proving preemption. Gate, inspect the screenshot,
> panel, state/handoff, commit.
