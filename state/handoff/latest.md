# Handoff — S4b — V-lang aggregates + execution suite

> Regenerated at the END of the S4b session from `state/handoff/TEMPLATE.md`. This file supersedes
> the S4a handoff; the next session starts at `docs/sessions/S5-gpu-spark.md`.

## Objective (what this session was asked to deliver)

Complete the V-lang language surface for OS/app work — arrays, structs, pointers (`&`, `*`, `*p = v`,
`p[i]`), copy-on-assign, aggregate parameters by pointer, and the runtime memory primitives — and
prove it on the machine with a 20+ program execution suite, a `--base 0x0015_0000` slot test, and
`examples/fib.vl` printing `fib(10) = 55`, keeping `examples/hello.vl` green.

## Phase / status

- Phase: S4b — **GREEN**. DoD gate 9/9 on the final tree; `cargo test -p vlang --test exec` = 3
  tests (22 fixtures + fib + determinism); workspace 415 passed + 1 ignored. Panel: R1/R2/Q1
  APPROVED, Q2 CHANGES_REQUESTED → APPROVED, fresh confirmation APPROVED; zero blocking findings.
- Commit: `S4b: V-lang aggregates + exec suite` (hash assigned at commit; contains this handoff).
- Contracts touched: **none** — `git diff -- docs/specs` is empty; no ADR needed. `Cpu/`,
  `Language/vasm/`, `Drivers/`, `tests/frontend/`, `tests/conformance/` and the frontend goldens are
  untouched. `Language/vlang/src/sema` was not modified at all this session.

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S4b brief, LANGUAGE §5/§6, ABI §2/§4,
   ISA §2–4/§9 and the S4a backend; ran the north-star alignment check (S4b serves the "own systems
   language" pillar; no drift; the founder-owned NORTH-STAR "Current stage" is still stale).
2. Extended the IR and emitter with the aggregate model: memory-only aggregate values, `AddrSlot`,
   `AddrLocal`, typed `Load`/`Store`, `MemCopy`, and aligned `LocalSlot` frame allocations; added
   address computation for `&`, `*`, `p[i]` and field chains; lowered struct literals, aggregate
   local init/assign, aggregate arguments (ABI §2 pointers) and typed sub-word accesses; local
   scalar reads re-canonicalise their slot so narrow pointer writes stay canonical.
3. Delegated the runtime/wiring slice (`Language/runtime/mem.s`, runtime README, `vrun lang build`
   prepends `rt0-halt.s` + `mem.s`) to a writer and verified it (hello still builds and runs).
4. Wrote `Language/vlang/tests/exec.rs` and 22 data programs under `tests/exec/` with exact
   `.out`/`.exit` companions (the S2 corpus convention), the repo-root location the brief's gate
   command uses; added the slot-base fixture (`--base 0x0015_0000`), the fib example test and an
   aggregate determinism/hash test; updated `backend_core.rs` (runtime mem prelude, aggregate
   execution test replacing the obsolete S4b-diagnostics test) and the `backend/mod.rs` unit test.
5. Deliberately regenerated `tests/backend/core.{asm,ir}` (the only golden delta: the bool local read
   now re-canonicalises, one `sltu`, frame +4 bytes). Verified the diff contains nothing else.
6. Wrote `examples/fib.vl`, updated `Language/vlang/README.md`, `Language/README.md`,
   `Language/runtime/README.md`, `Tools/vrun/README.md`, `CHANGELOG.md`, `docs/activeContext.md`,
   `state/session-state.json` and this handoff; then the 4-lane panel and the closing commit.

## Decisions made (append-only; mirrored into state/session-state.json)

- **Aggregates are memory-only.** Structs/arrays never occupy a vreg: an aggregate local is an
  aligned frame allocation (`LocalSlot`) below the vreg slots, an aggregate parameter is the ABI §2
  pointer, and aggregate values in expressions are always addresses. `&x` for a scalar exposes the
  binding's typed 4-byte slot; for an aggregate it exposes the allocation.
- **Frame.** `frame = 40 + 4·nregs` plus aggregate allocations laid out downward with natural
  alignment and the total rounded to 4; functions without aggregates keep the S4a frame byte-for-byte.
- **Copy semantics.** Assignment/initialisation of aggregates, struct-literal aggregate fields and
  element copies lower to `Op::MemCopy` → `call __memcpy` (LANGUAGE §5 memcpy semantics). Struct
  literals are written field by field in source order (evaluation order preserved); a literal used
  as a local initialiser fills the destination directly, otherwise it fills a temporary.
- **Typed accesses.** Every memory read is `lb/lbu/lh/lhu/lw` + canonicalisation, every write is
  `sb/sh/sw`; `u32 ↔ *T` casts are identities. Local scalar reads re-canonicalise from their slot, so
  a narrow pointer write (`*p = -1` through `*i8`) is observed correctly — the deliberate golden
  delta.
- **Runtime.** `Language/runtime/mem.s` implements `__memcpy(dst,src,len)->dst`,
  `__memset(dst,byte,len)->dst`, `__strlen(s)->len`, `__streq(a,b)->0/1` byte-by-byte with
  caller-saved registers only; `vrun lang build` prepends `rt0-halt.s` then `mem.s` (CLI unchanged).
  `__strlen`/`__streq` are callable from V-lang via `extern fn`; `tests/exec/runtime_mem.vl` pins
  `__memset`/`__memcpy` (fill byte, `len = 0`, `a0 = dst`) and `tests/exec/strings.vl` pins
  `__strlen`/`__streq` (equal, mismatch, prefix, empty cases).
- **Execution suite.** `tests/exec.rs` (crate) discovers `tests/exec/*.vl` (repo root), one sorted
  loop, exact `<name>.out`/`<name>.exit`, `base_slot.vl` at `0x0015_0000`; 22 fixtures + the fib
  example + a determinism test (byte equality plus a hard-coded FNV-1a of `struct_copy.vl` asm, so
  aggregate codegen is pinned across processes). The harness owns the filesystem reads; the `vlang`
  library remains host-I/O-free.
- **Assignment order.** `=` stores evaluate the right-hand side before the target address; compound
  assignments resolve the target storage once (read, compute, write). LANGUAGE §5 fixes operand order
  but not target-vs-value order; the choice is documented in the README and pinned by
  `compound_assignment_evaluates_the_target_once` (a side-effecting `*(f())`/`arr[g()]` base runs once).
- **Deliberate non-goals kept.** Aggregate return-by-value and aggregate casts remain errors;
  constant aggregates (`const P: Point = …` used at run time) are a clean diagnostic rather than
  materialised storage. `&array` follows the contract and decays to `*T` (`pointer_to` applies the
  element decay; `&arr` is the element pointer, `&[[i32;3];2]` is `*[i32;3]`).
- **Array seeds.** v1 has no array literal; fixtures seed a local array by copying `*(ptr to [T;N])`
  from zeroed RAM (`0x002F_0000`), the documented "arrays are populated through pointers" idiom.

## Open risks / known debt

- Spill-all codegen remains unoptimized (a register allocator is an S9 hardening candidate; it would
  regenerate the asm golden).
- `__memcpy` is byte-granular (correct, deterministic, slower than a word fast path); aggregate copies
  are not inlined.
- Constant aggregate values are not materialised at run time (documented v1 codegen gap; copy through
  a `static`).
- `&array` decays to `*T` per LANGUAGE §5 (one level for nested arrays: `&[[i32;3];2]` is
  `*[i32;3]`), matching the frontend's `address_of_an_array_decays` test; there is no divergence.
- Alias writes to a scalar local are canonicalised on read, but the bytes outside the declared width
  in its 4-byte slot are padding that only raw alias accesses can observe (unchecked by contract).
- The exec suite pins one non-zero base (`0x0015_0000`); other slot bases are covered only by the
  loader/vasm tests.
- The runtime symbols `__memcpy/__memset/__strlen/__streq` are not in the sema reserved list: a
  V-lang *definition* named `__memcpy` reaches assembly as a duplicate symbol rather than a sema
  error (extern declarations must stay legal). Follow-up: a definition-only reserved rule.
- Aggregate assignment to an existing value materialises a temporary before `__memcpy` (declaration
  paths fill in place); deliberate — no optimizer in S4b.
- Reviewer lanes have no shell (as in S1–S4a), so their verdicts are static/log-based; the
  orchestrator's gate log is the execution evidence.

## Blockers

- None.

## Next actions (ordered)

1. Start a **fresh** session with the S5 kickoff prompt from `docs/sessions/S5-gpu-spark.md`; read
   this handoff first (the language now covers everything the kernel/apps need).
2. S5: vgpu + spark target (the language's shader dialect) — no S5 work was pulled into S4b.
3. Optional follow-ups: a definition-only reserved rule for runtime symbols (sema),
   constant-aggregate materialisation (with an exec fixture), a word-wise `__memcpy` fast path, and
   CLI success-path tests for `--emit`/`-o`.
4. **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
   founder-owned and must not be edited by agents — update at the next planning pass.

## Uncommitted files

None at close — the closing commit contains `Language/vlang/src/backend/{ir,emit,mod}.rs`,
`Language/vlang/tests/{backend_core.rs,exec.rs,backend/core.asm,backend/core.ir}`,
`Language/vlang/README.md`, `Language/runtime/{mem.s,README.md}`, `Language/README.md`,
`Tools/vrun/{README.md,src/lang.rs}`, `tests/exec/**`, `examples/fib.vl`, `CHANGELOG.md`,
`docs/activeContext.md`, `state/session-state.json`, `state/handoff/latest.md`.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 9/9 | the brief's exact `scripts/gates/task-gate.sh …` block (fib + slot + workspace) | `GATE PASSED (9 command(s))`, every step `PASS` on the final tree (`/var/tmp/opencode/s4b-gate.log`) |
| Exec suite green | `cargo test -p vlang --test exec` | 3 passed, 0 failed; `PASS <name>` for all 22 fixtures (visible with `--nocapture`), incl. `base_slot (base 0x00150000, 0)` |
| Crate suite green | `cargo test -p vlang` | 173 executed: 136 lib + 20 backend_core + 3 exec + 13 frontend + 1 doctest (+1 ignored golden updater) |
| Workspace green | `cargo test --workspace` | 415 passed, 0 failed, 1 ignored (412 non-doctest + 3 doctests) |
| Clippy clean | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished`, no warnings |
| fib transcript | `vrun lang build examples/fib.vl -o …/fib.vbin` + `run --transcript …/fib.txt --max-instr 2000000` | `size=1779`, `steps=9869 fetched=9869 exit=0`; transcript `fib(10) = 55\nrec(10) = 55\n`, sha256 `f05d3f344d6e36b83496dbc5da271d25a4a7654ccee3d1321a42b788a9ec2f00` |
| Slot-base biasing | `vrun lang build tests/exec/base_slot.vl --base 0x00150000 -o …/slot.vbin` + run | header `entry=0x00150000 load=0x00150000 stack_top=0x00160000 size=1742`; transcript `slot base ok\n`, sha256 `e61f10d4fd04a7c3c3dca4d5fa99ca4ff61c947bf444f5f164091351f576ef7a` |
| hello stays green | `vrun lang build examples/hello.vl` + run | `size=812`, `steps=555 exit=0`, transcript `hello from v-lang\n`, sha256 `4a2d6fb135794f41591de904c35e6b7466e453eabef6f1c5a371068d274020a5` (unchanged from S4a) |
| Aggregate goldens unchanged except the deliberate delta | `cargo test -p vlang --test backend_core golden_asm_and_ir` + regenerated diff review | 1 passed; diff contains only the bool-read `sltu`, the +1 vreg slot shift and frame 264→268; no new function or data change |
| Determinism | `codegen_is_deterministic`; `aggregate_codegen_is_deterministic` | 1 passed each; byte-identical IR+asm across independent runs; FNV-1a asm hash `0x3ebc009a413faddd` (core) and a hard-coded `0x43b617129daf1125` pin for `struct_copy.vl` (cross-process) |
| Aggregate copies use the runtime | `cargo test -p vlang --lib backend::tests::compiles_aggregates_and_pointer_code`; exec asm | 1 passed; `call __memcpy` in the asm, `memcpy` in the IR |
| Runtime primitives | `tests/exec/{runtime_mem,strings}.vl` (`extern fn __memset/__memcpy/__strlen/__streq`) | PASS, exit 0 (`__memset` fill + `len 0`; `__memcpy` 4 bytes + `len 0`; both return `a0 = dst`; `__strlen("v-lang") == 6`; `__streq` equal/mismatch/prefix/empty) |
| Aggregate stack argument + forwarding | `tests/exec/struct_copy.vl` (`forward(…, ctr: Counter)` → `sum_counter(ctr)`) | PASS, exit 0 (aggregate arg 4 travels on the stack as a pointer and is forwarded to another aggregate parameter) |
| Array-typed struct field | `tests/exec/large_copy.vl` (`struct Grid { cells: [i32;4], tag: i32 }`) | PASS, exit 0 (`g.cells[i]` reads/writes, whole-struct copy includes the array, `&g.cells` decays to `*i32`, `sizeof(Grid) = 20`) |
| `&array` decay | `tests/exec/{pointer_index,matrix,runtime_mem,large_copy}.vl` | PASS, exit 0 (`&halves` → `*i16`, `&grid` → `*[i32;3]`, `&buf` → `*u8`, `&g.cells` → `*i32`) |
| Compound target evaluated once | `cargo test -p vlang --test backend_core compound_assignment_evaluates_the_target_once` | 1 passed (a side-effecting `*(f())`/`arr[g()]` base runs exactly once) |
| Copy-on-assign independence | `tests/exec/{struct_copy,arrays,large_copy,matrix}.vl` | PASS, exit 0 (mutating the copy never changes the original) |
| ABI aggregate params | `tests/exec/{array_param,struct_copy}.vl` | PASS, exit 0 (callee reads caller storage; field writes through `*T` land) |
| Sub-word alias canonicalisation | `tests/exec/subword_mem.vl` | PASS, exit 0 (`*i8 = -1` through a pointer, then the `i8` local reads `-1`) |
| S4b unit test rewritten | `cargo test -p vlang --lib backend::tests` | 11 passed incl. `compiles_aggregates_and_pointer_code` |
| Contracts frozen | `git diff -- docs/specs` | empty |
| Unrelated crates untouched | `git diff --stat -- Cpu Drivers Language/vasm tests/frontend tests/conformance Language/runtime/rt0-halt.s` | empty |
| Host-I/O boundary | `grep -rn "std::fs\|std::env\|std::process\|std::thread\|std::time\|HashMap" Language/vlang/src/lib.rs Language/vlang/src/backend Language/vlang/src/sema` | no matches (tests own the filesystem reads) |
| Zero regular deps | `cargo tree -p vlang --edges normal` | only `vlang`; dev-deps vcpu/vasm/vdev |
| Visual evidence | n/a | no GPU/UI/app change; screenshot gate not triggered |

## Panel outcome (4 lanes + fresh confirmation, disjoint scopes)

Round 1 (R1/R2/Q1 entered in parallel; Q2 returned changes first):

- **R1 (reviewer, aggregate lowering/ABI): APPROVED.** Verified index scaling by pointee/element size,
  field offsets from `StructLayout`, frame local alignment (S4a frame byte-identical with no
  aggregates), memcpy sizes (struct/array padding, arrays of structs), struct-literal source order,
  aggregate args/params as pointers (arg scratch vs vreg slots, stack args 4–7), typed widths and
  alias canonicalisation, static aggregates, null/pointer equality, and no panic path. Non-blocking
  notes actioned: `AddrLocal` no longer silently falls back to `fp + 0` (internal `unreachable!`);
  aggregate stack argument (index 4) forwarded between aggregate params (`struct_copy.vl::forward`);
  array-typed struct fields covered (`large_copy.vl::Grid`); assignment target-vs-value order aligned
  and pinned; struct-literal temporaries accepted (no optimizer in S4b).
- **R2 (reviewer, runtime/determinism/contract boundaries): APPROVED.** Hand-simulated
  `__memcpy/__memset/__strlen/__streq` (len 0/1, NUL termination, prefix mismatch, empty strings,
  caller-saved registers only), confirmed the two `vrun lang build` composition sites are identical,
  found deterministic ordering only (`BTreeMap`/`Vec`, no `HashMap`), a sorted deterministic exec
  harness, and the host-I/O/zero-dependency/frozen-crate boundaries intact. Notes actioned:
  `__memset`/`__memcpy` now executed through `extern fn` (`runtime_mem.vl`: fill byte, `len 0`,
  `a0 = dst`); `__streq` prefix/empty cases (`strings.vl`); cross-process aggregate pin (hard-coded
  FNV); README wording about the runner fixed. Follow-up recorded: runtime symbols are not in sema's
  reserved list (a same-named V-lang *definition* surfaces as an assembler duplicate, not a sema
  error; extern declarations must remain legal).
- **Q1 (requirements-reviewer, verbatim scope): APPROVED.** Tasks 1–6 present, out-of-scope list
  respected, inherited contract intact (program-only asm, vrun entry rule/prepend, spill-all frame
  constants, 7→4 pushes, dotted labels, MMIO value-before-address, placeholders replaced, frozen
  `docs/specs`/`Cpu/`/`vasm`/`vdev`, no S5 pull-forward). Notes: `mem.s` is stricter than the brief's
  "4-byte aligned" (byte-granular, documented); static/global arrays are unconstructible under the
  frozen grammar (documented; covered via pointer seeding and static structs); extra README touches
  are EOL-appropriate; panel rows must be filled (this section).
- **Q2 (requirements-reviewer, acceptance/evidence): CHANGES_REQUESTED → APPROVED (round 2).** Round 1
  findings: unfilled panel artifact, a false `&array` no-decay claim, `__memset` unexecuted, a stale
  `backend::tests` count, array-typed struct fields unexercised, and missing `.out`/`.exit` artifact
  entries. All fixed: decay corrected to `*T` everywhere (LANGUAGE §5, sema's
  `address_of_an_array_decays`) with fixtures using it directly; `runtime_mem.vl`; counts refreshed
  (22 fixtures, vlang 173, workspace 415); `Grid` + forwarded aggregate arg; artifact entries added;
  this panel section filled. Round 2: every finding statically closed; remaining note is that the
  gate log/transcript hashes are orchestrator execution evidence (lanes have no shell).
- **Fresh confirmation lane: APPROVED.** Independently re-derived every new fixture expectation,
  confirmed `CompoundPlace` resolves all target kinds once with result narrowing, the aggregate
  order-swap keeps both operand vregs live until `__memcpy` (self-copy safe; overlap outside the
  documented contract), `AddrLocal` is unreachable for valid programs, counts and decay docs match
  the tree, and the S4a golden cannot be perturbed (`core.vl` has no aggregates). Nits actioned:
  "never panics" wording corrected to "no user-reachable panics; internal invariants fail fast";
  duplicated FNV comment removed.

**Zero unresolved blocking findings; at least one APPROVE in each family on the final tree.**

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S5-gpu-spark.md` → `docs/specs/LANGUAGE.md` §9 (spark) + `docs/specs/MEMORY-MAP.md`.
- `cargo test -p vlang` and `cargo test -p vlang --test exec` are the language regression nets;
  `tests/backend/{core.asm,core.ir}` and the frontend goldens are pinned — regenerate only deliberately
  (`golden_updater` is `#[ignore]`d).
- S4b inherits: memory-only aggregates, typed accesses, `__memcpy` copies, ABI §2 pointer parameters,
  `.`-namespaced internal labels, and no entry rule in `backend::compile` (vrun owns it).
- Do not: change `docs/specs/*` without an ADR, add opcodes/CSRs, pull S5+ work forward, or move
  host I/O into the `vlang` library. `Cpu/` is frozen at S1; `vasm`/`vdev` stay `no_std`.
