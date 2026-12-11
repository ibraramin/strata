# Handoff — Post-v0.1.0 — P3 panel residuals landed (caps, exact exports, disk-OOB, compile guard)

> Regenerated at the END of the P3-residuals session from `state/handoff/TEMPLATE.md`.
> It supersedes the alignment-audit handoff as the current entry point; earlier records
> are preserved in `state/session-state.json` decisions and git history (`a648f81` =
> `v0.1.0`, `c1b8809` wait_gen ADR-0004, audit commit `a11e2fe`, then this session's
> commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder re-pick after the 2026-12-11 alignment audit: land the P3 panel residuals —
compile re-entrancy guard, exact export-set assert, disk-OOB Node case, `copy_in`
length cap — unless the founder said K (they did not). Founder GO'd the presented
plan (per-site caps: kernel 512 KiB contract, disk 1 MiB deliberate vshow-only limit
as the named weakest assumption, source 64 KiB existing), then pre-approved
autonomous proceed with the orchestrator's recommendation while asleep.

## Phase / status

- Phase: Post-v0.1.0 — P3 panel residuals — **GREEN** (gate 9/9 final tree; panel below).
- Commit: this session's commit (6 Showcase files + EOL docs/state — see Uncommitted).
- Contracts touched: **none** (ABI/OS stay v1.2 syscalls 0–22, MEMORY-MAP v1,
  NORTH-STAR untouched, tag `a648f81` unmoved, `MAX_STEPS` unchanged).
- Machine pins **unchanged**: fetched 41,165,547 / steps 41,165,580 / transcript
  `6a3463d8…` FNV `0x3c1e22b53ea71c98` / FB FNV `0xf1dcfcf9a8c42be5` / disk 270 sectors
  / 8 files / capture golden PASS. Workspace **573/0/2** (+1 host test).
  Only canonical change: wasm **952,131 B** sha256
  `a4899b2a6a16d341aca5796b89950549bdbcc8f4c6a1ac877494a3f310746e19`
  (was 951,497 B `e733ff58…`; intermediate round-1 build 952,135 B `95b01604…`
  superseded by the closure-pass rebuild).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Caps per site** (`Showcase/vshow/src/lib.rs`): kernel = `vmachine::KERNEL_MAX_PAYLOAD`
  (512 KiB, referenced so it cannot drift from the ABI loader cap); disk = 1 MiB
  deliberate vshow-only input limit (guest contract allows larger disks via the
  native runner; embedded zero-length path uncapped; documented in lib.rs + README);
  source = `MAX_SOURCE_BYTES` passed to `copy_in_capped` behind the existing pre-check.
  `CopyInError::{TooLarge,OutOfBounds}` classification: cap failures get distinct
  "…length {len} exceeds maximum {cap}" diagnostics (-1 / status 7 unchanged);
  zero-length behavior preserved at every site.
- **Guard** (`Showcase/web/app.js`): `compileInFlight` flag (set synchronously,
  cleared in `finally` on every return path) + `compileInstancePromise` dedupe in
  `ensureCompileInstance`; discard path clears both. Single-click behavior unchanged.
- **Exact exports**: both Node smokes pin the sorted 25-name set (22 pinned functions
  + `memory` + `__data_end` + `__heap_base`) with missing/extra diagnostics.
- **Negatives**: disk-OOB (`+16 MiB` ptr — embedded-boot heap allocations grow linear
  memory 1,310,720 → 7,340,032 B, swallowing a near-end ptr; measured), in-bounds
  kernel-cap (512 KiB+1) and disk-cap (1 MiB+1) cases with embedded recovery,
  oversized source (65,537 B → status 7) in compile-smoke.
- **Closure dispositions**: duplicated cap check in `checked_range` +
  `copy_in_capped` kept as documented defense-in-depth (each layer now test-pinned;
  R1 re-run accepted, single-enum refactor remains a suggestion); `compile.rs`
  `TooLarge` arm explicit but unreachable while the pre-check exists.

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 **APPROVED** (suggestions only), R2 **APPROVED**, Q1 **APPROVED**,
  Q2 **APPROVED** (2 evidence minors); vision **PASS** (both panel screenshots).
  Zero blocking.
- **Closure:** explicit `CopyInError` match in `compile.rs`, host classification
  test + derives in `lib.rs`, strengthened site-word diag asserts + header/comment
  fixes in `smoke.mjs`; wasm re-pinned; final-tree gate re-run 9/9.
- **Re-runs + fresh:** R1 **APPROVED** (all items closed/dispositioned; 3 new
  nitpicks recorded below), Q2 **APPROVED** (m1/m2 acceptable conditional on this
  handoff recording the sha256 command/output and the probe path+limitation — both
  done in the Verification table), fresh whole-tree confirmation **APPROVED**,
  vision re-check **PASS** on the regenerated panel. ≥1 APPROVE per family,
  zero unresolved blocking findings.

## Open risks / known debt

- Panel nitpicks (non-blocking, optional tidy-up): `compile.rs` comment cites the
  oversized pre-check by line number (drift-prone); new host classification test
  assumes host `linear_mem_len()==0` (latent under a future wasm32 test run);
  `smoke.mjs` kernel-OOB assert lacks the site word `kernel image`; lib.rs
  `MAX_STEPS` doc comment "~120M canonical smoke" is stale vs pinned 41,165,547
  (pre-existing, not in this diff); `smoke.mjs` disk-OOB growth comment mechanism
  imprecise (heap allocation during the copies, not a boot — margin sound).
- Guard regression coverage: only the uncommitted double-click probe (below);
  a committed `screenshot.py` double-click assertion remains a suggestion.
- Disk 1 MiB cap deliberately rejects contract-valid larger custom disks through
  the wasm API only (founder-GO'd); revisit if a browser custom-disk use appears.
- Doc lag unchanged: NORTH-STAR says S1; `OS.md` enumerates the v0.1.0 seven-file
  image without `/edit`; `OS/README.md` stage table historical. No `LICENSE` in-tree.
- Capture-gate residuals unchanged (diff labels are data-line ordinals; golden modes
  mkdir `titleDir`; trailing-whitespace strip; duplicate dump names would collapse).

## Blockers

- None. Founder action only if desired: edit NORTH-STAR "Current stage" (founder-owned).

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; founder pick only (P3 residuals are closed). K guest
   route stays deprioritised unless re-elevated or a page-side probe is approved;
   recorded nitpicks above are optional tidy-ups. Alignment counter now 2
   (next audit due ≥10, last 2026-12-11).
2. Demo: `docs/DEMO.md`; build `bash OS/build.sh && bash Showcase/build.sh`; gate
   includes `node Showcase/test/capture.mjs --check` (Node + dist only).

## Uncommitted files

None at close — this session's commit contains the 6 Showcase files plus
state/handoff/activeContext/CHANGELOG; verified with `git status --porcelain`
after committing. `Showcase/dist/` remains gitignored (0 tracked files).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full DoD gate 9/9 on final tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash OS/build.sh" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "node Showcase/test/capture.mjs --check" "python3 Showcase/test/screenshot.py" "git diff --check"` | PASS 9/9, exit 0 (`/var/tmp/opencode/p3res-gate2.log`; round-1 `/var/tmp/opencode/p3res-gate.log` also PASS 9/9); workspace 573 passed / 0 failed / 2 ignored |
| Wasm pin = README claim (Showcase/README.md:170) | `sha256sum Showcase/dist/vshow.wasm` + `stat -c '%s' Showcase/dist/vshow.wasm` | `a4899b2a6a16d341aca5796b89950549bdbcc8f4c6a1ac877494a3f310746e19` / `952131` — matches `Showcase/README.md:170` (952,131 B) exactly; dist is gitignored so this row is the durable record (Q2 re-run condition a) |
| Caps reject in-bounds oversize / classify on host | `cargo test -p vshow` (18 passed, 1 ignored) + smoke cap cases in gate2 | Host `copy_in_capped_classifies_cap_before_bounds` ok; Node: kernel `length 524289 exceeds maximum 524288` → -1, disk `length 1048577 exceeds maximum 1048576` → -1, embedded recovery 0 |
| Cap asserts non-vacuous (mutant) | Disable both cap checks in lib.rs, `bash Showcase/build.sh` → `/var/tmp/opencode/p3res-capmutant.log`, then restore + rebuild | Mutant FAIL exactly 3 asserts (kernel-cap diag fell through to loader magic diag; disk-cap status 0 + empty diag); restore byte-identical (lib.rs sha `285aa821…` before closure), rebuild reproduced the then-current wasm sha |
| Exact export set = 25, non-vacuous | Baseline probe `Object.keys(instance.exports).sort()` pre-change (25 names) + `node Showcase/test/smoke.mjs` + mutant (remove `vshow_free` from expected) → `/var/tmp/opencode/p3res-export-mutant.log` | Gate PASS "exact export set — 25 exports" ×3; mutant FAIL exit 1 `extra vshow_free` (2 runs); restored byte-identical |
| Disk-OOB Node case | `node Showcase/test/smoke.mjs` (gate2) | PASS: `vshow_create(0, byteLength+16MiB, 0, 16)` → -1, diag `disk image: pointer/length out of bounds`, embedded create recovers 0 |
| Re-entrancy guard (probe; limitation recorded) | `python3 /var/tmp/opencode/p3res-doubleclick-probe.py` → `/var/tmp/opencode/p3res-doubleclick.log` | Triple-click: exactly 1 `instantiate(Module)`, status `halted (exit 0) · 1192 instructions`, transcript `fib(10)=55`, machine terminal unchanged, no page errors, PROBE PASS. Limitation (Q2 re-run condition b): count==1 is also satisfied by promise dedupe alone, so the probe does not isolate `compileInFlight`; guard correctness rests on inspection + this no-corruption evidence |
| Guest pins unchanged | Gate2 smoke parity asserts + `node Showcase/test/capture.mjs --check` | fetched 41,165,547; transcript sha `6a3463d8…` FNV `0x3c1e22b53ea71c98`; FB FNV `0xf1dcfcf9a8c42be5`; disk 270/8; `[golden] PASS — 26 dumped frame hashes match capture.golden` |
| Visual proof (compile panel) | `python3 Showcase/test/screenshot.py` → `/var/tmp/opencode/shots/p3-compile-panel.png` sha256 `d54f5c315c5ab7d9d833463fce7d1e50c8e99013dda07abefa837b7b2e7fb383` | @vision PASS verbatim: "Success status beside the green Compile & run button: `halted (exit 0) · 1192 instructions`"; "`PROGRAM OUTPUT (UART)` → `fib(10)=55`"; "`DIAGNOSTICS` → `(no diagnostics)`"; "No blank panes containing expected results, error banners, broken layout, overlapping text, or garbled characters." Round-1 capture (sha `b40ae799…`) also vision PASS, incl. `/var/tmp/opencode/shots/p3res-doubleclick.png` sha `8deb22abf8d36cd3edd2d3054d8732de9d39b60809b9e75bf57af694ccf0df1c` |
| Holds honored | `git diff --name-only` (6 Showcase files) + `git diff --stat -- docs/specs Vm OS Language Tools Cpu Gpu Drivers` (empty) + `git rev-parse --short v0.1.0` + `git ls-files Showcase/dist \| wc -l` + `grep "MAX_STEPS: u64"` | tag `a648f81`; specs/other-tree diff empty; dist tracked 0; `MAX_STEPS = 400_000_000` at `lib.rs:66`; HEAD pre-commit `a11e2fe` |
| JSON state valid + counter | `python3 -c json.load(state/session-state.json)` after `/var/tmp/opencode/p3res-update.py` | valid; `sessions_since_alignment_audit=2`, `last_alignment_audit=2026-12-11`; decisions 280 / open_risks 152 / next_actions 57 / artifacts 422 |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (counter 2): P3 residuals closed; K only if
  re-elevated or a page-side probe is approved; nitpicks optional.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.2** — next
  change needs a new ADR + bump), edit `docs/NORTH-STAR.md` (founder-owned),
  commit `Showcase/dist/`, raise `MAX_STEPS`, or claim editor persistence /
  in-V-OS compiling. Do not raise the disk cap silently — it is a founder-GO'd
  deliberate vshow-only limit (1 MiB).
- Canonical values: fetched **41,165,547** (steps 41,165,580); transcript
  `6a3463d8…` / FNV `0x3c1e22b53ea71c98`; FB FNV `0xf1dcfcf9a8c42be5`; disk 270/8;
  wasm **952,131 B** (`a4899b2a…`); workspace **573/0/2**; golden PASS.
- Evidence this session: `/var/tmp/opencode/p3res-gate.log`,
  `/var/tmp/opencode/p3res-gate2.log`, `/var/tmp/opencode/p3res-capmutant.log`,
  `/var/tmp/opencode/p3res-export-mutant.log`,
  `/var/tmp/opencode/p3res-doubleclick-probe.py`,
  `/var/tmp/opencode/p3res-doubleclick.log`,
  `/var/tmp/opencode/shots/p3-compile-panel.png`,
  `/var/tmp/opencode/shots/p3res-doubleclick.png`,
  `/var/tmp/opencode/p3res-update.py`.
