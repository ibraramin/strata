# Project AGENTS.md — VL Stack (working title)

Global rules in `~/.config/opencode/AGENTS.md` apply. These are the project deltas.

## Session start (mandatory read order)

1. `state/session-state.json`
2. `state/handoff/latest.md`
3. `docs/activeContext.md`
4. The active brief: `docs/sessions/S<N>-*.md` (exactly one per session)
5. Contracts you will touch: `docs/specs/ISA.md`, `MEMORY-MAP.md`, `ABI.md`, `LANGUAGE.md`, `OS.md`

Then run the north-star alignment check against `docs/NORTH-STAR.md` before executing.

## Contract freeze (hard rule)

`docs/specs/*` v1 contracts are frozen. Do not silently change an address, opcode, syscall
number, encoding, calling convention, or grammar rule. A needed change = new ADR in
`docs/adr/` + contract version bump + handoff note. Sessions build against contracts, never
around them.

## Scope (hard rule)

One session = one brief. Do not pull work forward from a later session. If a brief is too big,
apply cuts only from the ordered cut list in `docs/ROADMAP.md` and record the cut in the handoff.
The north star is founder-owned: read it, never edit it.

## Crate boundary / wasm constraint

`vcpu`, `vdev`, `vgpu`, `vasm`, `vlang` are host-I/O-free libraries: no filesystem, no
environment, no threads, no wall clock. All I/O goes through the `Device` trait (`vcpu`) or
explicit buffers. File/network/window/CLI concerns live only in `vrun` and `vshow`. Host-only
dependencies (windows, PNG) sit behind a `host` feature. This keeps the whole machine
compilable to `wasm32-unknown-unknown` at S8.

## Build & gate commands

```
cargo test --workspace          # full test suite
cargo run -p vrun -- --help     # CLI
bash OS/build.sh                # kernel + disk image (S6a+)
bash Showcase/build.sh          # static browser bundle (S8+)
```

Run every brief's DoD through `scripts/gates/task-gate.sh "<cmd>" ...`; a non-zero gate = not done.

## Session end (EOL ritual)

1. DoD gate green; screenshot gate satisfied for visual work (PNGs under `/var/tmp/opencode/shots/`).
2. Parallel review panel per global rules: ≥2 `@reviewer` + ≥2 `@requirements-reviewer` lanes,
   disjoint scopes, reconcile, ≥1 APPROVE per family, zero blocking findings.
3. Update `state/session-state.json` (append-only arrays), `state/handoff/latest.md`
   (from `state/handoff/TEMPLATE.md`, with claim→evidence rows), `docs/activeContext.md`,
   `CHANGELOG.md`.
4. Commit everything for the session. Then stop and start a fresh session with signposts.

## Screenshot gate

Any GPU, framebuffer-console, app, or browser-exhibit change requires a captured image under
`/var/tmp/opencode/shots/` plus a handoff row stating what was observed. A green `cargo test`
is not visual evidence.

## Non-negotiables

- No git force-push, no `--no-verify`, no secrets in the tree.
- Apps and kernel are written in V-lang; assembly is allowed only for boot/trap shims and runtime
  primitives listed in the language contract.
- The demo must boot from a clean clone with the documented commands.
