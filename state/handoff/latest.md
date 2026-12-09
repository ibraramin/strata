# Handoff — Post-v0.1.0 — GPU console scroll (SPRITE+FILL submit)

> Regenerated at the END of the scroll session from `state/handoff/TEMPLATE.md`. It
> supersedes the status-tests handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`, `b633c00`
> = post-tag docs commit, `bc24638` = stale-OS check, `c00362b` = status-tests). The
> `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Founder pick-one for this burst (fresh session after the status-tests close, tree clean at
`c00362b`): **"Console scroll cost (Recommended)"** — the deferred-hardening item where the
pixel-painted console cost ~5M instructions per scroll and `hexdump /README` measured
~435M steps in this session's baseline harness. Approved plan: replace `fb_shift_up`'s MMIO
pixel loop with one GPU ring submit (SPRITE 640×464 opaque from VRAM + FILL bottom band +
PRESENT) via the existing syscall-13 ring, keep the CPU loop as the pre-`gpu_init` fallback;
contracts frozen; `docs/NORTH-STAR.md` untouched; tag unmoved; close with DoD gate →
panel → handoff/state/CHANGELOG → commit → fresh session.

## Phase / status

- Phase: Post-v0.1.0 console-scroll optimisation — **GREEN**. Canonical fetched dropped
  220,884,459 → 37,880,076 with transcript/framebuffer hashes identical to baseline; S9 DoD
  gate re-ran 7/7 (workspace 534/0/2); fresh screenshots @vision PASS/PASS.
- Commit: hash assigned at commit; subject `Kernel: GPU-submit console scroll (SPRITE+FILL)`.
- Contracts touched: **none** — diff is `OS/kernel/console.vl` + `OS/kernel/gpu.vl` +
  `OS/kernel/README.md` (measured-cost prose), current-status fetched-count corrections in
  `Showcase/README.md`/`README.md`/`docs/DEMO.md`, plus this EOL set
  (`state/session-state.json`, `state/handoff/latest.md`, `docs/activeContext.md`,
  `CHANGELOG.md`). `git diff -- docs/specs docs/NORTH-STAR.md` empty; no dependencies added;
  no tag move. The embedded kernel changed, so `vshow.wasm` is now 296,500 B
  sha256 `00c11a4b98db743d3d39b7ff5a6fa8075c9eff99af2ec1b8d9e068e5a60e3513`
  (was 294,080 B `d1c1d431…`); `Showcase/dist/` remains gitignored.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Founder pick-one = console-scroll GPU submit.** No other deferred-hardening item
  (register allocator, word-wise `__memcpy`, `wait` pid generation, FS hardening,
  non-blocking key poll) or parked-S8 item (parity golden/shared loop) was pulled forward.
- **Design: one submit, CPU fallback.** `gpu_scroll_up` (in `OS/kernel/gpu.vl`, which already
  owns the ring) fills two records in a buffer preallocated by `gpu_init` — SPRITE
  `[4, FB_BASE+src_y*FB_STRIDE, xy(0,0), wh(640,h), 0xFFFFFFFF]` + FILL
  `[1, xy(0,band_y), wh(640,band_h), COLOR_BG]` — and calls the existing
  `gpu_submit(records, 2, 1)` (PRESENT appended). `fb_shift_up(pixel_rows)` falls back to
  `fb_shift_up_cpu` (the old loop verbatim) until `gpu_init` publishes ring + records.
  Overlap is safe: `Gpu::sprite` snapshots the source before writing
  (`Gpu/src/lib.rs:401-453`), and the full-width blit makes dense-packed source stride equal
  the framebuffer stride. **Weakest assumption (accepted, recorded at approval):** SPRITE
  with a VRAM source works end-to-end through both runners' `GpuMemory` views — proven by the
  raw-framebuffer sha comparison below.
- **Round-1 defect caught by the gate, fixed same session:** `fb_shift_up`'s parameter is
  *pixel* rows (the only caller passes `CELL_H`=16); the first implementation multiplied by
  `CELL_H` again, scrolling 256px and wiping half the screen (wasm smoke FAIL, 326 text
  pixels, `/var/tmp/opencode/scroll-gate-fail1.log`). The fixer's first boot-PNG comparison
  missed it because `vtext` repaints after the last scroll — the sensitive proof added was a
  stash-true-baseline raw-framebuffer sha comparison on the canonical script.
- **North-star alignment:** counter 4, last audit 2026-12-09 — no audit due.
  `docs/NORTH-STAR.md` still says "Next phase: S1" (founder-owned; untouched).

## Panel outcome (lighter panel — founder-approved)

- Dispatched in parallel: R1 + R2 (`@reviewer`), Q1 + Q2 (`@requirements-reviewer`).
- **R2 (contract/determinism) — APPROVED.** Op numbers, record layout/packing and opaque-key
  semantics match MEMORY-MAP §3.1 and `Gpu/src/lib.rs`; determinism verified in gate log;
  README numbers all confirmed against logs; no forbidden strings.
- **Q2 (acceptance/evidence) — APPROVED.** Every DoD item mapped to a durable log; its one
  note (boot-smoke figures not in its prompt's log set) was closed at reconciliation — R2
  cited `scroll-baseline-boot.log:69` / `scroll-fixed-boot.log:67` for both numbers.
- **R1 and Q1 — provider error, twice.** Both lanes returned "Free usage limit reached" on
  dispatch and again on a parallel retry (lane-specific quota; R2/Q2 completed normally).
- **Lighter-panel approval:** with ≥1 APPROVE per family (R2, Q2), zero blocking findings,
  gate 7/7 and vision PASS/PASS, the founder explicitly approved closing on the reduced panel;
  reason recorded here and in `state/session-state.json`. R1's correctness focus was partially
  covered by the orchestrator's own reconciliation (diff read, both `GpuMemory` views read,
  native wasmkeys reproduction) — not a substitute lane, stated plainly.

## Open risks / known debt

- **Remaining founder pick-one items (unchanged):** register allocator, word-wise `__memcpy`,
  `wait` pid generation, FS hardening, non-blocking key poll (needs ADR); parked S8:
  native↔wasm parity golden/shared runner loop. Stale-OS, status-tests and scroll items are
  **done** — removed from the parked lists.
- **Accepted residuals:** if the scroll-records heap allocation in `gpu_init` ever fails,
  `gpu_ready()` stays false and every scroll silently uses the CPU fallback (correct, slow);
  the static scroll-records buffer is single-context — a nested scroll during a panic print
  could interleave record writes (wrong pixels only; no crash path). `pixel_rows` 0/≥480 are
  unreachable from the sole caller (`CELL_H`).

## Blockers

- None. Founder-owned nit only: `docs/NORTH-STAR.md` "Current stage" still says S1
  (agents must not edit it).

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; if code work is wanted, founder picks ONE item from the
   remaining lists above (non-blocking key poll needs an ADR first).
2. Demo use: `docs/DEMO.md`; build with `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — this commit contains the whole change; verified with
`git status --porcelain` after committing.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Scroll output pixel-identical (canonical script) | stash true-baseline rebuild + native run `--keys 'help\nls\ncat /README\nexit\n' --frame-out`, then fixed run; raw RGBA sha reconstructed from PNG IDAT | baseline `steps=220,884,489 fetched=220,884,459`, fixed `steps=37,880,104 fetched=37,880,076`; raw framebuffer sha256 **identical** `03b7ea3b6ac0d57df2b9883623216f1f7735ad5a364aacff04034976fdd6b96b` both; PNG file sha also identical `0372bd07…c75667` (`/var/tmp/opencode/scroll-raw-sha.log`, `scroll-truebaseline.log`, `scroll-fixed-wasmkeys.log`) |
| `hexdump /README` cost collapse | same harness, `--keys 'hexdump /README\nexit\n'` before/after | 435,438,137 → 57,987,435 steps, transcripts identical (`scroll-baseline-hexdump.log`, `scroll-fixed-hexdump.log`) |
| Boot-smoke cost collapse | `--keys` = `tests/boot_smoke.keys` content, before/after | 228,949,384 → 57,382,277 steps, PNG byte-identical (`scroll-baseline-boot.log`, `scroll-fixed-boot.log`) |
| Full S9 DoD gate green | `scripts/gates/task-gate.sh` with the exact 7 commands from `docs/sessions/S9-buffer.md` | `GATE PASSED (7 command(s))`, exit 0 (`/var/tmp/opencode/scroll-gate.log`); round-1 FAIL preserved at `/var/tmp/opencode/scroll-gate-fail1.log` |
| Workspace totals + determinism | gate log (`cargo test --workspace`, node smoke ×2) | 534 passed / 0 failed / 2 ignored; smoke transcript `6217341e…daaf`, framebuffer `03b7ea3b…6b96b` (identical to S8 baseline), fetched 37,880,076 both instances; wasm 296,500 B sha256 `00c11a4b…3513` |
| Boot screenshot (visual) | `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/scroll-check-boot.png` + @vision | **PASS** — "canvas shows the V-OS boot lines … ending cleanly at `v-os> _`, with no blank/garbled canvas … or corrupted/striped regions"; sha256 `6ad3ff3f3030ad08cbdbddbe9f360cd400e8062c56d43e4df9c1d2626f157fea` (`/var/tmp/opencode/scroll-screenshot.log`) |
| Plasma screenshot (visual) | `screenshot.py --plasma-out /var/tmp/opencode/shots/scroll-check-web.png` + @vision | **PASS** — "canvas is filled edge-to-edge with a bright green/purple/yellow/blue plasma swirl … `plasma: frame 3 shaded`, with no blank areas or corrupted/striped regions"; sha256 `cb6f8e5fbff3dfcc9751af416dffa8583646c88a765fe5c870db7cc8576cf715` |
| Scope/tag/contract integrity | `git status --porcelain`; `git diff --stat`; `git rev-parse refs/tags/v0.1.0` | only the 3 kernel files + current-status doc corrections + EOL set; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; specs/NORTH-STAR diff empty |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts, edit
  `docs/NORTH-STAR.md`, or pull the remaining deferred/parked lists forward without a
  founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a
  build artifact, never commit it. Demo: `docs/DEMO.md`. Wasm module is now 296,500 B
  (`00c11a4b…`) — update any doc that quotes the old size/hash.
