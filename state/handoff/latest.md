# Handoff — S6a — kernel core: traps, console, heap, scheduler

> Regenerated at the END of the S6a session from `state/handoff/TEMPLATE.md`. It supersedes the S5
> handoff; the next session starts at `docs/sessions/S6b-syscalls-shell.md`.

## Objective (what this session was asked to deliver)

Boot a real kernel written in V-lang: `rt0-kernel` entry, trap stub, serial + framebuffer console,
8×16 font, panic, first-fit heap, timer preemption, round-robin scheduler, and two embedded test
apps proving context switches. No syscalls, no shell, no disk/FS.

## Phase / status

- Phase: S6a — **GREEN**. DoD gate 7/7 on the final tree with the brief's commands **verbatim**
  (`/var/tmp/opencode/s6a-gate.log`: `GATE PASSED (7 command(s))`, every step `PASS`, gate exit 0);
  workspace 486 passed + 1 ignored, 0 failed; fresh clippy proof
  (`/var/tmp/opencode/s6a-clippy.log`, exit 0, 6 crates checked); corpus log
  (`/var/tmp/opencode/s6a-corpus.log`, 10/10); kernel run exit 0, deterministic over three runs;
  @vision **PASS** on `/var/tmp/opencode/shots/s6a-boot.png` (sha256 `5bcbcbef…aaefc`, full verdict
  in `/var/tmp/opencode/s6a-vision.txt`). Panel: round 1 + round 2, all four lanes APPROVED and a
  fresh confirmation lane APPROVED (see below).
- Commit: `S6a: kernel core — traps, console, heap, scheduler` (hash assigned at commit).
- Contracts touched: **none** — `git diff -- docs/specs` is empty; no ADR needed. `Cpu/`, `Gpu/`,
  `Language/vasm`, `Drivers/`, `Language/vlang/src` and every frozen golden are untouched. The
  tooling surface is additive: `--rt0=kernel` changes from a usage error to a working mode, and
  `--target=spark` keeps rejecting it (see the panel fixes below).

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S6a brief, OS §2–§5/§7/§10, ABI §1–§4,
   MEMORY-MAP, ISA §6–§9; ran the north-star alignment check (S6a serves the "own OS on the custom
   CPU" pillar; no drift; the founder-owned NORTH-STAR "Current stage" is still stale).
2. Wrote the contract core myself: `Language/runtime/rt0-kernel.s`, `OS/boot/trap.s`, the vrun
   `--rt0=kernel` composition (`include_str!` of the three preludes), and the CLI test. Proved the
   shim independently with a throwaway asm kernel (3 timer IRQs, handler ack, frame restore, exit 0)
   before the kernel existed; that test is now the committed conformance case `trap_frame`.
3. Delegated three parallel writers: the 8×16 font asset (`OS/font/`), the embedded apps +
   `OS/build.sh` + `embedded.vl` generation, and the eight kernel modules (`OS/kernel/`). Each
   reported its own build/run evidence; I integrated and reviewed the code.
4. Fixed one contract deviation found in review: `PCB.slot` now stores the slot **index** (5/7) per
   OS.md §3 / ABI §3 `ps`, not the base address.
5. Built, ran, captured, and verified: gate 7/7, three byte-identical runs (transcript + PNG),
   pixel-decode of the PNG (11 boot lines + 10 switch lines + cursor; no panic-red), @vision PASS,
   docs, CHANGELOG/activeContext/state, the 4-lane panel, its fix round, and the closing commit.

## Decisions made (append-only; the full list is in `state/session-state.json`)

- **Trap frame = 33 words.** `x0..x31` then `mepc`, byte-for-byte OS.md §3's `saved_frame[33]`. The
  stub swaps `sp` with `mscratch` (trap stack top `0x0010_0000`), saves the frame on the trap stack,
  calls `trap_handler(frame) -> *u32`, restores the returned frame and MRETs; null enters an asm
  idle WFI loop. The handler always returns a **PCB** frame (the interrupted process's frame is
  copied into its PCB first), so a switch and a same-process resume share one restore path.
- **Kernel composition.** `vrun lang build --rt0=kernel` = `rt0-kernel.s` + `OS/boot/trap.s` +
  `mem.s` + program, all `include_str!`-embedded (same pattern as the halt runtime), so builds are
  cwd-independent. `rt0-kernel.s` is composed first on purpose: `mtvec == 0` means "no handler"
  (ISA §6), so `trap_entry` must never be at address 0.
- **Interrupt enable.** `timer_init` enables CTRL + `mie` bit 0 but leaves `mstatus.MIE` clear;
  `scheduler_run` re-arms `MTIMECMP = MTIME + 10` and `__enter_frame` sets MPIE, so the first MRET
  enables interrupts with a full first slice and boot is never preempted.
- **Heap.** 8-byte headers `{size_and_magic (0xA5 top byte | 24-bit size incl. header), next}`,
  minimum block 12 B, split only when the remainder fits a minimum block, free inserts in address
  order and coalesces next-then-previous, magic mismatch panics. `mem_init` self-tests split + both
  coalesce directions; the largest possible payload is `HEAP_TOTAL − 8` because of the header.
- **No text grid.** v1 statics cannot be arrays, so VRAM is the console's source of truth: cells are
  repainted from the font, scrolling shifts 480 pixel rows up by 16, the cursor is a 1 px underline
  whose erase blanks the glyph's last row (only `_` visibly affected — documented, not hidden).
- **PCB slots.** `slot` is the index (demo 5, ticker 7), base `0x0010_0000 + slot·64 KiB`; pids 1/2.
  `WAITING`/`ZOMBIE`/sleep/yield/exit are defined but unused until S6b.
- **Embedded images.** `OS/build.sh` builds the apps at their slot bases and generates
  `OS/build/gen/embedded.vl`: one payload string literal + entry/size consts per app, little-endian
  header parsed with `od -tu1` + awk (`od -tu4` is host-endian and deliberately not used), escape
  count validated against `image_size`, and the ABI §1 app cap (48 KiB − 24) enforced.
- **Preemption evidence.** The first 10 switches are logged as `switch <old> -> <new>` from the IRQ
  handler — visible in both the transcript and the screenshot. The app lines are transcript-only
  until S6b's fd-1 mirror (apps write UART MMIO directly in S6a).
- **The brief's "cause table" is a one-cause dispatch.** S6a has exactly one handled cause (timer
  IRQ 0); everything else panics per OS §11. The table form arrives with S6b's syscall causes.
- **Panel fixes (deliberate, after review).** `--target=spark` rejects `--rt0=kernel` again (usage
  error, tested) — S6a's global acceptance had silently widened the spark surface; `OS/build.sh`
  enforces the app payload cap; the `trap_frame` conformance case now also pins `sp`/`s0`/`t3`
  round-trips through the frame; the font docs no longer claim S6a apps share the fb console.
- **Deliberately not done.** No syscalls, shell, keyboard device/`--keys`, disk/FS/GPU drivers, no
  `exit` (demo ends with `HALT(0)`), panic not scripted (S6b `crash` owns that), no changes to
  frozen contracts.

## Open risks / known debt

- No nested-trap guard: a fault inside `trap_handler` overwrites the trap-stack frame and panics; it
  cannot resume a corrupted process (documented in `OS/kernel/README.md` and `trap.s`).
- The boot screen fill is ~30M of the 55.4M-step run (~100 instructions per pixel under spill-all
  codegen): budget-safe, but a GPU FILL path (S7a) or a word-loop fast path (S9) is the fix.
- Switch logging inside the IRQ costs ~180k instructions per line and shortens the first 10 slices
  (capped at 10 deliberately); move it behind a debug flag if S6b/S7 timing gets sensitive.
- The console cursor erase blanks the bottom glyph row under it (only `_` visibly) — documented.
- Apps print via UART MMIO directly until S6b's syscalls; the fb screenshot therefore shows the
  kernel log + switches, not app output (the transcript has both).
- Kernel-side app-header validation is build-time only (`OS/build.sh`: magic/version/entry/size/cap);
  spawn-time validation per OS.md §3 arrives with the FS loader (S7a).
- `vrun` embeds `OS/boot/trap.s` via `include_str!` (deliberate, cwd-independent); revisit if a
  kernel ever ships a custom stub.
- Reviewer lanes have no shell (unchanged since S1): their verdicts are static/log-based and the
  orchestrator's gate/clippy/corpus logs + the committed conformance case are the execution evidence.
- The `trap_frame` case's `t3`/`t4` check uses one marker for both registers, so a stub that omitted
  *both* `t3`/`t4` restores would still pass that pair (`s0` is genuinely checked via `sp == s0`, and
  the other registers/offsets are covered); distinct clobber values would make it airtight — a test
  hardening candidate for S6b/S9. The nested-trap description in the durable state was also recorded
  with the corrected wording (a second trap swaps onto the interrupted process's stack, not the
  trap-stack frame).

## Blockers

- None.
- **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
  founder-owned and must not be edited by agents.

## Next actions (ordered)

1. Start a **fresh** session with the S6b kickoff prompt from `docs/sessions/S6b-syscalls-shell.md`;
   read this handoff first.
2. S6b: ECALL trampoline (advance `mepc` by 4), fd 1/2 console mirror, alloc/free syscalls on the
   S6a heap, yield/sleep, ps/meminfo, shell pid 1, embedded `crash` app, `--keys` input device;
   remove the direct-UART and `HALT(0)` deviations.
3. Parked follow-ups: switch-log gating, boot-screen fast path, word-wise `__memcpy`, sema reserved
   rule for runtime symbols, constant-aggregate materialisation, CLI success-path tests for
   `--emit`/`-o`, register allocator and raster fast path (S9).

## Uncommitted files

None at close — the closing commit contains `Language/runtime/{rt0-kernel.s,README.md}`,
`OS/{README.md,build.sh,boot/**,kernel/**,apps/**,font/**}`, `Tools/vrun/{README.md,src/lang.rs,tests/{cli,frames}.rs}`,
`tests/conformance/trap_frame.{s,out,exit}`, `CHANGELOG.md`, `docs/activeContext.md`,
`state/session-state.json`, `state/handoff/latest.md`. `OS/build/gen/embedded.vl` and `build/**` are
generated and gitignored.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 7/7, brief's commands verbatim | the brief's exact `scripts/gates/task-gate.sh …` block (no extra flags) | `GATE PASSED (7 command(s))`, every step `PASS`, gate exit 0 (`/var/tmp/opencode/s6a-gate.log`) |
| Kernel builds | step 2 of the gate (`bash OS/build.sh`) | `wrote build/kernel.vbin (entry=0x00000000 load=0x00000000 size=23952 stack_top=0x000f0000)`; apps 1184/1140 B at `0x150000`/`0x170000`; `build.sh` also enforces the ABI §1 app cap |
| Kernel boots, apps interleave, clean exit | step 3 of the gate (`vrun run … --max-instr 200000000 …`) | `steps=55452996 fetched=55452952 exit=0`; no `PANIC` |
| Both app names present | gate steps 4–5 (`grep -Eq 'demo [0-9]+'`, `'tick [0-9]+'`) | both `PASS`; transcript has `demo 0..2`, `tick 0..5` |
| Interleaving = preemption proof | transcript excerpt | `demo 0` → `switch 1 -> 2` → `tick 0` → `switch 2 -> 1` … → `tick 1` → `demo 1` → `tick 2` → `tick 3` → `demo 2` → `tick 4` → `tick 5` (10 switch lines total, then normal slices) |
| Heap first-fit/split/coalesce | transcript (self-test in `mem_init`) | `heap: 393216 bytes` / `heap ok: first-fit, split, coalesce` (the largest-payload re-alloc proves both coalesce directions) |
| Trap stub roundtrip + register preservation | `cargo run -q -p vrun -- test` (`/var/tmp/opencode/s6a-corpus.log`) | `PASS trap_frame (1500106 steps, 1500103 instructions)`; 3 timer IRQs, mscratch swap, frame restore; the asm handler deliberately clobbers `s0`/`t3`/`t4` with `0x0BADF00D`, so the process's `sp == s0` / `t3 == t4` checks fail unless the stub restores them from the frame; exit 0; corpus `10 passed, 0 failed` |
| Screenshot written at run end (ABI §5) | gate step 6 (`test -s`) + `sha256sum` | 1,229,438 B, PNG IHDR 640×480 depth 8 colour type 6 (decoded with a zlib/struct script) |
| Visual proof | `sha256sum …/s6a-boot.png`; @vision on that path (full text `/var/tmp/opencode/s6a-vision.txt`) | sha256 `5bcbcbef0cc8ae0f6467213f88f8beb7e3bf123e444d7df6eadccde2ac4aaefc`; **@vision: PASS** — “PASS - it is a legible, correctly-oriented V-OS boot console screenshot showing the expected S6a boot log (header, uart/fb/console line, trap/heap/timer/kbd/sched lines, both pid launch lines, `launch`, and the `switch 1 -> 2` / `switch 2 -> 1` scheduler interleaving) in white 8x16 bitmap text on a near-black background with a cursor underline and zero red or corruption.” (its transcription over-counts the alternation; the pixel decode shows 10 switch lines) |
| PNG pixel decode (independent) | zlib decode of the stored-deflate PNG (filter 0), cross-checked by the Q2 lane's canvas decode | 22 touched 16-px **row bands** (rows 0–20 text = 11 boot lines + 10 switch lines, row 21 cursor underline), 14,506 ink pixels, exactly two colours (background `#101018`, white), **zero** panic-red pixels; no torn rows/stride seams. No prompt and no app output in the frame: the shell is S6b and S6a apps are UART-only |
| Determinism | three `vrun run` invocations of the final image (`boot.txt`, `boot-a/b.txt`, `frame-a/b.png`) | `cmp` byte-identical for transcript and PNG across all three; FNV `0x870fcdde5dbeece5`, same sha256 |
| Workspace | gate step 7 (`cargo test --workspace`) | 486 passed, 0 failed, 1 ignored (27 binaries/doc-test groups) |
| Clippy (fresh) | `cargo clippy --workspace --all-targets -- -D warnings` with an isolated `CARGO_TARGET_DIR` and the command echoed into the log | exit 0, 6 crates `Checking`, `Finished`; no warnings (`/var/tmp/opencode/s6a-clippy.log`) |
| Kernel path is real, not faked | `cargo test -p vrun --test cli` (`lang_build_kernel_runtime_builds_the_entry_and_trap_preludes`) | listing contains `_start`, `trap_entry`, `__set_mscratch`, `__get_mcause`, `__enter_frame`, `__enter_idle`, `kmain`; header entry/load 0, image_size == payload, stack top `0x000F_0000` |
| Spark still rejects the kernel runtime | `vrun lang build … --target=spark --rt0=kernel …`; `cargo test -p vrun --test frames` | exit 2, “`--rt0` does not apply to `--target=spark` (a shader has no runtime)”; frames suite 4/4 |
| Contracts frozen | `git diff -- docs/specs`; `git diff --stat -- Cpu Gpu Language/vasm Drivers Language/vlang/src` | both empty |
| No new dependencies | `git diff -- Cargo.toml Cargo.lock` | empty |
| Host-I/O boundary | kernel/font/apps are V-lang (MMIO only); `vrun` owns every file read/write | `git diff -- Language/vlang/src` empty; the generated asset compiles through the existing pipeline |

## Panel outcome (4 lanes, disjoint scopes) — round 1 and fixes; round 2 below

Round 1: **R1 trap/scheduler/memory — APPROVED.** Hand-trace of the 33-word frame, mscratch
discipline on all exit paths, MRET/MIE, the timer ack/carry, the one-cause dispatch, RR arithmetic,
PCB layout, heap split/coalesce/self-test and the OS §2 init order; only non-blocking notes (the
conformance case did not exercise `sp`/register round-trips — now fixed — and a theoretical
LO→HI MTIME tear). **R2 shims/ABI/determinism — CHANGES_REQUESTED (1 blocking):** `--target=spark`
silently accepted `--rt0=kernel` after S6a made the flag globally valid, contradicting the
documented usage error; fixed by rejecting it in `lang.rs` with a frames test, plus stale-README,
app-cap, test-assertion and font-comment fixes. **Q1 stage scope — BLOCKED on the not-yet-made
commit (the EOL ritual commits after the panel) and one false README claim** (“every app shares the
font” — S6a apps print UART only); the READMEs are fixed; the commit is the final ritual step.
**Q2 DoD/evidence — CHANGES_REQUESTED, zero blocking:** the gate command had an extra `-q` vs the
brief, the clippy log was a freshness no-op, the corpus run and the vision verdict had no stored
artifacts, plus a stray `.playwright-mcp/`; all fixed (verbatim gate re-run, isolated-target clippy
log, corpus log, `/var/tmp/opencode/s6a-vision.txt`, stray dir removed).

Round 2: **all APPROVED — zero blocking findings remain.** **R2 — APPROVED** (round-1 blocking
closed: `--target=spark --rt0=kernel` exits 2 with the documented message, pinned in `frames.rs`;
the cap guard, test assertions, README and font-comment fixes verified; the caller's
`--rt0=kernel --base ≠ 0` decision accepted against ABI §1/§5). **Q1 — APPROVED** (B1 closed by the
documented EOL order — this review unblocks the closing commit; M1/M2/m1/m2 and the wording nits
closed). **Q2 — APPROVED** (F1–F4/F6 closed; verbatim gate command, command-logged full clippy,
stored corpus log and vision text, pixel-level PNG re-decode, mtime freshness all verified; N1–N3
wording notes folded into this handoff). **Fresh confirmation lane — APPROVED** on the whole tree
(it traced a full switch, the boot→first-process handoff, the idle contract, the PCB/heap
interaction and the address map) with one substantive suggestion: the handler did not clobber the
registers the conformance case asserts, so a stub that *omitted* saving them would pass — fixed by
having the asm handler overwrite `s0`/`t3`/`t4` with `0x0BADF00D`, plus the nested-trap wording
correction (a second trap swaps onto the interrupted process's stack, not the trap-stack frame).
After that final delta (test + comments/docs only) the exact 7-command gate was re-run on the final
tree: 7/7 PASS, same steps/FNV/sha, workspace 486/0/1, full six-crate clippy log, corpus 10/10.

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S6b-syscalls-shell.md` → `docs/specs/{OS.md,ABI.md,MEMORY-MAP.md,ISA.md}`.
- The S6a surfaces are pinned: `OS/boot/trap.s` (frame = OS §3 `saved_frame[33]`, null = idle),
  `OS/kernel/README.md` (module map, heap header, console policy), and
  `tests/conformance/trap_frame.s` (do not change the frame layout without rebuilding the
  conformance case and the kernel together).
- `vrun lang build --rt0=kernel` composes the three preludes automatically; every kernel image must
  define `trap_handler(frame: *u32) -> *u32`. `--target=spark` rejects `--rt0=kernel`.
- Do not: change `docs/specs/*` without an ADR, add syscalls/shell/keys/disk/GPU work to S6a
  documentation as if present, or move host I/O into the V-lang kernel.
