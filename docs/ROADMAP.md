# ROADMAP — VL Stack

Status: **S0 done. Next: S1.** Contract-first: every session builds against `docs/specs/` v1.

## Shape

Five layers, eight build sessions, one buffer. One opencode session per brief, one commit per
session, handoff regenerated at every boundary.

```
S1 vCPU ──► S2 asm+CLI ──► S3 lang frontend ──► S4 lang backend
                │                                   │
                │                                   ▼
                └──────────────► S6 kernel ◄── S5 GPU (+spark)
                                    │
                                    ▼
                            S7 drivers+fs+apps ──► S8 wasm exhibit
                                                      │
                                              S9 buffer hardening
```

## Session slate

| # | Session | Delivers | Gate (run via `scripts/gates/task-gate.sh`) |
|---|---------|----------|----------------------------------------------|
| S1 | vCPU core | `vcpu`: decode/execute, 32 GPRs, ALU/branch/mem/JAL/CSR, traps, IRQ lines, bus, RAM, test device; per-instruction vector suite | `cargo test -p vcpu` (≥60 cases) |
| S2 | Assembler + CLI | `vasm` (2-pass, labels, directives, pseudo-ops, disasm, `.vbin`), `vdev` UART+timer, `vrun` `asm/run/disasm`, hello over serial | `cargo test -p vasm -p vdev` + hello transcript |
| S3 | Lang frontend | lexer, parser, AST, spans, name resolution, strict type checker, golden diagnostics | `cargo test -p vlang` (frontend suite) |
| S4 | Lang backend | IR, codegen to vasm, calling convention, runtime (`rt0`), freestanding mode, 20 exec golden tests, hello in V-lang on the VM | `cargo test -p vlang --test exec` + hello transcript |
| S5 | vGPU + spark | MMIO framebuffer, 32-byte command ring (FILL/LINE/TRI/SPRITE/SHADE/PRESENT), host window, deterministic PNG screenshots, spark VM + `--target=spark` | `cargo test -p vgpu` + frame PNG looked at |
| S6 | Kernel v0 | boot, serial+fb console, panic, allocator, trap entry, timer preemption, RR scheduler, ecall syscalls, spawn/exit/wait, shell | boot transcript to `v-os>` prompt and shell commands |
| S7 | Drivers + FS + apps | keyboard IRQ, GPU driver, disk PIO, flat FS + disk packer, shell commands, `paint`, `snake`, `plasma`, `vtext` | boot demo + app screenshots |
| S8 | Showcase | wasm32 build of `vcpu+vdev+vgpu+os image`, static exhibit (screen, terminal, trace inspector, docs page), one-command build | browser boot screenshot + full `cargo test --workspace` |
| S9 | Buffer | hardening only: cut-list gaps, flaky tests, docs, demo script, final panel | full clean-clone gate |

## Cadence & calendar

Assumed **3 sessions/week** (e.g. Mon/Wed/Fri), each one work-burst:

- Week 1: S1, S2, S3
- Week 2: S4, S5, S6
- Week 3: S7, S8, (S9 if needed)
- Week 4: S9 buffer / polish / recruit-ready review

If cadence drops to 2/week, the same order holds over ~4 weeks; never reorder dependencies.

## Ordered cut list (only cuts allowed; apply top-down, record in handoff)

1. Drop `SHADE`/spark demos from S7 (keep spark VM + tests from S5; exhibit shows it standalone).
2. Drop `TRI` + `SPRITE` (keep FILL/LINE; `paint` becomes rect/line only).
3. Drop disk FS: kernel embeds a ramfs image built at compile time (no PIO disk app loading).
4. Reduce 8 app slots to 4.
5. Drop framebuffer console; serial console only (hurts showcase; last resort).
6. Drop trace inspector from exhibit (keep terminal + screen).

**Never cut:** browser boot to shell, the V-lang→vasm→vCPU path, GPU FILL/LINE, deterministic tests.

## Risk register

| Risk | Mitigation |
|---|---|
| Contract drift between sessions | frozen specs + ADR rule + conformance tests + handoff signposts |
| Language/OS scope creep | explicit grammar/type list; "future" list in LANGUAGE.md; brief-level out-of-scope |
| Emulator debugging is slow | per-instruction vectors in S1, assembler round-trip tests in S2, deterministic ticks |
| GPU/OS integration breaks late | S5 ships headless PNG diffs before any OS integration; S7 integrates GPU early |
| wasm build surprises | crate boundary rule from S1 (no host I/O in libs); S8 keeps a no-bindgen fallback plan |
| Session overrun | hard stop at ~2× estimate → apply cut list, never extend a session indefinitely |

## Signposts between sessions

At the end of S<N>, the handoff contains: commit hash, contracts touched (should be none),
gate commands + observed results, open issues, and the S<N+1> kickoff line. Start the next
session with: `Read AGENTS.md, state/, docs/activeContext.md, then execute docs/sessions/S<N+1>-*.md`.
