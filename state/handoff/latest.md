# Handoff — S4a — V-lang backend core

> Regenerated at the END of the S4a session from `state/handoff/TEMPLATE.md`. This file supersedes
> the S3 handoff; the next session starts at `docs/sessions/S4b-aggregates-exec.md`.

## Objective (what this session was asked to deliver)

Compile the core of V-lang to vasm and run it: functions, arguments, stack frames, globals,
constants, strings, all scalar expressions/control flow, casts, and builtins. End state:
`examples/hello.vl` compiles, prints `hello from v-lang` over the emulated UART, and exits 0.
**Out of scope:** arrays, structs, pointers (`&`/`*`/`p[i]`), aggregate copies (S4b); no optimizer,
no spark (S5).

## Phase / status

- Phase: S4a — **GREEN**. DoD gate 6/6 on the final tree; `backend_core` 19 passed / 1 ignored;
  workspace 408 non-doctest tests + 3 doctests.
- Commit: `S4a: V-lang backend core` (hash assigned at commit; the commit contains this handoff).
- Contracts touched: **none** — `git diff -- docs/specs` is empty; no ADR was needed. `Cpu/`,
  `Language/vasm/`, `Drivers/`, `tests/frontend/` are untouched; `Language/vlang/src/sema` only
  gained two additive span-table lookups.
- Panel: round 1 (R1 and Q2 CHANGES_REQUESTED; R2 and Q1 APPROVED) → all blocking findings fixed →
  round 2 (R1/Q2 APPROVED) + a fresh confirmation lane **APPROVED**. Zero unresolved blocking
  findings.

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S4a brief, LANGUAGE §5–8, ABI §2–5 and
   ISA §2–4/§9; ran the north-star alignment check (S4a serves the "own systems language" pillar; no
   drift; the founder-owned NORTH-STAR "Current stage" line is still stale — see next actions).
2. Exported the frontend's already-computed type tables additively: `Checked::expr_type(span)` and
   `Checked::type_syntax(span)` (private maps filled in `check::finish`), so codegen never re-infers
   types. No parser/AST/diagnostic change; all frontend goldens byte-identical.
3. Delegated the backend to a writer (`backend::{ir,emit}`, ~1,950 lines) and the CLI/runtime wiring
   to a second writer (`Tools/vrun/src/lang.rs`, `Language/runtime/rt0-halt.s`), then integrated and
   reviewed both: linear IR over vregs, spill-all slot emission, ABI §2 calls, sub-word
   canonicalisation, globals/strings data, builtins, clean S4b diagnostics, `vrun lang build` with
   `--base/--rt0/--emit`.
4. Delegated the golden/execution suite (`tests/backend_core.rs`, `tests/backend/*`) and
   `examples/hello.vl`; generated the program-only asm/IR goldens from the compiler's own output.
5. Ran the DoD gate; then the 4-lane panel. R1 found a real defect (`Op::MmioWrite` loaded the
   device address into `t2` before the value, and a large-frame value load clobbered `t2`, silently
   targeting the stack); fixed value-first and added a mutation-verified regression. Q2 found three
   evidence gaps (8-arg stack positions 6–7, `unreachable`, bitwise/`!`); closed with five tests.
6. Re-ran the affected lanes plus a fresh confirmation lane (all APPROVED), re-ran the gate on the
   final tree, and updated `CHANGELOG.md`, `docs/activeContext.md`, `state/session-state.json` and
   this handoff.

## Decisions made (append-only; mirrored into state/session-state.json)

- **Backend placement.** `vlang::backend::{ir,emit}` behind
  `compile(&TranslationUnit, &Checked) -> Result<Compiled { ir, asm }, Vec<Diagnostic>>`. The
  library stays host-I/O-free and zero-regular-dependency; `vcpu`/`vasm`/`vdev` are dev-deps only
  (execution tests). `Compiled.asm` excludes the runtime prelude.
- **IR/allocation.** One linear op list per function over virtual registers, stable textual dump;
  spill-all emission (every vreg owns a 4-byte fp-relative slot, `frame = 40 + 4·nregs`,
  ra@fp-4, fp@fp-8, 8 arg-scratch slots fp-12..fp-40, vreg *i* @ fp-44-4i). No register allocator.
- **Calls (ABI §2).** Evaluate args left-to-right into scratch slots, load `a0`–`a3`, push args 7→4
  (arg4 at `0(sp)`), caller cleans; `ra` always saved; `extern fn` bodies are never emitted;
  result in `a0`, narrowed/zero-extended to the declared return type.
- **Sub-word values.** Canonical 32-bit in registers/slots (sign/zero-extended; bool 0/1),
  truncated after arithmetic/shift/bitwise ops; loads `lb/lbu/lh/lhu`, stores `sb/sh`; shift
  counts mask per ISA low 5 bits and then the result truncates to the operand width.
- **Logic/numerics.** Comparisons yield 0/1 (`slt/sltu`, `xor`+`slti(u)`); `&&`/`||` short-circuit;
  `!` = `xori 1`; `div/divu/rem/remu` map directly (ISA semantics match LANGUAGE §5); equality is
  sign-agnostic so `null == p` works on either side.
- **Data/symbols.** Functions and statics sorted by name; strings deduped by bytes (labels on first
  use, emitted sorted by bytes); internal labels contain `.` (`__vl.L<fn>.<n>`, `__vl.L<fn>.ret`,
  `__vl.str.N`) so they cannot collide with V-lang identifiers; struct statics flatten with layout
  offsets/padding (data-only; aggregate runtime values are S4b).
- **Runtime/wiring.** `Language/runtime/rt0-halt.s` = `_start: call main; halt`; `vrun lang build`
  embeds it via `include_str!`, composes runtime + program in one vasm unit, and delegates
  `--base`/stack-top to vasm. `--emit=ast|ir|asm` prints to stdout and writes no image (`-o`
  optional); `--rt0=kernel` (S6a) and `--target` (S5) are rejected with exit 2 rather than faked.
- **S4b gaps.** Indexing, field access, struct literals, `&`/`*`, aggregate params/returns/locals
  and aggregate copies return `backend: … is implemented in S4b` diagnostics with the real span —
  never a panic. A missing `expr_type`/`type_syntax` entry after a clean check is an internal error.
- **Panel round 1 fixes.** R1: `Op::MmioWrite` value-before-address (regression
  `large_frame_mmio_write_targets_the_device`, mutation-verified). Q2: `stack_arguments_six_and_seven`
  (8 args, `0(fp)`/`12(fp)`, 4 pushes, status 204), `unreachable_emits_ebreak`,
  `bitwise_and_logical_operators`, `void_main_returns_zero`, `static_data_for_bool_and_struct`.
  Doc corrections: README hello-test path, entry rule for `--emit=ast`, string-label wording,
  aggregate layer split, 12-bit offset range, `li` ORI omission, exact six-command DoD block.

## Open risks / known debt

- Spill-all codegen is deliberately unoptimized (one frame slot per vreg); a register allocator is
  an S9 hardening candidate and would regenerate the asm golden.
- `--base != 0` through `vrun lang build` is not pinned by a test (only vasm's base/stack-top rule
  is). Follow-up: a header assertion at a slot base.
- `--emit=ir|asm` and image builds require an `#[entry]`; `--emit=ast` does not. CLI success paths
  for `--emit`/`-o` are exercised by the DoD gate, not by `cargo test -p vrun`.
- `syscall` execution cannot be tested in halt mode (`ECALL` traps with `mtvec == 0`); it is
  asm-asserted only until S6a's trap stub.
- Dead jumps after `return`/if-else joins are emitted (size-only, deterministic, golden-pinned); no
  peephole pass in S4a.
- The `u32` for-range wrap concern raised by R1 was checked and retracted: the body only runs for
  `var < hi`, the increment reaches `hi`, then `hi < hi` exits — every exclusive bound terminates.
- Reviewer lanes have no shell (as in S1–S3), so their verdicts are static/log-based; the
  orchestrator's gate log is the execution evidence.

## Blockers

- None.

## Next actions (ordered)

1. Start a **fresh** session with the S4b kickoff prompt from
   `docs/sessions/S4b-aggregates-exec.md`; read this handoff first (the backend's rules and the
   golden/exec harness are S4b's inputs).
2. S4b: arrays/structs/pointers (`&`/`*`/`p[i]`), aggregate copies and aggregate params/returns
   per ABI §2, plus the exec suite; keep `cargo test -p vlang` as the regression net.
3. Keep `vlang` host-I/O-free; any new file handling stays in the bin/`vrun`.
4. **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
   founder-owned and must not be edited by agents — update at the next planning pass.
5. Follow-ups: `vrun lang build --base <slot>` header assertion; optional CLI success-path tests.

## Uncommitted files

None at close — the closing commit contains `Cargo.lock`, `Language/README.md`,
`Language/vlang/Cargo.toml`, `Language/vlang/README.md`, `Language/vlang/src/{lib.rs,backend/**,
sema/mod.rs,sema/check.rs}`, `Language/vlang/tests/{backend_core.rs,backend/**}`,
`Language/runtime/**`, `Tools/vrun/{Cargo.toml,README.md,src/main.rs,src/lang.rs,tests/cli.rs}`,
`examples/hello.vl`, `CHANGELOG.md`, `docs/activeContext.md`, `state/session-state.json`,
`state/handoff/latest.md`.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 6/6 | `scripts/gates/task-gate.sh "rm -rf /var/tmp/opencode/s4a && mkdir -p /var/tmp/opencode/s4a" "cargo test -p vlang --test backend_core" "cargo build --workspace" "cargo run -p vrun -- lang build examples/hello.vl -o /var/tmp/opencode/s4a/hello.vbin" "cargo run -p vrun -- run /var/tmp/opencode/s4a/hello.vbin --transcript /var/tmp/opencode/s4a/hello.txt --max-instr 200000" "grep -q 'hello from v-lang' /var/tmp/opencode/s4a/hello.txt"` | `GATE PASSED (6 command(s))`, every step `PASS`, final tree |
| Backend suite green | `cargo test -p vlang --test backend_core` | 19 passed; 0 failed; 1 ignored (`golden_updater`); 20 `#[test]` fns |
| Crate suite green | `cargo test -p vlang` | 136 lib + 13 frontend + 19 backend_core + 1 doctest = 169 executed (+1 ignored) |
| Workspace regression green | `cargo test --workspace` | 408 non-doctest: vcpu 168 + vasm 36 + vdev 19 + vrun 17 + vlang 169 (136 lib + 13 frontend + 19 backend + doctest); +3 doctests (vcpu/vasm/vlang) |
| Clippy clean | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished`, no warnings |
| Golden asm + IR exact | `cargo test -p vlang --test backend_core golden_asm_and_ir` | 1 passed; byte-equal program-only `tests/backend/core.{asm,ir}` |
| Determinism | `codegen_is_deterministic` | 1 passed; two independent analyze+compile runs byte-identical IR+asm, equal FNV-1a hash |
| Hello (DoD path) | `vrun lang build examples/hello.vl -o … && vrun run … --transcript … --max-instr 200000` | `size=652 entry=0x0 load=0x0 stack_top=0xf0000`; `steps=501 fetched=501 exit=0`; transcript 18 bytes, sha256 `4a2d6fb135794f41591de904c35e6b7466e453eabef6f1c5a371068d274020a5`; vbin sha256 `dc5811935226d3c7526acb519931cea1f63e43a44186db3e3e61df356b715447` |
| Hello in the suite | `examples_hello_prints_and_exits_zero` | 1 passed; transcript `b"hello from v-lang\n"`, status 0 |
| ABI args ≤4 / >4 / 8 | `calling_convention_at_four_and_above`; `stack_arguments_six_and_seven` | 4- and 6-arg calls (2 pushes, status 0); 8-arg call (4 pushes, `lw t0, 0(fp)` and `lw t0, 12(fp)`, status 204 = 1+4+9+16+25+36+49+64) |
| Control flow | `control_flow_executes` | 1 passed; if/else-if/else + while + for + break/continue → status 75 (re-derived 60+6+5+4) |
| Short-circuit | `short_circuit_skips_right_hand_side` | 1 passed; `false && bump()`, `true || bump()` leave COUNT 0 |
| Globals/consts/recursion | `globals_consts_and_recursion` | 1 passed; `static mut` accumulator → 15, const string bytes in data, factorial(6) = 720 |
| Strings deduped + NUL | `strings_are_deduped_and_zero_terminated` | 1 passed; one `__vl.str.` label, one `.byte …, 0` run, pointer equality true |
| Casts/sub-word wrap | `casts_and_subword_wrap` | 1 passed; i8/u8/i16/u16 add + shift wrap, signed vs unsigned `>>`, narrowing/widening |
| Division semantics | `division_semantics` | 1 passed; `-7/2=-3`, `-7%2=-1`, `INT_MIN/-1=INT_MIN`, `/0=0xFFFF_FFFF`, `%0=dividend` (signed and unsigned) |
| Bitwise/unary ops | `bitwise_and_logical_operators` | 1 passed; `& | ^ ~ !`, u8 truncation, `~0=-1`, `-16>>2=-4` |
| Builtins mmio + HALT | `builtins_mmio_read_write_and_halt` | 1 passed; transcript `b"AB"`, `mmio_read32(STATUS)=1`, `HALT(7)` → status 7 |
| `unreachable` | `unreachable_emits_ebreak` | 1 passed; asm contains `ebreak`; never-taken branch executes 0 |
| `sizeof`/`alignof` | `sizeof_alignof` | 1 passed; `sizeof(i32)=4`, `alignof(i16)=2`, struct 12/4 |
| void `main` | `void_main_returns_zero` | 1 passed; status 0, transcript `Z` |
| Static bool/struct data | `static_data_for_bool_and_struct` | 1 passed; `FLAG: .byte 1`; `PAIR: .byte 7 / .space 3 / .word 9` |
| S4b diagnostics, no panic | `s4b_constructs_are_clean_diagnostics` | 1 passed; struct literal, `p[i]`, `&x`, `*p` → `Err` containing `implemented in S4b` |
| Large-frame MMIO (R1) | `large_frame_mmio_write_targets_the_device` | 1 passed; 520 locals → `li t2,` + transcript `b"A"`; mutation check: old order fails `left: [] right: [65]` |
| Contracts frozen | `git diff -- docs/specs` | empty |
| Unrelated crates untouched | `git diff --stat -- Cpu Drivers Language/vasm tests/frontend` | empty |
| Host-I/O boundary | `grep -rn "std::fs\|std::env\|std::process\|std::thread\|std::time\|HashMap" Language/vlang/src/lib.rs Language/vlang/src/backend Language/vlang/src/sema` | no matches; only `src/main.rs` (bin) touches the filesystem |
| Zero regular deps | `cargo tree -p vlang --edges normal` | only `vlang`; dev-deps vcpu/vasm/vdev |
| Visual evidence | n/a | no GPU/UI/app change in S4a; screenshot gate not triggered |

## Panel outcome (4 lanes + fresh confirmation, disjoint scopes)

Round 1:

- **R1 (reviewer, codegen/ABI): CHANGES_REQUESTED → APPROVED (round 2).** Blocking: `Op::MmioWrite`
  loaded the device address into `t2` before the value, and an out-of-range value slot's `slot_load`
  clobbers `t2`, silently writing to the stack for frames > ~2 KiB. Fixed value-first; added
  `large_frame_mmio_write_targets_the_device` and proved the test fails on the old order. R1's
  `u32` for-range note was later retracted by R1 itself (exclusive bound terminates).
- **R2 (reviewer, contracts/determinism/errors): APPROVED.** Confirmed the additive sema export,
  ABI §5 surface/flags, `--emit` no-image behavior, severity gate, determinism (no hash iteration,
  `.`-namespaced labels cannot collide), zero regular deps, and docs-vs-code accuracy. Non-blocking:
  `-o` optional with `--emit` (documented relaxation), `--rt0=kernel` exit 2 (repo precedent),
  optional CLI success-path tests, minor docs nits — all docs nits applied.
- **Q1 (requirements-reviewer, verbatim scope): APPROVED.** Tasks 1–7 all present; out-of-scope list
  respected in behaviour; data-only struct/array emission judged a justified consequence of
  "const/static globals"; README hello-test wording corrected.
- **Q2 (requirements-reviewer, acceptance/evidence): CHANGES_REQUESTED → APPROVED (round 2).**
  Blocking: stack args 6–7, `unreachable`, and bitwise/`!` lacked runnable evidence; closed with
  `stack_arguments_six_and_seven`, `unreachable_emits_ebreak`, `bitwise_and_logical_operators` plus
  `void_main_returns_zero` and `static_data_for_bool_and_struct`; the README DoD block now matches
  the brief verbatim.
- **Fresh confirmation lane: APPROVED.** Independently re-derived the MMIO fix and the absence of
  any other `t2` hazard, recounted 20 `#[test]` fns / 1 ignored, verified the 8-arg positions
  against ABI §2, the golden's independence from the fix (no MMIO in the fixture), and the docs.
  Its three nits (12-bit range wording, `li` ORI omission, DoD block direction) were applied.

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S4b-aggregates-exec.md` → `Language/vlang/src/backend/{ir,emit}.rs` (the frame,
  data, and diagnostic conventions S4b extends) → `tests/backend_core.rs` (the execution harness).
- `cargo test -p vlang` is the regression net; `tests/backend/{core.asm,core.ir}` and the frontend
  goldens are pinned — regenerate only deliberately (`golden_updater` is `#[ignore]`d).
- S4b inherits: spill-all slots, `.`-namespaced internal symbols, value-before-address scratch
  ordering, clean `implemented in S4b` diagnostics to replace with real lowering, and no entry in
  `backend::compile` (vrun owns the entry rule).
- Do not: change `docs/specs/*` without an ADR, add opcodes/CSRs, pull S5+ work forward, or move
  host I/O into the `vlang` library. `Cpu/` is frozen at S1; `vasm`/`vdev` stay `no_std`.
