# Handoff — S5 — vGPU, command ring, spark VM and the spark target

> Regenerated at the END of the S5 session from `state/handoff/TEMPLATE.md`. This file supersedes
> the S4b handoff; the next session starts at `docs/sessions/S6a-kernel-core.md`.

## Objective (what this session was asked to deliver)

A real device model the machine can drive: MMIO framebuffer + 32-byte command ring (FILL, LINE,
TRI, SPRITE, SHADE, PRESENT), deterministic PNG capture, and the spark fragment VM with a V-lang
shader target. End state: a V-lang program draws a frame on the emulated GPU; the PNG is captured
and visually verified.

## Phase / status

- Phase: S5 — **GREEN**. DoD gate 6/6 on the final tree (log `/var/tmp/opencode/s5-gate.log`);
  workspace 486 passed + 1 ignored, 0 failed; clippy clean; @vision verdict **PASS** on
  `/var/tmp/opencode/shots/s5-gpu-demo.png` (sha256 `a6a405ac…1563`). Panel: see below.
- Commit: `S5: vGPU, command ring, spark VM, spark target` (hash assigned at commit).
- Contracts touched: **none** — `git diff -- docs/specs` is empty; no ADR needed. `Language/vasm`,
  `Drivers/`, `tests/frontend/`, `tests/conformance/`, `tests/exec/` and every golden are untouched.
  `Cpu/` gained **one additive accessor + one test** (`Bus::split_mut`) and no behaviour change —
  see Decisions.

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S5 brief and MEMORY-MAP §1–4,
   LANGUAGE §9, ABI §5; ran the north-star alignment check (S5 serves the "custom GPU with shader
   VM" and "own systems language" pillars; no drift; the founder-owned NORTH-STAR "Current stage"
   is still stale).
2. Added the one vcpu seam the runner needs (`Bus::split_mut`) with a bus test, then wrote the vrun
   side: `Vram`/`Gpu` mapping in the loader, the post-step `SUBMIT` drain through a RAM+VRAM
   `Memory` view, the deterministic PNG encoder, `--frame-out`, and `--target=spark` on
   `vrun lang build`.
3. Delegated two parallel writers: (W1) the new `Gpu/` crate — `Vram`, `Gpu` registers/ring/raster,
   the spark VM, the embedded LUT and 46 tests; (W2) `vlang::spark` — the restricted §9.1 checker,
   the lowering, a stable disassembler and 14 integration tests over 36 fixtures.
4. Wrote `examples/gpu_shader.vl` (a plasma shader) and `examples/gpu_demo.vl`; compiled the shader
   to 39 words and embedded them in the demo through the MMIO spark window, then pinned the chain
   in `Tools/vrun/tests/frames.rs` (compiled words == embedded words, frame determinism, PNG
   structure, spark CLI usage).
5. Ran the brief's 6-command gate, captured the frame, hashed it, and had @vision inspect the PNG.
6. Updated `Gpu/README.md` (W1), the spark section of `Language/vlang/README.md` (W2), the GPU and
   frame sections of `Tools/vrun/README.md`, `CHANGELOG.md`, `docs/activeContext.md`,
   `state/session-state.json` and this handoff; then the 4-lane panel and the closing commit.

## Decisions made (append-only; mirrored into state/session-state.json)

- **Two GPU devices.** `Vram` owns the framebuffer window (`0x0040_0000`, 1,228,800 B); `Gpu` owns
  the control + spark window (one `0x5000` region at `0x0060_0000`). The map's hole
  (`0x0052_C000`–`0x005F_FFFF`) must stay unmapped, so a single FB+hole+regs region was rejected:
  it would silently accept writes into the hole.
- **`Bus::split_mut(base_a, base_b)`.** Additive accessor returning RAM plus two device borrows.
  The runner needs RAM (ring, SPRITE source) *and* the framebuffer (draw target) during one drain,
  which two `&mut` borrows through the bus cannot express. The S1 `Memory` doc anticipated exactly
  this ("devices receive a `&mut dyn Memory` from the runner"); no bus behaviour changed.
- **Synchronous submit.** After the CPU step that wrote `SUBMIT`, the runner drains `TAIL..HEAD`
  before the next instruction retires. Spark work never advances MTIME and costs no CPU steps.
- **Ring policy (documented in `Gpu/README.md`).** Pending is clamped to `RING_SIZE` (executes the
  last published entries); an unreadable record stops the drain with `TAIL` on it and no fault;
  the pending flag is consumed; unaligned `RING_BASE` writes and `RING_SIZE` values that are 0,
  >256 or not a power of two are ignored.
- **Wide spark-DATA writes.** A 16/32-bit store whose first byte is `DATA` writes 2/4 consecutive
  bytes at `ADDR` (the byte write stays canonical; `ADDR` never increments). This is what makes a
  V-lang demo able to load 39 words in 78 stores instead of 156.
- **Raster rules.** TRI normalises winding then applies the frozen top-left rule; SPRITE validates
  and copies the whole source range first (out-of-range = whole-op no-op); SHADE with `LEN == 0` or
  slot > 3 is a no-op; reserved ops 7..=255 complete and are ignored.
- **Spark LUT.** A 1024-entry `i32` const table in `Gpu/src/lut.rs` (generated once as
  `round(sin(i·2π/1024)·65536)`); index = `round(x·1024/411775)` in `i64`, wrapped `& 1023`;
  `cos = sin(idx+256)`. No `f64` in shipped paths, so frames are host-independent.
- **Spark lives beside sema, not inside it.** `vlang::load` is the new parse-only entry point
  (`analyze` = `load` + sema + sort, unchanged); `vlang::spark::compile(&unit)` runs its own
  restricted checker, so the CPU entry rules and type rules never see a shader.
- **Spark dialect pins.** i32/u32 only; literals are 16.16 whole numbers and must fit MOVI
  (−16..=15 in 1/64 steps — the grammar has no float literals, so fractions are divisions); `pack`
  only as the returned expression; locals in `r8`–`r27`; **every assignment statement is rejected**
  (§9.1's allowed list omits assignment; `var` is a declaration only) — revisit with an ADR only if
  S7b's plasma needs mutation.
- **PNG encoder.** Dependency-free and byte-stable in `Tools/vrun/src/png.rs` (RGBA8, filter 0,
  stored-deflate zlib, CRC-32 + Adler-32). `--frame-out` writes at run end (HALT, budget, error) and
  prints the framebuffer's 64-bit FNV-1a for goldens. The brief's "add `png`" is satisfied by
  keeping encoding in `vrun`; determinism (not size) is the reason for stored deflate.
- **Demo embedding.** The GPU can only receive programs through the MMIO window, so
  `examples/gpu_demo.vl` carries the compiled words of `examples/gpu_shader.vl`; `frames.rs` fails
  if they drift and pins the demo frame.
- **Deliberately not done.** `--window` stays a rejected frozen flag (S8); no GPU IRQ/async/vsync,
  blending, textures, 3D or OS integration (S6a/S7a own those).

## Open risks / known debt

- Spark `var` reassignment is rejected in v1 (§9.1); S7b shaders must use fresh `let`s.
- SHADE rasterises through `Memory` byte/word writes (~1.2 M device calls per full-frame shade):
  correct and deterministic but slow — a VRAM-slice fast path is an S9 candidate.
- `vrun run` maps the GPU in every boot; a stray write to `0x0060_0000` now succeeds instead of
  faulting (no existing program touches it).
- Spark `u32` uses the same signed instructions (DIV/MIN/MAX differ above 2^31); documented.
- The demo's word block is pasted compiler output; editing the shader requires regenerating it
  (`frames.rs` catches drift, the shader header documents the recipe).
- PNGs are ~1.23 MB (stored deflate); an S8 exhibit may want a compressed path behind a hash golden.
- The ring clamps overflow instead of faulting; the S7a driver must keep `HEAD − TAIL ≤ RING_SIZE`.
- Reviewer lanes have no shell (unchanged since S1); their verdicts are static/log-based and the
  orchestrator's gate log is the execution evidence.

## Blockers

- None.

## Next actions (ordered)

1. Start a **fresh** session with the S6a kickoff prompt from `docs/sessions/S6a-kernel-core.md`;
   read this handoff first.
2. S6a: kernel core + trap stub (`--rt0=kernel`) — no S6a work was pulled into S5.
3. Parked follow-ups: definition-only reserved rule for runtime symbols (sema), constant-aggregate
   materialisation, word-wise `__memcpy`, CLI success-path tests for `--emit`/`-o`, register
   allocator and a raster fast path (S9).
4. **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
   founder-owned and must not be edited by agents.

## Uncommitted files

None at close — the closing commit contains `Gpu/**`, `Cpu/src/bus.rs`, `Cpu/tests/bus.rs`,
`Language/vlang/src/{lib.rs,spark/**}`, `Language/vlang/tests/spark.rs`, `tests/spark/**`,
`Tools/vrun/{Cargo.toml,README.md,src/{main,lang,loader,runner,png,gpu_mem}.rs,tests/frames.rs}`,
`examples/{gpu_demo,gpu_shader}.vl`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`,
`docs/activeContext.md`, `state/session-state.json`, `state/handoff/latest.md`.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 6/6 | the brief's exact `scripts/gates/task-gate.sh …` block | `GATE PASSED (6 command(s))`, every step `PASS` on the final tree (`/var/tmp/opencode/s5-gate.log`) |
| vgpu suite | `cargo test -p vgpu` | 46 passed, 0 failed (30 device/ring/raster + 13 VM + 3 LUT) |
| spark suite | `cargo test -p vlang --test spark` | 14 passed, 0 failed over 36 fixtures |
| Workspace | `cargo test --workspace` | 486 passed, 0 failed, 1 ignored (the golden updater); log `/var/tmp/opencode/s5-workspace.log` |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished`, no warnings; log `/var/tmp/opencode/s5-clippy.log` |
| Demo builds and runs | gate steps 4–5 | `size=4616`, `steps=1109 fetched=1109 exit=0`, `fnv=0x1f90675b7866005b` |
| Frame is a PNG of the right size | `test -s` + `stat` | 1,229,438 bytes; IHDR 640×480, depth 8, colour type 6 (RGBA) |
| Frame written at run end, including errors (ABI §5) | `vrun run` on a `return 3;` program with `--frame-out /tmp/fail-frame.png` | PNG written (1,229,438 B, FNV `0xf318e0e2f9b92325`), then exit 1 with `halted with status 3` |
| Visual proof | `vrun run … --frame-out /var/tmp/opencode/shots/s5-gpu-demo.png`; sha256 `a6a405aca732fa839844d73fc54ca28bd74eaade0c4cd1790c82d3ed58481563` | **@vision: PASS** — "a plausible GPU-rendered plasma frame with a yellow diagonal line from top-left to bottom-right": 640×480, smooth RGB plasma blobs on a diagonal lattice (4–5 cells each way), a continuous ~1 px yellow/orange line from (0,0) to (639,479), clearly deterministic, no torn rows/stride seams/alpha anomalies |
| Frame determinism + golden | `cargo test -p vrun --test frames` | 4 passed: two runs byte-identical; VRAM FNV == `0x1f90675b7866005b` |
| Shader ↔ demo sync | `the_shader_source_compiles_to_the_words_embedded_in_the_demo` | 1 passed: compiled words (39 / 156 B) == the words embedded in `examples/gpu_demo.vl` |
| MMIO contract | vgpu `status_is_idle_ready`, `read_only_registers_ignore_writes`, `head_is_read_write_tail_is_gpu_owned`, `ring_base_requires_four_byte_alignment`, `ring_size_is_a_validated_power_of_two`, `submit_is_consumed_once_and_idempotent`, `frame_count_increments_per_present`, `byte_and_halfword_register_access_addresses_the_register_word` | all pass |
| Ring wraparound / overflow | `ring_wraparound_executes_only_the_last_ring_size_entries`, `unreadable_record_stops_with_tail_on_its_index`, `zero_ring_size_consumes_submit_without_work` | all pass (RING_SIZE = 4, 6 publishes) |
| Each raster op | `fill_draws_a_clipped_rect`, `line_is_inclusive_bresenham_and_clipped`, `triangle_accepts_both_windings_and_clips`, `triangle_shared_edge_is_covered_exactly_once`, `sprite_copies_color_keyed_and_opaque`, `sprite_skips_key_and_out_of_range_source_is_a_noop`, `shade_runs_a_program_per_pixel_with_registers_and_uniforms`, `shade_clips_the_rect_and_uses_unclipped_w_h`, `shade_len_zero_and_bad_slot_are_noops`, `reserved_ops_complete_without_effect` | all pass |
| Spark op goldens | `vm::tests::{movi_sign_extends_and_shifts, mul_uses_signed_wide_intermediate, div_is_wide_and_zero_safe, pack_rounds_channels_and_sets_alpha, sqrt_is_fixed_point, sin_cos_use_the_fixed_lut, clamp01_and_sat_clamp_to_unit, min_max_abs_floor_frac, add_and_sub_wrap, reserved_opcodes_halt, instruction_budget_is_1024, program_end_is_an_implicit_halt}` + `lut::tests::{anchors_are_exact, every_entry_is_within_one_lsb_of_the_reference, index_wraps_and_rounds}` | all pass |
| Shader compile → pixel golden | vgpu `full_shader_program_produces_an_exact_pixel_vector` + `two_runs_are_byte_identical` + the frames test above | pass (exact 4×1 pixel vector; whole-frame FNV pinned end-to-end) |
| PNG encoder | `cargo test -p vrun` (unit tests in `src/png.rs`) | 6 passed: CRC-32 `0xCBF43926`, Adler-32 `0x091E01DE`, 1×1 and multi-row round-trips through a stored-block inflater, byte stability, 19-block 640×480, size rejection |
| spark CLI surface | `spark_emit_asm_is_a_stable_listing`, `spark_target_usage_errors_exit_two` | pass (`--emit=asm` listing ends in `halt`; missing `-o` exits 2; a non-shader exits 1) |
| `Bus::split_mut` | `cargo test -p vcpu --test bus` | 22 passed incl. `split_mut_hands_out_ram_and_two_devices_in_requested_order` (order, distinctness, unmapped base) |
| Contracts frozen | `git diff -- docs/specs` | empty |
| Untouched crates | `git diff --stat -- Language/vasm Drivers` | empty |
| Cpu change is additive | `git diff --stat -- Cpu` | `Cpu/src/bus.rs +32`, `Cpu/tests/bus.rs +29` (one accessor + one test, no deletions) |
| Host-I/O boundary | `grep -rn "std::fs\|std::env\|std::process\|std::thread\|std::time\|HashMap" Gpu/src Language/vlang/src/spark Language/vlang/src/lib.rs` | no matches |
| Zero new deps outside the plan | `cargo tree -p vgpu --edges normal`; `Cargo.toml` diffs | `vgpu` depends on `vcpu` only; vrun adds `vgpu` (path) and no third-party crate; the PNG encoder is in-tree |

## Panel outcome (5 lanes + a fresh confirmation lane, disjoint scopes)

Round 1 (R1 raster/VM, R2 MMIO/contract/determinism, R3 spark compiler, Q1 verbatim scope,
Q2 acceptance evidence — five lanes, all scopes disjoint):

- **R1 (raster + spark VM): APPROVED.** Hand-traced FILL/LINE/TRI/SPRITE/SHADE against MEMORY-MAP
  §3.1 (both TRI windings, the 16-pixel shared-edge partition, clipping), and every §9.2 opcode
  (MOVI sext, 64-bit MUL/DIV with div-by-zero, SQRT, SIN/COS index, PACK tie 0x8000 → 128, reserved
  = HALT, implicit halt, 1024 budget). Non-blocking notes accepted: the LUT test tolerance stays at
  1 LSB (cross-libm safety; the table itself is exact and anchor-pinned); two duplicate helper
  bodies and one wrapper are cosmetic; `ABS(i32::MIN)` wrapping is the contract (§9.2 "all
  arithmetic wraps"); the worst-case SHADE loop is the spec'd per-pixel budget and is deterministic.
- **R2 (MMIO/ring/determinism/boundaries): APPROVED.** Verified register offsets/widths/aliasing,
  RO/WO rules, RING_BASE/RING_SIZE/PROG_SEL/ADDR/LEN validation, HEAD/TAIL ownership, TAIL==HEAD
  idle, FRAME_COUNT per PRESENT, clamp-to-RING_SIZE overflow, unreadable-record stop, no lost or
  double SUBMIT, no MTIME/tick interaction, no GPU IRQ, no hash/clock/rand/f64 in shipped paths,
  `vgpu` depends only on `vcpu`, `Bus::split_mut` additive and sound. Notes actioned: `Gpu/README.md`
  now states that any non-zero `SUBMIT` submits (contract writes 1, 0 ignored) and no longer says an
  unreadable record "stays pending" (it stays unexecuted; the flag is consumed). Accepted: the wide
  `DATA` write is a documented device rule required by task 7's `mmio_write32` (recorded for the
  next spec version bump); the busy bit is unobservable by construction; `--frame-out` is skipped
  only when `runner::run` itself errors (trace I/O), never for a machine error; a word straddling
  RAM→VRAM cannot occur for a 4-aligned record base (records are 32 B and the boundary is
  4-aligned), so `read32`'s strictness is unreachable in valid usage.
- **R3 (spark compiler): APPROVED.** Re-derived the encoding bit-by-bit, the `basic.vl` golden and
  the register map; traced operand order, temporary lifetimes, typing (no implicit conversions,
  signed-only unary minus), all restriction arms and the CLI. One real (non-blocking) defect found
  and fixed: the "only one function" error flagged `functions[1..]` instead of every non-`shade`
  function, so `[helper, shade]` blamed `shade` — `spark/check.rs` now flags every non-candidate
  function wherever it sits. Its test-strength suggestion was actioned too:
  `division_lowers_to_the_signed_div_opcode` now pins the exact eight-word vector for `a / b`
  (rd/ra/rb) and the `SUB` word for `a - b`; the dead `--rt0` branch in `lang.rs` was removed.
- **Q1 (verbatim scope): APPROVED.** Tasks 1–9 all satisfied, the out-of-scope list respected, no
  S6+ work pulled forward, `docs/specs`/`vasm`/`vdev` untouched, `Cpu/` change limited to the one
  additive accessor, and the handoff claims match the tree. Accepted deviations: `--window` stays a
  usage error (task 6 makes it optional), the in-tree PNG encoder (encoding still lives in `vrun`),
  the wide `DATA` rule (required by task 7), the ring overflow clamp (spec silent), and the additive
  `vlang::load` + spark listing (load-bearing for tasks 5/7/8). Bookkeeping nit fixed (vgpu
  sub-count split in this handoff).
- **Q2 (acceptance evidence + screenshot gate): CHANGES_REQUESTED (round 1) → APPROVED (round 2).** Round 1
  caught a real gap: the gate log predated a post-gate `Gpu/src/lib.rs` edit (the
  `forbid(unsafe_code)`/`missing_docs` attributes), so "final tree" was unproven for that file. All
  findings closed: the exact 6-command block was re-run on the current tree (`/var/tmp/opencode/s5-gate.log`,
  `GATE PASSED (6 command(s))`, same `fnv` and the same PNG sha256 `a6a405ac…1563`, so the vision
  verdict covers the shipped artifact); workspace and clippy runs have log paths now
  (`/var/tmp/opencode/s5-workspace.log`, `/var/tmp/opencode/s5-clippy.log`); the two sha256
  abbreviations were corrected to `…1563`; the vgpu sub-count split was fixed. Q2's independent
  decoding (IHDR, 19 stored blocks, 640/640 diagonal samples, 0 non-opaque alpha pixels, recomputed
  framebuffer FNV == the golden) is additional evidence that the PNG and the verdict are genuine.
- **Fresh confirmation lane (round 2): APPROVED.** Independently re-derived the gate freshness (log
  `22:59:23` postdates every source it covers), the PNG sha256/IHDR, the decoded statistics (0
  non-opaque alpha pixels, 480/480 rows with filter 0, 640/640 diagonal samples hit, recomputed
  framebuffer FNV == the pinned golden), the counts (486 + 1 ignored; vgpu 46, spark 14, frames 4,
  PNG 6, bus 22), and the boundaries (`docs/specs` empty; `Cpu` exactly +32 `split_mut` +29 test,
  0 deletions). Notes actioned: this line, the Q2 round-2 line, the lane-count header, and a clippy
  log that records its own command line.

**Reconciliation.** One blocking finding across five lanes (Q2 F1, evidence freshness), fixed by
re-running the gate on the final tree after every source change; zero blocking findings remain.
Rounds are disjoint: no lane duplicated another's scope; R2's wide-`DATA` question and Q1's accepted
deviation D3 are the same item, resolved as "documented device rule, required by the brief" and
cross-referenced in `Gpu/README.md`.

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S6a-kernel-core.md` → `docs/specs/{OS.md,ABI.md,MEMORY-MAP.md,ISA.md}`.
- The S5 surface is frozen: `Gpu/README.md` pins every device/VM interpretation; change one only
  with an ADR + golden updates.
- `Language/vlang/tests/spark.rs` (36 fixtures) and `Tools/vrun/tests/frames.rs` are the spark/GPU
  regression nets; `cargo test -p vlang --test exec` remains the CPU-language net.
- Do not: change `docs/specs/*` without an ADR, add GPU IRQ/async, pull S6a work forward, or move
  host I/O into `vgpu`/`vlang`.
