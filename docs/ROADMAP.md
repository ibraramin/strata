# ROADMAP — VL Stack

Status: **S9 complete (buffer/hardening: clean-clone proof, demo runbook, docs
pass; gate green). Project complete and tagged `v0.1.0` at `a648f81`
(founder-applied after the S9 commit; post-tag verification green).**
Contract-first:
every session builds against `docs/specs/` v1.

## Shape

Five layers, eleven build sessions, one buffer. One opencode session per brief, one commit per
session, handoff regenerated at every boundary. Each session is budgeted as **one work-burst**;
if a session exceeds ~2× its task list, stop and apply the ordered cut list — do not extend it.

```
S1 vCPU ─► S2 asm+CLI ─► S3 lang frontend ─► S4a backend core ─► S4b aggregates+exec
                                                        │
                                                        ▼
                                              S5 GPU + spark
                                                        │
                          S6a kernel core ─► S6b syscalls+shell
                                                        │
                          S7a disk+FS+GPU driver ─► S7b apps
                                                        │
                                              S8 wasm exhibit ─► S9 buffer
```

## Session slate

| # | Session | Delivers | Gate (run via `scripts/gates/task-gate.sh`) |
|---|---------|----------|----------------------------------------------|
| S1 | vCPU core | `vcpu`: decode/execute, 32 GPRs, ALU/branch/mem/JAL/CSR, traps, IRQ lines, bus, RAM, test device, ≥60 vectors | `cargo test -p vcpu` + test-count check |
| S2 | Assembler + CLI | `vasm` (two-pass, labels, directives, pseudo-ops, disasm, `.vbin`, injected `.include`), `vdev` UART+timer, `vrun` `asm/run/disasm/test`, conformance corpus | `cargo test -p vasm -p vdev -p vrun`, hello transcript, `vrun test` |
| S3 | Lang frontend | lexer, parser, AST, spans, imports, const-eval, strict type checker, golden diagnostics | `cargo test -p vlang`, check/emit-ast fixtures |
| S4a | Backend core | IR, scalar codegen, calling convention, globals, strings, builtins, `rt0-halt`, hello in V-lang | `cargo test -p vlang --test backend_core`, hello transcript |
| S4b | Aggregates + exec | arrays, structs, pointers, runtime `mem.s`, ≥20 exec goldens, slot-base proof | `cargo test -p vlang --test exec`, fib + slot transcripts |
| S5 | vGPU + spark | MMIO framebuffer, command ring (FILL/LINE/TRI/SPRITE/SHADE/PRESENT), deterministic PNGs, spark VM + `--target=spark` | `cargo test -p vgpu`, spark goldens, frame PNG inspected |
| S6a | Kernel core | `rt0-kernel`, trap stub, UART/fb console + font, panic, heap, timer preemption, RR scheduler, embedded demo/ticker | boot transcript interleaving + screenshot inspected |
| S6b | Syscalls + shell | syscalls 0–19 (staged FS/GPU errors), embedded spawn, keyboard `--keys`, pid-1 shell, panic path | `v-os>` transcript, crash run exit 1 + `PANIC:`, screenshots |
| S7a | Disk + FS + GPU driver | keyboard/disk models, VBFS packer+FS, spawn from disk, GPU driver, `gputest`, missing-disk panic | boot+ls+cat transcript, gputest PNG inspected, panic exit 1 |
| S7b | Apps | `paint`, `snake`, `plasma` (spark), `vtext` from disk + shell aliases | four app transcripts + four PNGs inspected |
| S8 | Showcase | wasm32 raw-C-ABI build of the machine, static exhibit (screen/terminal/trace/docs), node smoke | `Showcase/build.sh`, node smoke, browser PNG inspected |
| S9 | Buffer | hardening only: flakes, clean-clone proof, docs, demo runbook, final panel, tag | full suite from a clean clone + screenshots |

## Cadence & calendar

Assumed **3 sessions/week** (e.g. Mon/Wed/Fri), each one work-burst:

- **Week 1:** S1, S2, S3
- **Week 2:** S4a, S4b, S5
- **Week 3:** S6a, S6b, S7a
- **Week 4:** S7b, S8, S9 (buffer doubles as hardening/demo week)

If cadence drops to 2/week the same order holds over ~6 weeks; never reorder dependencies.
If a single session stalls at ~2× its task list, stop, apply cuts, and record them in the handoff.

## Ordered cut list (only cuts allowed; apply top-down, record in handoff)

1. S7b: drop `vtext` and `snake` (keep paint + plasma; north-star metric partially deferred).
2. S7b: drop `plasma` (keep the spark VM + S5 CLI demo as the GPU-language proof; paint remains).
3. S5/S7b: drop `TRI` + `SPRITE` implementations (keep FILL/LINE; paint becomes rect/line).
4. S6a: drop the framebuffer console (serial-only; biggest showcase hit — last resort before apps).
5. S8: drop the trace panel and demo buttons (keep canvas + terminal + docs).

**Never cut:** browser boot to shell, the V-lang→vasm→vCPU path, GPU FILL/LINE, deterministic
tests, clean-clone quickstart.

## Risk register

| Risk | Mitigation |
|---|---|
| Contract drift between sessions | frozen specs + ADR rule + conformance tests + handoff signposts |
| Language/OS scope creep | explicit grammar/type list; "future" list in LANGUAGE.md; per-brief out-of-scope |
| Emulator debugging is slow | per-instruction vectors in S1, assembler round-trip in S2, deterministic ticks |
| GPU/OS integration breaks late | S5 ships headless PNG diffs before OS work; S7a integrates `gputest` first |
| wasm build surprises | crate-boundary rule from S1 (no host I/O in libs); S8 raw C ABI, no bindgen; node gate |
| Session overrun | hard stop at ~2× estimate → cut list; splitting already done for the three largest |
| Spark compiler scope | straight-line arithmetic only; spark VM + shader proven in S5, plasma last in S7b |

## Signposts between sessions

At the end of S<N>, the handoff contains: commit hash, contracts touched (should be none), gate
commands + observed results, open issues, and the S<N+1> kickoff line. Start the next session with:
`Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S<N+1>-*.md`.
