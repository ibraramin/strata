# Handoff — S3 — V-lang frontend + golden diagnostics

> Regenerated at the END of the S3 session from `state/handoff/TEMPLATE.md`. This file supersedes
> the S2-audit handoff committed in `ae8dbe1` (which described this session's work-in-progress from
> a mid-flight snapshot).

## Objective (what this session was asked to deliver)

A strict, fully-diagnostic frontend for the frozen v1 language (`docs/specs/LANGUAGE.md` §2–8,
`ABI.md` §2): lexer, parser, imports, name resolution, constant evaluation, type checking, struct
layout, entry validation, `check`/`emit-ast` and a golden suite. **Frontend only — no IR, no
codegen, no vasm changes, no vrun integration, no spark.**

## Phase / status

- Phase: S3 — **GREEN**. DoD gate 5/5 on the final tree; crate 139 tests; workspace 379 tests.
- Commit: `S3: V-lang frontend + golden diagnostics` (the hash is assigned when git creates it; the
  commit contains this handoff).
- Contracts touched: **none** — `git diff -- docs/specs` is empty; no ADR was needed. `Cpu/`,
  `Language/vasm/`, `Drivers/`, `Tools/vrun/` are untouched (`git diff -- Cpu` empty; the S2
  suite still passes inside the 379).
- Panel: round 1 (R1 APPROVED; R2/Q1/Q2 CHANGES_REQUESTED) → all blocking findings fixed →
  round 2 (R1/R2/Q1/Q2 APPROVED) + a fresh confirmation lane **APPROVED**. Zero unresolved
  blocking findings.

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S3 brief, `LANGUAGE.md` §2–8 and
   `ABI.md` §2; ran the north-star alignment check (S3 serves the "own systems language" pillar; no
   scope drift; the founder-owned NORTH-STAR "Current stage" line is still stale — see next actions).
2. Pinned the shared spine by hand: spans/diagnostics (`diag.rs`, `source.rs`), the token set
   (`token.rs`), the AST (`ast.rs`), semantic types/layout records (`sema/types.rs`), the
   load/parse/check pipeline with an injected `SourceProvider` (`lib.rs`), the canonical dump
   (`dump.rs`) and the CLI (`main.rs`). Wrote the lexer and its 16 unit tests.
3. Delegated the two big disjoint modules to parallel writers: the recursive-descent parser
   (`parser.rs`, 51 unit tests) and semantic analysis (`sema/resolve.rs`, `sema/consts.rs`,
   `sema/check.rs`, 56 tests). Integrated, reviewed and fixed both.
4. Added the fixture corpus and golden harness: `tests/frontend/ok/**` (10 valid programs),
   `ok-kernel/kmain.vl`, `err/**` (39 `.vl`, 37 `.expected`), `ast/{minimal,imports}.ast`, and
   `Language/vlang/tests/frontend.rs` (13 integration tests: clean/error goldens, prefix matching,
   determinism hash, exact layouts/constants, import order/dedupe/depth, the real filesystem
   provider, kernel/halt entry rules, CLI exit codes 0/1/2).
5. Wrote `Language/vlang/README.md` (CLI, pipeline, the recorded interpretations/limits) and
   updated `Language/README.md`.
6. Ran the DoD gate, then the 4-lane panel, fixed every blocking finding (see below), re-ran the
   affected lanes plus a fresh confirmation lane, and re-ran the gate on the final tree.
7. Updated `CHANGELOG.md`, `docs/activeContext.md`, `state/session-state.json` and this handoff;
   committed the session.

## Decisions made (append-only; mirrored into state/session-state.json)

- **Crate boundary.** `vlang` is a `std` library with **no I/O** (zero dependencies,
  `#![forbid(unsafe_code)]`). Roots are passed as `SourceText`; `import` resolution is the injected
  `SourceProvider`. Only `src/main.rs` reads files/canonicalizes paths.
- **Imports.** Depth-first in source order, deduped by canonical key, cycle detection with a
  display-path chain, depth cap 64, one global namespace; duplicates report both locations (note).
- **Types.** Natural-alignment layout, total rounded to the max field alignment; empty structs,
  `*void`, `void` fields, by-value recursive structs, zero-length arrays and size overflow are
  errors. `char` is a `u8` alias; `bool` is not an integer.
- **Conversions.** No implicit conversions; integer literals adapt to the expected type (range
  checked, `i32::MIN` special-cased under unary minus). Casts are integer↔integer and `u32`↔`*T`
  only. Shifts require the same integer type; indexing requires `i32`/`u32`.
- **Mutability.** Root-binding rule: field/element assignment needs a mutable root, except through
  a pointer — `*p = v`, `p[i] = v` and `p[i].field = v` are allowed through a `let` pointer (§5).
  Parameters are immutable bindings; pointee mutation through a pointer parameter is allowed.
- **Grammar readings.** Struct definitions require the EBNF's trailing comma after every field
  (literal §4); struct literals are comma-separated with no trailing comma. Array lengths accept an
  integer literal **or one top-level `const` name** (§5 grants consts in array sizes; the EBNF only
  spells `INT`). Parenthesized assignment targets are rejected (§4 derives no parenthesized
  `lvalue`); field writes through a pointer use `p[0].field`. `sizeof`/`alignof` are grammar-level
  type forms.
- **Builtins.** `syscall(u32,i32,i32,i32,i32)->i32`; `mmio_read8/16/32(u32)`; `mmio_write8/16/32`;
  `unreachable()`; `HALT(i32)`; `sizeof`/`alignof` → `u32`. Reserved names include all primitive
  type names, all builtins, and `_start` (ABI §2 one namespace).
- **Entry.** At most one `#[entry]` (zero allowed); halt mode requires `fn main() -> i32|void`,
  kernel mode `fn kmain() -> void`, with no parameters; `extern` entries are rejected.
  `#[shader]` is accepted and left to S5; unknown/duplicate attributes are errors.
- **Diagnostics.** `path:line:col: error: message` (1-based, byte columns), `  note:` lines for
  secondary locations, sorted by `(file, offset, severity, message)`; goldens assert prefixes.
  `emit-ast` is halt-mode and refuses to dump when errors exist.
- **Determinism.** `BTreeMap`/`Vec` only (no `HashMap`); imports sorted by `(importer, path)`,
  items by name in byte order with a `(name, file)` tiebreak; the dump is hash-compared and pinned
  by two goldens.
- **Panel round 1 fixes.** (R2) lexer escaped a UTF-8 boundary on unknown/`\x` escapes and panicked —
  fixed with `bump_char` (full-char advance) + regression tests; (Q1) the parenthesized-lvalue
  syntax extension was removed by tracking paren starts and rejecting such targets, with the fixture
  moved to `p[0].field`; (Q1) `\"` is now string-only; (Q1/Q2) `Language/README.md` no longer
  advertises `--test exec`/`--test spark` as current; (Q2) recursion test added; (R1)
  duplicate-declaration tables made first-wins and duplicate bodies skipped (no cascade), and
  context-free `-2147483648` fixed.
- **Brief errata recorded.** Task 5's "array literals" cannot exist in the frozen §4 grammar (no
  production); the syntax is rejected and pinned by a golden. The S4a `li via ADDI` erratum still
  stands (vasm emits `LUI`+`ORI`).

## Open risks / known debt

- `emit-ast` runs the halt-mode frontend and prints nothing when there are errors; a kernel-only
  program is `check --rt0=kernel`-only. Recorded in the README.
- The frozen grammar has no array literal and `static` initializers must be constant, so
  `static`/`const` arrays cannot be initialized in v1; arrays are populated through `*[T; N]`
  pointers (a contract consequence, not a frontend bug).
- `err/*.expected` assert diagnostic **prefixes**: prose may be extended, prefixes may not change.
  AST goldens store fixture-relative roots (`minimal.vl`, `imports/main.vl`) by design — do not
  copy CLI paths into them.
- Unknown-escape-before-multibyte diagnostics render the byte as `\\xc3`; stable and panic-free, but
  regenerating that golden requires the same input.
- No wasm32 build was attempted for `vlang`; the crate is `std` with no I/O (unlike `vasm`'s
  `no_std`), so S8 owns the parity check.
- `sema/resolve.rs`'s `struct_spans` is last-wins while the other tables are first-wins; harmless
  (fallback span only; duplicate structs are already errors).
- The reviewer lanes had no shell (as in S1/S2), so their verdicts are static/log-based; the
  orchestrator's raw gate log is the execution evidence.
- A bookkeeping commit `ae8dbe1` ("S2 audit… record S3 frontend WIP") landed mid-session over
  `c3d6649` and committed only CHANGELOG/activeContext/handoff/state; its snapshot described this
  WIP as red. This handoff and the S3 changelog entry supersede it.

## Blockers

- None.

## Next actions (ordered)

1. Start a **fresh** session with the S4a kickoff prompt from `docs/sessions/S4a-backend-core.md`;
   read this handoff first (the vlang API, the goldens and the recorded interpretations are the
   backend's inputs).
2. S4a: IR + code generation to `vasm` assembly, honoring `LUI`+`ORI` for `li`/`la` (brief erratum),
   aggregate parameters by pointer (ABI §2), and the frontend's recorded type/layout rules. Keep
   `cargo test -p vlang` as the frontend regression net.
3. Keep `vlang` host-I/O-free; any new file handling stays in the bin (and later in `vrun`).
4. **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
   founder-owned and must not be edited by agents — update at the next planning pass.

## Uncommitted files

None at close — the closing commit contains: `Cargo.toml`, `Cargo.lock`, `Language/README.md`,
`Language/vlang/**`, `tests/frontend/**`, `CHANGELOG.md`, `docs/activeContext.md`,
`state/session-state.json`, `state/handoff/latest.md`.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 5/5 (3 brief commands + clippy + workspace) | `scripts/gates/task-gate.sh "cargo test -p vlang" "cargo run -q -p vlang -- check tests/frontend/ok/minimal.vl" "cargo run -q -p vlang -- emit-ast tests/frontend/ok/minimal.vl" "cargo clippy -p vlang --all-targets -- -D warnings" "cargo test --workspace"` | `GATE PASSED (5 command(s))`, every step `PASS`, on the final tree (log: `/var/tmp/opencode/s3-gate.log`) |
| Crate suite green | `cargo test -p vlang` | 139 tests: 125 lib + 13 integration + 1 doctest |
| Workspace regression green | `cargo test --workspace` | 379 tests: vcpu 168 + doctest, vasm 36 + doctest, vdev 19 + doctest, vrun 15, vlang 139 (S2 240 + vlang 139) |
| Canonical fixture checks | `cargo run -q -p vlang -- check tests/frontend/ok/minimal.vl` | exit 0, no output |
| `emit-ast` stable | `emit-ast tests/frontend/ok/minimal.vl` twice; golden compare | byte-identical across runs and processes; matches `tests/frontend/ast/minimal.ast` |
| Determinism hash | `cargo test -p vlang --test frontend emit_ast_is_deterministic_and_matches_the_golden` | 1 passed (two fresh analyses, FNV-1a equal, golden equal) |
| Error goldens (prefix, notes) | `cargo test -p vlang --test frontend err_fixtures_match_goldens` | 1 passed; 37 `.expected` files, one line per rendered diagnostic incl. `note:` |
| Valid fixtures clean | `cargo test -p vlang --test frontend ok_fixtures_check_clean` | 1 passed; all 10 `ok/**` roots clean |
| Exact layout | `cargo test -p vlang --test frontend struct_layout_is_exact` | 1 passed: `Inner` size 4/align 2 (offsets 0,2); `Outer` 16/4 (offsets 0,2,8,12) |
| Constant folding | `cargo test -p vlang --test frontend constants_are_folded` | 1 passed: `N=4`, `MASK=16711935`, `PAIR_SIZE=8`, `PAIR_ALIGN=4`, `PTR_ARRAY=16`, `SIGNED=-7` |
| Imports DFS + diamond dedupe | `cargo test -p vlang --test frontend imports_are_deduplicated_and_resolved_depth_first` | 1 passed; order `[main,a,b,c]`, `sources.len()==4` |
| Import depth cap (64) | `cargo test -p vlang --test frontend import_depth_is_capped` | 1 passed; synthetic chain terminates with the depth-limit diagnostic |
| Multi-file dump stable | `cargo test -p vlang --test frontend multi_file_ast_dump_is_stable` | 1 passed; matches `tests/frontend/ast/imports.ast` |
| Real `FsProvider` + CLI exits | `cargo test -p vlang --test frontend cli_check_and_emit_ast_work` | 1 passed: check/emit-ast exit 0 over real paths, cycle exit 1, `--help` 0, usage branches 2 |
| Kernel/halt entry rules | `cargo test -p vlang --test frontend kernel_entry_rules_are_enforced` | 1 passed for both `--rt0` modes (lib + CLI) |
| Lexer UTF-8 panic closed (R2 B1) | `cargo test -p vlang --lib escape_before_a_multibyte_character_never_panics`; manual `check` of `"\é"` | 1 passed; `check` exits 1 with `unknown escape sequence`, not 101 |
| Parenthesized lvalues rejected (Q1 F1) | `cargo test -p vlang --lib parenthesized_assignment_targets_are_rejected` | 1 passed: `(p)=`, `(*p)=` rejected; `*p=`, `p[0]=`, `p[0].field=` accepted |
| `\"` string-only (Q1 F2) | `cargo test -p vlang --lib double_quote_escape_is_string_only` | 1 passed |
| Duplicate declarations do not cascade (R1) | `cargo test -p vlang --lib duplicate_declarations_do_not_cascade` | 1 passed: exactly 2 `duplicate symbol` diagnostics, no follow-ups |
| Strict branches distinguished (R1) | `cargo test -p vlang --lib strict_rule_branches_have_distinguishing_tests` | 1 passed (9 cases: for-bounds, index, `*null`, field-on-int, `~bool`, array overflow, `&1`, non-struct literal, fn-as-value) |
| Recursion allowed (Q2 F2) | `cargo test -p vlang --lib recursion_is_allowed` | 1 passed |
| Clippy clean | `cargo clippy -p vlang --all-targets -- -D warnings` | `Finished`, no warnings |
| `Cpu/` untouched | `git diff -- Cpu` | empty |
| Contracts frozen | `git diff -- docs/specs` | empty |
| Host-I/O boundary | `grep -rn "std::fs\|std::env\|std::process\|std::thread\|std::time" Language/vlang/src` | only `src/main.rs` (bin); the library has none |
| Zero deps / no unsafe / no HashSet | `cargo tree -p vlang`; grep `HashMap\|unsafe` | no dependencies; only `#![forbid(unsafe_code)]`; BTreeMap/Vec throughout |
| Visual evidence | n/a | no GPU/UI/app change in S3 (screenshot gate not triggered) |

## Panel outcome (4 lanes + fresh confirmation, disjoint scopes)

Round 1:

- **R1 (reviewer, parser/type-checker correctness): APPROVED.** No blocking findings. Non-blocking
  notes all addressed: duplicate-declaration signature contamination (first-wins + duplicate bodies
  skipped, regression test), context-free `-2147483648`, and a strict-branch coverage test.
- **R2 (reviewer, spans/determinism/imports): CHANGES_REQUESTED → APPROVED (round 2).**
  Blocking B1: the lexer advanced one raw byte on an unknown/failed escape, so `"\é"` panicked on a
  UTF-8 continuation byte. Fixed with `bump_char` (full-char advance) and two regression tests.
  Non-blocking coverage gaps also closed: real diamond dedupe, import depth cap, the real
  `FsProvider`, multi-file dump golden, and CLI exit-2 branches.
- **Q1 (requirements-reviewer, verbatim scope): CHANGES_REQUESTED → APPROVED (round 2).**
  F1 (blocking-class): parenthesized assignment targets (`(x)=`, `(*p).x=`) were an unrecorded
  grammar extension; removed by tracking paren starts and rejecting them, with the fixture moved to
  the §4-derivable `p[0].field`. F2: `\"` made string-only. F3: the README's false `--test exec`/
  `--test spark` gates corrected. Tasks 1–9 all delivered; no cuts, no codegen, no scope creep.
- **Q2 (requirements-reviewer, acceptance/evidence): CHANGES_REQUESTED → APPROVED (round 2).**
  F1: same README gate fix. F2: recursion test added. Counts corrected (ok 10, err 39 `.vl` / 37
  goldens, 2 AST goldens) and the DoD re-run on the final tree (5/5, 139/379).
- **Fresh confirmation lane: APPROVED.** Independently re-derived blocker closure and tree
  coherence (goldens ↔ fixtures, import/dump ordering, hygiene greps, no absolute paths) and found
  no regression; its nitpicks (README AST list, end-to-end escape diagnostic) were applied, the
  latter as the `err/escape_utf8.vl` golden.

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S4a-backend-core.md` → `Language/vlang/README.md` (the recorded rules and limits are
  the backend's contract) → `Language/vasm/README.md` (the output target).
- `cargo test -p vlang` is the frontend regression net; `tests/frontend/ast/*.ast` and the 37
  `.expected` goldens pin the frontend's observable behaviour — do not regenerate them casually.
- **S4a erratum**: its brief says "`li` via ADDI"; the contract is `LUI`+`ORI` (ISA §9, ADR-0002),
  exactly as vasm implements and tests.
- Do not: change `docs/specs/*` without an ADR, add opcodes/CSRs, pull S5+ work forward, or move
  host I/O into the `vlang` library. `Cpu/` is frozen at S1; `vasm`/`vdev` stay `no_std`.
