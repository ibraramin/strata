# Handoff — S2 — assembler, devmodels and CLI (`vasm`, `vdev`, `vrun`)

## Objective (what this session was asked to deliver)

Make the machine usable from the outside: a two-pass assembler/disassembler with the frozen `.vbin`
format, UART + timer devices, and a runner CLI. End state: `hello.s` assembles and prints over the
emulated serial port, deterministically, and the assembly conformance corpus is gated by
`vrun test`. Contracts: `docs/specs/ISA.md` §9, `ABI.md`, `MEMORY-MAP.md` §5–6.

## Phase / status

- Phase: S2 — **GREEN**. DoD gate 8/8 on the final tree; workspace 240 tests; 9/9 corpus cases.
- Commit: `S2: assembler, disassembler, UART/timer, vrun CLI` — the closing commit that contains
  this handoff (the hash is assigned when git creates it, so it cannot be recorded inside itself).
- Round 1 of the 4-lane panel found two real blocking defects in the device layer (UART `STATUS`
  bit 1, WFI time base). Both are fixed and covered by new tests; the re-review verdicts are
  recorded in the panel section below.
- Contracts touched: **none** — `docs/specs/*` are byte-identical (`git diff -- docs/specs` empty).
  No ADR was needed: the brief's "li via ADDI" line is the known erratum; the frozen contract is
  `li`/`la` = `LUI`+`ORI` (`ISA.md` §9, ADR-0002), which is what is implemented.
- `Cpu/` (package `vcpu`) is untouched (`git diff -- Cpu` empty); the core remains the S1 artifact.

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S2 brief, `Cpu/README.md`
   §"v1 semantics notes", `ISA.md` §3–§9, `ABI.md`, `MEMORY-MAP.md` §1–§6.
2. Added workspace members `Drivers`, `Language/vasm`, `Tools/vrun` (Cargo.lock updated).
3. **`Language/vasm`** (`vasm`, `no_std`+`alloc`, zero deps, no `unsafe`, no host I/O):
   line lexer (comments, char/string escapes, `_` digit separators), precedence-climbing expression
   parser with a 64-level nesting bound and a documented table, labels + `.org/.align/.byte/.half/
   .word/.space/.ascii/.asciz/.equ/.set/.include/.global`, every v1 opcode, all pseudo-instructions,
   exact `li`/`la` (`LUI`+`ORI`, ORI omitted when the low 12 bits are zero, 32-bit range-checked),
   `--base` label/`.org` biasing, forward-only `.org`, constant-only `.org/.align/.space` operands,
   branch/JAL range+alignment checks with the label distance in the message, duplicate-symbol checks,
   `.include` through an injected `IncludeResolver` (depth 16, cycle rejection), `.vbin` encode/
   decode, and a disassembler whose text re-assembles to the identical word.
   Layout is an instruction-size **fixpoint**: a forward label's low 12 bits decide whether `la`
   omits its `ORI`; a size that never settles is rejected instead of looping.
4. **`Drivers/`** (`vdev`, `no_std`, implements `vcpu::Device`): UART console at `0x0070_1000`
   (TX transcript sink, `STATUS` reads `0b01` — tx_ready always 1, rx_ready reserved 0, CTRL reset
   `0b11`, disabled writes dropped, wide writes transmit the low byte) and timer at `0x0070_0000`
   (`MTIME = tick_offset + retired / tick_instrs` with the true instruction count, MTIMECMP halves
   each re-arm, level IRQ line 0 while enabled+armed+reached, `fast_forward_to_deadline` adds the
   skipped ticks to `tick_offset` without falsifying the time base).
5. **`Tools/vrun`** (`vrun`): `asm`/`disasm`/`run`/`test` with `--base`, `--headless`,
   `--max-instr`, `--tick-instrs`, `--trace`, `--transcript`; frozen-but-unimplemented flags
   (`--window`, `--frame-out`, `--keys`, `--disk`) and `lang`/`disk` are rejected with exit 2
   instead of being silently ignored. Loader validates magic/version/length, RAM bounds and class
   caps (kernel ≤ 512 KiB at 0, app ≤ 48 KiB − 24 at slot bases, generic ≥ `0x0018_0000`), copies
   into zeroed RAM and sets `pc`/`sp`/`a0`. The run loop owns stepping so MTIME advances per retired
   instruction, maps HALT/trap/deadlock/budget to the frozen exit codes, and reports pc + step/fetch
   counts on every failure. The trace fetch only happens when `--trace` is requested.
6. Assets: `tests/asm/hello.s` writes `hello, vcpu\n` then `HALT(0)`; `tests/conformance/` has 9
   cases (hello, arith, mem, pseudo, trap, uart, csr, timer, timer_tick) with exact `.out`
   transcripts and `.exit` codes. `timer.s` checks `mcause` and `mepc` after WFI; `timer_tick.s`
   asserts that a WFI fast-forward does not freeze `MTIME` (110,000 instructions after the wake add
   two ticks). `tests/smoke/` holds the reproducible `--base 0x100000` and `.include` fixtures.
7. READMEs for `Language/vasm/`, `Drivers/`, `Tools/vrun/`; `CHANGELOG`, `activeContext`,
   `ROADMAP` status and this handoff updated; state appended.

## Decisions made (append-only; mirrored into state/session-state.json)

- **Erratum honored.** `li`/`la` are `LUI`+`ORI` with the ORI omitted when `imm & 0xFFF == 0`;
  tests pin constants with bits 11/27/31 and low-12 `0x800`/`0xFFFF` plus the omission cases.
- **Layout fixpoint** for symbol-dependent instruction sizes; convergence guard instead of a hang.
- **Header rules**: `entry` = `_start` when defined else `base`; `load_addr` = `base`; `stack_top` =
  `0x000F_0000` at base 0 else `base + 0x1_0000` (ABI §4). Payload starts at offset 0.
- **Control-transfer operands**: numeric = byte offset, label reference = target address. This is
  what makes disassembly re-assemble exactly; documented in the vasm README.
- **UART**: transcript sink only in v1 (RX reserved); `STATUS` reads `0b01` per MEMORY-MAP §6; `SW`/
  `SH` to TX transmit one byte, matching a byte latch.
- **Timer**: `MTIME` counts fetched instruction words plus a `tick_offset` granted only by the WFI
  fast-forward — the retired count is never falsified, so ticks after a wake still cost
  `tick_instrs` instructions (round-1 R2 finding B2). Comparator writes are level-model re-arms: a
  value above MTIME de-asserts, a value at/below MTIME stays asserted. Sub-word `CTRL` writes only
  honour the byte containing bit 0.
- **Runner**: owns the step loop because the timer must be sampled between every instruction; the
  budget counts machine steps (`Machine::step` calls), matching `run_until` semantics. WFI is a
  deadlock only when `mie` bit 0 is clear, no timer is enabled+armed, or the timer cannot ever reach
  its comparator — never an instruction-budget decision (ISA §8).
- **Exit codes**: 0 = HALT `a0 == 0`; 1 = trap/deadlock/budget/non-zero HALT/unreadable input/
  assembler diagnostics/bad header; 2 = CLI usage (unknown command/flag/missing argument, or a frozen
  flag not implemented in S2). Documented in the vrun README.
- **Corpus format**: `<name>.s` + exact `<name>.out` (missing = empty) + `<name>.exit` (missing = 0).
  Corpus discovery walks up to `tests/conformance`, so both the repo root and `cargo test -p vrun`
  work.

## Panel outcome (4 lanes, disjoint scopes)

Round 1:

- **R1 (reviewer, assembler correctness/round-trip): APPROVED (round 1) and APPROVED (round 2
  delta).** No blocking/major findings. Its minors were applied: 32-bit range checks for `li`/`.word`, constant-only `.org`/`.align`/`.space`
  operands, a 64-level expression-nesting bound, accurate `.align` diagnostics, reserved-encoding and
  missing-directive tests, and wording fixes (constants must be defined before use, `.align` aligns
  the payload offset, HALT/non-aligned-caveat in the round-trip claim). `reg.rs` doc corrected.
  Round 2 closed the remaining behavioral minor: `label - label` now evaluates to a constant
  distance (so `.space (end - start)` works and a branch target given as a distance is an offset),
  and the `.include` depth cap gained a test.
- **R2 (reviewer, CLI contract/exit codes/determinism): CHANGES_REQUESTED (round 1) →
  APPROVED (round 2).**
  B1 (`STATUS` bit 1 must read 0) fixed in the device, the unit test, `uart.s`, and the READMEs.
  B2 (WFI fast-forward falsified the retired count) fixed with `tick_offset`; regression
  `timer::tests::fast_forward_keeps_the_instruction_time_base` plus the `timer_tick.s` corpus case
  prove that ticks still cost `tick_instrs` after a wake. Sub-word `CTRL` writes tightened, trace
  pre-fetch gated on `--trace`, loader generic-base comment added, and the suggested CLI coverage
  (unreadable files, bad version, kernel cap, RAM end, `--tick-instrs` discrimination) added;
  its remaining nitpicks (diagnostic spacing, stale STATUS comment, MTIME wording, sandbox path,
  timer_tick comment) were also applied.
- **Q1 (requirements-reviewer, verbatim scope): APPROVED.** Tasks 1–7 present, no scope creep, no
  cuts needed, erratum honored. Its diagnostic-uniformity note was applied: HALT/trap/budget/
  deadlock messages all carry the pc (where meaningful) plus step and fetched counts.
- **Q2 (requirements-reviewer, acceptance/evidence): CHANGES_REQUESTED → fixes applied.** Invalid
  multi-filter `cargo test` commands were replaced with one filter per invocation; the `/var/tmp`
  smoke fixtures now live in `tests/smoke/`; the panel section is filled; the commit is made after
  the panel as the brief requires. Q2 could not execute commands (its lane had no shell), so the
  orchestrator's raw gate output below is the execution evidence, matching the S1 evidence model.
- **Fresh confirmation lane: APPROVED (final).** Round 1 was CHANGES_REQUESTED on EOL bookkeeping
  only (artifact inventory missing four delivered files, workspace run not in the raw log, handoff
  template commit line absent, fresh-lane verdict deferred); all four were applied, its
  requirements checklist found no code or contract defect, every brief task delivered, and the
  final tree re-verified clean (240 tests, 9 corpus cases, gate 8/8, contracts frozen).

## Open risks / known debt

- The loader does not validate `entry`/`stack_top` against the payload (ABI does not require it); a
  bad header surfaces as a fetch fault at run time (exit 1).
- `MTIME` counts fetched instruction words, so a WFI wake retire itself is not counted; the
  `timer_tick` case asserts the observable tick behaviour after a wake.
- A `.equ` alias of a label loses the address-derived flag, so using it as a branch target treats
  the value as a byte offset; use the label directly. Documented.
- `.include` resolution is relative to the name passed to `assemble_named`; `vrun` passes the CLI
  path, and the resolver treats `from` as a path.
- No wasm32 build was attempted for `vasm`/`vdev`; both are `core`+`alloc` with no host I/O, but S8
  owns the parity check.
- UART has no input path in v1 (RX reserved; keyboard lands in S6b). `--keys` is rejected.
- ISA §9 says `%` is "modulo" without specifying negative operands; vasm evaluates the C-like
  truncating remainder (`-7 % 3 == -1`), documented in the vasm README and pinned by a test.
- **S4a brief repeats the stale `li` via ADDI line** (`docs/sessions/S4a-backend-core.md:13`); the
  backend must emit `LUI`+`ORI` per ISA §9/ADR-0002. Recorded here so S4a gets the same erratum.

## Blockers

- None.

## Next actions (ordered)

1. Start a **fresh** session and paste the S3 kickoff prompt from `docs/sessions/S3-lang-frontend.md`.
2. S3 reads this handoff first: the assembler API (`assemble_named`), the corpus format, the
   timer/WFI semantics and the exit-code contract are the interfaces the V-lang backend will build
   on.
3. Keep `vasm`/`vdev` `no_std` + host-I/O-free; all new host I/O belongs in `vrun`.
4. **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
   founder-owned and agents must not edit it — update it at the next planning pass.

## Uncommitted files

To be committed in the closing S2 commit (after this panel), subject
`S2: assembler, disassembler, UART/timer, vrun CLI`:
`Cargo.toml`, `Cargo.lock`, `Drivers/**`, `Language/vasm/**`, `Tools/vrun/**`, `tests/**`,
`README.md`, `CHANGELOG.md`, `docs/activeContext.md`, `docs/ROADMAP.md`, `state/**`.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 8/8 (7 brief commands + clippy) | `scripts/gates/task-gate.sh "rm -rf /var/tmp/opencode/s2 && mkdir -p /var/tmp/opencode/s2" "cargo test -p vasm -p vdev -p vrun" "cargo run -p vrun -- asm tests/asm/hello.s -o /var/tmp/opencode/s2/hello.vbin" "cargo run -p vrun -- run /var/tmp/opencode/s2/hello.vbin --transcript /var/tmp/opencode/s2/hello.txt --max-instr 100000" "grep -q 'hello, vcpu' /var/tmp/opencode/s2/hello.txt" "cargo run -p vrun -- disasm /var/tmp/opencode/s2/hello.vbin \| sed -n '1,5p'" "cargo run -p vrun -- test" "cargo clippy -p vasm -p vdev -p vrun --all-targets -- -D warnings"` | `GATE PASSED (8 command(s))`, every step `PASS`, run on the final tree (log: `/var/tmp/opencode/s2-gate.log`) |
| Full workspace suite green | `cargo test --workspace` | 240 tests pass: vcpu 168 + doctest 1, vasm 36 (assemble 26, image 6, roundtrip 2, reserved 2) + doctest 1, vdev 19, vrun 15 (appended to `/var/tmp/opencode/s2-gate.log`) |
| Hello transcript | `cargo run -p vrun -- run /var/tmp/opencode/s2/hello.vbin --transcript /var/tmp/opencode/s2/hello.txt --max-instr 100000` | stdout `hello, vcpu`; `vrun: steps=39 fetched=39 exit=0`; the file is exactly `hello, vcpu\n` |
| Corpus green (9 cases) | `cargo run -p vrun -- test` | `9 passed, 0 failed`: arith 44/44, csr 26/26, hello 39/39, mem 54/54, pseudo 56/56, timer 38/37, timer_tick 110033/110032, trap 42/42, uart 24/24 |
| Disassembly works | `cargo run -p vrun -- disasm /var/tmp/opencode/s2/hello.vbin \| sed -n '1,5p'` | `0x00000000: 0x28800701  lui a0, 0x00701` … `0x0000000c: 0x65040000  sb t0, 0(a0)` |
| Pseudo expansions exact | `cargo test -p vasm --test assemble li_expansion_is_exact_for_edge_constants` | 1 passed (bits 11/27/31, low-12 0x800/0xFFFF, omission, negatives, `_` separators) |
| Pseudo table exact | `cargo test -p vasm --test assemble pseudo_expansions_are_exact` | 1 passed (12 pseudos against independent encoders) |
| `--base` biasing | `cargo test -p vasm --test assemble la_is_base_biased_and_omits_ori_at_zero_low_bits` | 1 passed; header entry/load/stack asserted |
| `--base` forward-label fixpoint | `cargo test -p vasm --test assemble la_to_forward_label_with_nonzero_low_bits_emits_two_words` | 1 passed; `LUI<<12 \| ORI == 0x0010_1008` |
| `--base` header/`.word` biasing | `cargo test -p vasm --test assemble base_biasing_applies_to_labels_org_and_the_header` | 1 passed |
| `--base 0x100000` smoke (reproducible fixture) | `cargo run -q -p vrun -- asm tests/smoke/base.s -o /var/tmp/opencode/s2/base.vbin --base 0x100000 && cargo run -q -p vrun -- run /var/tmp/opencode/s2/base.vbin` | `base ok`, `steps=47 fetched=47 exit=0`; header `entry=0x00100000 load=0x00100000 stack_top=0x00110000` |
| Image round-trip | `cargo test -p vasm --test image` | 6 passed (magic `VBIN`, version, length mismatch, oversized, truncated, header fields) |
| Disasm round-trip property | `cargo test -p vasm --test roundtrip` | 2 passed: every canonical encoding across all formats/CSR forms, plus a whole-program disassemble → assemble byte equality |
| Reserved encodings rejected | `cargo test -p vasm --test reserved` | 2 passed: ALU funct 15, shift/U-format reserved bits, system junk fields, CSR imm[15:12], opcodes 0x27/0x3F → `None`/`.word`/`.byte` |
| `.include` via injected resolver | `cargo test -p vasm --test assemble include_is_resolved_through_the_injected_resolver` | 1 passed (resolver receives the including file name) |
| `.include` cycles rejected | `cargo test -p vasm --test assemble include_cycles_are_rejected` | 1 passed |
| `.include` smoke (reproducible fixture) | `cargo run -q -p vrun -- asm tests/smoke/include_main.s -o /var/tmp/opencode/s2/inc.vbin && cargo run -q -p vrun -- run /var/tmp/opencode/s2/inc.vbin` | `!`, `steps=6 fetched=6 exit=0` |
| Directives/guards | `cargo test -p vasm --test assemble` | 26 passed: `.align`, duplicate `.equ`, `.set`, constant-only layout operands, `.space`/`.byte`/`.half`/`li`/`.word`/`lui` ranges, label differences, include depth, nesting bound, precedence |
| UART STATUS contract (R2 B1) | `cargo test -p vdev uart::tests::status_reports_tx_ready_and_rx_not_ready`; `cargo run -q -p vrun -- test` (uart case) | 1 passed reading `0b01`; uart case passes with `li t3, 1` |
| Timer time base after WFI (R2 B2) | `cargo test -p vdev timer::tests::fast_forward_keeps_the_instruction_time_base`; `vrun test` (timer_tick) | test passes (offset 3 + 50k instr = mtime 4); `timer_tick` passes with `MTIME_LO == 3` after 110,000 instructions |
| Exit codes (0/1/2) | `cargo test -p vrun --test cli` | 15 passed: HALT 3 → 1, trap → 1, deadlock → 1, budget → 1, unknown command/flag/`--window` → 2, bad header/version → 1, unreadable files → 1, kernel cap/app cap/RAM end → 1, assembly diagnostics → 1, `--tick-instrs`/`--max-instr` 0 → 2 |
| Deadlock is not a budget rule | `cargo test -p vrun --test cli a_suspended_wfi_with_no_wake_source_is_a_deadlock` | 1 passed; deadlock message carries pc + steps + fetched, distinct from the budget message |
| Cpu untouched | `git diff -- Cpu` | empty |
| Contracts untouched | `git diff -- docs/specs` | empty |
| Host-I/O boundary | `grep -rn "std::\|unsafe\|thread\|Instant\|SystemTime" Language/vasm/src Drivers/src` | only doc prose and the two `#![forbid(unsafe_code)]` lines; vasm has no dependencies, vdev depends only on `vcpu` |
| Clippy clean | `cargo clippy -p vasm -p vdev -p vrun --all-targets -- -D warnings` | `Finished`, no warnings |
| Visual evidence | n/a | no GPU/UI/app change in S2 (screenshot gate not triggered) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S3-lang-frontend.md` → `Language/vasm/README.md` (the assembler API is the S3
  backend's output target).
- `vrun test` is the first cross-tool test in the project: a V-lang golden transcript will slot into
  the same `<name>.s`/`.out`/`.exit` corpus once S4 emits assembly.
- **S4a erratum**: its brief says "`li` via ADDI"; the contract is `LUI`+`ORI` (ISA §9, ADR-0002),
  exactly as S2 implemented and tested.
- Timer rule: `MTIME` = true retired instructions / tick size **plus** a tick offset granted only by
  the WFI fast-forward; never set the retired count to a future instruction index.
- Do not: change `docs/specs/*` without an ADR, add opcodes/CSRs, pull S4+ work forward, or move
  host I/O out of `vrun`. `Cpu/` is frozen at S1 and `vasm`/`vdev` are `no_std`.
