# Handoff — S1 — vCPU core (`vcpu`), 168 conformance vectors

## Objective (what this session was asked to deliver)

Implement the frozen ISA (`docs/specs/ISA.md` v1) as a deterministic, testable machine core —
registers, decoder/executor, trap engine, IRQ lines, a bus with RAM plus a test device. No assembler,
no CLI (that is S2). Contracts: `ISA.md` and `MEMORY-MAP.md` §1–2.

## Phase / status

- Phase: S1 — **GREEN** (re-verified from ground truth in a fresh audit session; no core change).
- Commits: `3366e43` `S1: vCPU core + conformance vectors` (original implementation);
  `1fbd0ce` `S1: audit follow-up — 5 conformance vectors (168 total)` (this session);
  this file is the closing state commit.
- Contracts touched: **none** — `docs/specs/ISA.md` and `MEMORY-MAP.md` v1 unchanged; no ADR needed.

## What this session actually did

The brief was already implemented and committed at `3366e43`. Re-implementing would have destroyed a
verified artifact, so this session audited it instead of redoing it:

1. Read `AGENTS.md`, `state/session-state.json`, `state/handoff/latest.md`, `docs/activeContext.md`,
   `docs/specs/ISA.md` (all), `docs/specs/MEMORY-MAP.md` §1–2, and the full `Cpu/` tree.
2. Independently ran the DoD gate and traced the implementation against the ISA.
3. Dispatched the 4-lane panel required by the brief: R1 (ISA semantics), R2 (bus/traps/determinism),
   Q1 (scope), Q2 (DoD/evidence). All four returned APPROVED; no blocking code finding.
4. Closed the coverage gaps the panel cited with **five test-only vectors** (no `Cpu/src` change):
   `CSRRC rs1=r0`, `CSRRSI` set path, `CSRRCI uimm=0`, `AUIPC` reserved bit 20, and a device mapped
   exactly at `ram_size()` (the RAM→VRAM adjacency the frozen map depends on).
5. Mutation-checked the new bus vector: changing `base < self.ram.size()` to `<=` makes
   `Cpu/tests/bus.rs:48` panic (the `map(..).unwrap()`); the tree was restored and
   `git diff -- Cpu/src` is empty.
6. A fresh confirmation lane returned CHANGES_REQUESTED **only** on EOL artifact count drift
   (docs still said 163). That drift is fixed in this commit set; the lane's other two items
   (gate result, empty `Cpu/src` diff) were closed by direct shell evidence below.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Audit, don't redo.** `Cpu/src/*` is byte-identical to `3366e43` (`git diff -- Cpu/src` empty).
  All session changes are tests plus the README count.
- **Five coverage vectors added** (163 → 168; alu 41→42, system 56→59, bus 20→21), each derived from
  a spec clause the panel named: ISA §7 no-write rules, ISA §3 U-format bit 20, MEMORY-MAP §1
  adjacency at `0x0040_0000`.
- **The two CSR no-write vectors pin `rd = old`, not the suppressed write.** In v1 every CSR write is
  value-idempotent (`old & !0 == old`), so the skip branch is architecturally unobservable; the test
  comments say so instead of over-claiming. They still fail if a skip path drops the `rd` read.
- **The bus adjacency vector is discriminating.** It writes `0xDEAD_BEEF` through `ram_mut()` and
  reads it back through the bus, so "last RAM word" cannot be satisfied by a zero-filled device.
- **Panel outcome:** R1/R2/Q1/Q2 APPROVED; one fresh-lane CHANGES_REQUESTED on docs drift only,
  fixed here. Zero unresolved blocking findings on code.

## Open risks / known debt

- **Wasm parity unverified** — `core` + `alloc` only, no host I/O, but no `wasm32-unknown-unknown`
  build was made. S8 owns the check.
- **`Memory` not yet wired into a device** — S5 `vgpu` takes `&mut dyn Memory`; S2's `vrun` must not
  hold `bus.ram_mut()` across a step.
- **Suite is unit-level** — S2's `.s` conformance corpus is the first cross-tool test.
- **Hang-based regression signal** — `run_until_is_bounded_when_fetch_faults_repeat` detects the old
  defect by terminating; CI should run `cargo test` with a per-test timeout.
- **`TestDevice::new` base/len duplicates `Bus::map`** — a mismatch silently reads zeros/drops
  writes (documented); the new adjacency vector uses matching `(base, len)`.
- **CSR no-write branch is mutation-blind** — see decision above; not fixable without a
  side-effecting CSR, which v1 does not have.

## Blockers

- None.

## Next actions (ordered)

1. Start a **fresh** session and paste the S2 kickoff prompt from `docs/sessions/S2-assembler-cli.md`
   (`vasm` + `vrun`, UART/timer devices, hello transcript, conformance corpus).
2. S2 must read `Cpu/README.md` §"v1 semantics notes" first; `run_until` budgets machine steps, not
   only fetches, and `executed` counts fetches only.
3. Keep `vcpu` host-I/O-free: devices live in `vdev`/`vrun`, never in the core.

## Uncommitted files

- None at close (this file is committed with the closing state commit).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full suite green | `cargo test -p vcpu` | 168 passed, 0 failed (alu 42, bus 21, control 23, memory 23, system 59) + 1 doctest |
| DoD gate, 4/4 | `scripts/gates/task-gate.sh "cargo test -p vcpu" "cargo build --workspace" "test \"$(cargo test -p vcpu -- --list 2>/dev/null \| grep -c ': test')\" -ge 60" "cargo clippy -p vcpu --all-targets -- -D warnings"` | `GATE PASSED (4 command(s))`, `exit=0` — run after the final test edit |
| Test count ≥ 60 | `cargo test -p vcpu -- --list \| grep -c ': test'` | 169 listed (168 vectors + 1 doctest) |
| Clippy clean | `cargo clippy -p vcpu --all-targets -- -D warnings` | clippy 0.1.92, `Finished`, no warnings |
| Core unchanged this session | `git diff -- Cpu/src` | empty (byte-identical to `3366e43`) |
| New bus vector is live | mutate `base < self.ram.size()` → `<=`, run `cargo test -p vcpu --test bus device_mapped_at_ram_end_is_adjacent_to_ram` | `panicked at Cpu/tests/bus.rs:48:6` (the `map(..).unwrap()`), `FAILED`; mutation reverted, `git diff -- Cpu/src` empty |
| ALU group mapped (ISA §4 0x00–0x0B) | `cargo test -p vcpu --test alu` | 42 passed: e.g. `add_wraps_at_32_bits`, `div_int_min_by_minus_one_is_int_min`, `shift_immediate_reserved_bits_are_illegal`, `lui_reserved_bit_20_is_illegal`, `auipc_reserved_bit_20_is_illegal` |
| Branch/JAL group (ISA §4 0x0C–0x13) | `cargo test -p vcpu --test control` | 23 passed: e.g. `jal_misaligned_target_traps_before_writing_rd`, `jalr_reads_rs1_before_writing_rd`, `taken_branch_with_misaligned_target_traps`, `untaken_branch_with_misaligned_offset_does_not_trap`, `blt_compares_signed_in_b_format_field_order` |
| Load/store group (ISA §5) | `cargo test -p vcpu --test memory` | 23 passed: e.g. `lb_sign_extends_byte`, `lw_misaligned_traps_without_writing_rd`, `lhu_misaligned_traps`, `store_to_unmapped_address_faults`, `mapped_device_records_stores` |
| System/CSR/trap/IRQ group (ISA §6–§8) | `cargo test -p vcpu --test system` | 59 passed: e.g. `ecall_traps_with_cause_11`, `trap_saves_mie_and_clears_it`, `mret_restores_mie_and_sets_mpie`, `interrupt_resumes_after_mret`, `wfi_wake_with_interrupt_enters_handler_after_wfi`, `run_until_is_bounded_when_fetch_faults_repeat`, `csrrsi_sets_bits` |
| Bus/MMIO decode group (MEMORY-MAP §1) | `cargo test -p vcpu --test bus` | 21 passed: e.g. `unmapped_and_crossing_accesses_error`, `device_access_straddling_a_region_edge_errors`, `fetch32_reads_ram_only`, `device_mapped_at_ram_end_is_adjacent_to_ram`, `cloned_bus_deep_copies_devices_and_ram` |
| Host-I/O boundary | `grep -rn "std::\|unsafe\|thread\|Instant\|SystemTime" Cpu/src Cpu/Cargo.toml` | 2 hits only: `Cpu/src/lib.rs:7` doc prose, `Cpu/src/lib.rs:30` `#![forbid(unsafe_code)]`; no deps in `Cargo.lock` |
| No S2 work pulled in | `find . -name Cargo.toml`; `grep -rn "fn main\|argv" Cpu` | root + `Cpu/Cargo.toml` only; `members = ["Cpu"]`; no `fn main`, no `argv`, no `[[bin]]` |
| Contracts untouched | `git status --short docs/specs docs/sessions` | empty |
| Review panel | 4 lanes + 2 re-review lanes + 1 fresh confirmation | R1 APPROVED (39 opcode rows / 15 functs; round 2 APPROVED on new vectors), R2 APPROVED (round 2 APPROVED on the adjacency vector), Q1 APPROVED (8/8 brief tasks, no scope creep), Q2 APPROVED (static evidence; exec gaps closed by orchestrator gate run), fresh lane CHANGES_REQUESTED on EOL count drift → fixed here; zero unresolved blocking code findings |
| Visual evidence | n/a | no visual/UI/GPU work this session (screenshot gate not triggered) |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S2-assembler-cli.md` → `Cpu/README.md` (semantics notes before writing `vrun`).
- **S2 brief erratum (do not follow the brief here):** `docs/sessions/S2-assembler-cli.md` "Read
  first" item 2 says "`li` via ADDI"; the frozen contract is **`li`/`la` expand via `LUI`+`ORI`**
  (`docs/specs/ISA.md` §9 pseudo table, ADR-0002, `state/session-state.json` decision "supersedes
  the earlier LUI+ADDI note"). Implement and test the `LUI`+`ORI` expansion.
- Do not: change `docs/specs/*` without an ADR, add opcodes/CSRs, pull S3+ work forward, or put host
  I/O inside `vcpu`. S2 owns `vasm`/`vrun`/`vdev`; the core stays a library.
