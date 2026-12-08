# Handoff — S6b — syscalls + shell: interactive V-OS

> Regenerated at the END of the S6b session from `state/handoff/TEMPLATE.md`. It supersedes the S6a
> handoff; the next session starts at `docs/sessions/S7a-disk-fs-gpu-driver.md`.

## Objective (what this session was asked to deliver)

Make the kernel interactive (brief: `docs/sessions/S6b-syscalls-shell.md`): the frozen syscall
table 0–19 with staged FS/GPU behaviour, an `ECALL` trap path that advances `mepc` by 4, an
embedded spawn table (`demo`, `crash`) with loader-grade header validation, the keyboard device +
`vrun --keys`, a pid-1 shell (help/ps/clear/time/echo/mem/run/exit), `libv`, fd 1/fd 2 mirroring,
and the real panic path exercised by `run crash` → exit 1 with `PANIC:`. End state: a scripted
boot reaches `v-os>`, runs the demo, prints `ps`, exits 0; the crash run panics and exits 1.

## Phase / status

- Phase: S6b — **GREEN**. DoD gate 10/10 with the brief's commands
  (`/var/tmp/opencode/s6b-gate.log`: `GATE PASSED (10 command(s))`, every step `PASS`, exit 0 — see
  the quoting note in the verification table); workspace 506 passed, 0 failed, 1 ignored (the new `smoke` test included); fresh
  clippy proof (`/var/tmp/opencode/s6b-clippy.log`, exit 0, six crates); corpus 11/11
  (`/var/tmp/opencode/s6b-corpus.log`, new `keyboard` case); boot run `steps=87473418 exit=0`;
  panic run `steps=23905035 exit=1` with `PANIC: trap cause=3`; both frames byte-identical over
  three runs with a sha256/cmp log; @vision **PASS** on both PNGs. Panel: four lanes round 1 (one
  blocking `ps` offset defect, caught independently by R1 and R2, plus one MAJOR join/parent defect
  from R1), all fixed and mutation-verified; round 2 verdicts recorded below.
- Commit: `S6b: syscalls + shell` (hash assigned at commit) + `S6b: record the final panel
  residuals` if round 2 leaves notes.
- Contracts touched: **none** — `git diff -- docs/specs` is empty; no ADR needed. `Cpu/`, `Gpu/`,
  `Language/vasm`, `Language/vlang/src`, `Drivers/src/{uart,timer}.rs` and every frozen golden are
  untouched; `Cargo.toml`/`Cargo.lock` are unchanged (no new dependencies). The additive surfaces
  are `vdev::Keyboard`, `vrun --keys` (a frozen flag that is now implemented), the optional corpus
  `.keys` companion, and the syscall/keyboard stages of the OS.

## What this session actually did

1. Read `AGENTS.md`, `state/`, `docs/activeContext.md`, the S6a handoff, the S6b brief, ABI §3/§5,
   OS §2–§5/§7/§8/§10, MEMORY-MAP §7, ISA §6–§7; ran the north-star alignment check (S6b serves the
   "own OS on the custom CPU" pillar; no drift; the founder-owned NORTH-STAR stage line is stale).
2. Wrote the contract-dense core directly (one writer, no delegation needed): `vdev::Keyboard` +
   loader mapping + `--keys` parsing/corpus wiring; the kernel side (`syscall.vl`, `trap.vl`,
   `sched.vl`, `kbd.vl`, console fd 2, `meminfo`); the app side (`libv.vl`, `shell.vl`, `demo.vl`,
   `crash.vl`, `build.sh`); then docs.
3. Iterated on real runs: fixed the misaligned embedded-image header read (byte loads), removed the
   S6a switch log, and rebuilt the console blits (address accumulators + two-word scroll) after the
   first smoke hit 190 M steps of the 200 M gate budget.
4. Panel round 1 found two real defects (see below): `ps` wrote `slot`/`exit_code` at bytes 16/20
   instead of 24/28 (invisible because the shell read the same wrong offsets), and the boot demo
   was parented to the kernel so `run demo`'s join returned `-ECHILD`. Both fixed, plus the
   non-blocking notes; the `ps` fix now has a non-vacuous runtime guard (mutation-verified).
5. Captured both screenshots, three-run determinism for each (with a sha256/cmp log), @vision on
   each, the 10-command gate, the workspace suite, clippy, the corpus, then the panel and the
   closing commit.

## Decisions made (append-only; the full list is in `state/session-state.json`)

- **Syscall mechanics.** `ECALL` leaves `mepc` on the `ecall` (ISA §6); a completed syscall writes
  `frame[4]` (a0) and advances `frame[32]` by 4. Blocking syscalls `read_key`/`wait` keep `mepc` on
  the ECALL and the process **re-executes** the syscall when it wakes (arguments are intact in the
  frame), so "block until ready" is one rule instead of a resume path. `sleep` is the exception: it
  completes eagerly (`a0 = 0`, `mepc += 4`) and stores a deadline, because re-executing it would
  restart the sleep forever.
- **Wait state lives beside the PCB, not inside it.** OS §3's PCB layout is frozen and has no wait
  kind or wake tick, so `sched` allocates two 8-entry heap arrays (`WAIT_KIND`, `WAKE_AT`) parallel
  to the table. Wake rules: keyboard IRQ → `WAIT_KEY`, any exit → `WAIT_CHILD`, timer IRQ →
  `WAIT_SLEEP` where `now >= deadline` (wrap-safe `(now - deadline) < 0x8000_0000`).
- **`exit`/`wait`/reap.** `exit` marks the PCB ZOMBIE with the status, clears the slot (a zombie no
  longer occupies it, so `spawn` may reuse it — OS §3 "exit frees non-shell slots"), wakes
  `WAIT_CHILD` and never resumes the caller. `wait(pid)` reaps only a ZOMBIE whose `parent` is the
  caller (else `-ECHILD`); while the child runs it blocks and retries. `PROC_COUNT`/`sched_proc_count`
  were removed (dead bookkeeping that drifted on unreaped zombies; `ps` derives everything from the
  table).
- **Spawn table = three embedded images, validated at run time.** `OS/build.sh` embeds each app's
  **complete `.vbin`** (24-byte header + payload), so `spawn_path_from` checks magic/version,
  `load_addr` equals a slot base, entry 4-byte aligned and inside the image, the ABI §1 cap, **and
  OS §3's fixed `stack_top == base + 64 KiB`** (a wrong `sp` would corrupt the kernel on the first
  push). Embedded images sit in a string literal, so the header is read with byte loads
  (`load_u32`); a word load faults on the odd address (cause 4) — that was a real bug found by the
  first boot. App buffers are written with `store_u32` for the same reason (a misaligned `ps`/
  `meminfo` buffer is honoured, not a kernel panic).
- **Boot spawns: shell pid 1, demo pid 2, both parented on the shell's behalf.** The shell must be
  pid 1 (OS §3). The demo is pre-spawned because the brief's evidence requires `ps` to show both
  `shell` and `demo`, and a demo spawned only by `run demo` would already be reaped when `ps` runs.
  Its parent is the shell (not the kernel), so `run demo` **joins** a live instance and the shell
  **reaps a stale ZOMBIE of the app before spawning** — the canonical smoke's second demo reuses
  pid 2 and leaves no orphan row.
- **`ticker` removed.** Its S6a role (proving preemption) is subsumed by shell pid 1 + demo pid 2,
  and OS §3 lists slot 7 free after the embedded apps. `OS/apps/lib.vl` (direct UART MMIO) is
  deleted with it; `apps/libv.vl` is the only app runtime and apps never touch MMIO.
- **The S6a first-10-switch log was removed.** It cost ~180 k instructions per line inside the
  timer IRQ and its purpose (visible preemption) is now the shell transcript. Parked follow-up
  closed.
- **Console performance is part of the contract budget.** `fb_fill`/`fb_shift_up` use address
  accumulators (the scroll copies two words per iteration) and `console_draw_cell` computes one row
  base per glyph row. The first smoke exhausted 200 M steps (~13 M per scroll × up to a dozen
  scrolls); the final one takes ~87 M. The shell's `help` is deliberately three compact lines.
- **`ps` self-check.** The shell fills its buffer with `0xEE`, calls syscall 15, and verifies that
  every record covers all 32 bytes with a NUL-padded `name[16]` at 8..24 and a `slot` word (0..7) at
  24 — printing `ps: layout ok` / `ps: layout BAD`. Mutation-verified by moving `slot` back to
  offset 16 (`/var/tmp/opencode/s6b-evidence/mutation-ps.txt` shows `ps: layout BAD` and slot
  `4008636142`, i.e. `0xEEEEEEEE`).
- **fd 2 evidence is in the screenshot, not the transcript.** The demo writes one banner to fd 2;
  it appears in the boot PNG and is absent from `--transcript`, which is exactly OS §7's fd-1/fd-2
  split. (The panic frame wipes the console by design, so the banner is *not* in the panic PNG.)
- **Unknown syscall numbers return `-EINVAL`** instead of panicking: a legal app action should not
  take the machine down (OS §11 reserves panic for kernel faults).

## Open risks / known debt

- The console is still pixel-painted: ~4–5 M instructions per scroll, dominant in any long
  transcript. S7a's GPU fill or an S9 text-grid/bulk-copy path is the fix.
- `read_key` blocking is implemented and unit-evidenced at the device level, but a single scripted
  preload drains once: the gate never blocks inside `read_key`. A run with no `--keys` idles
  (WAITING shell → idle `WFI` → armed timer) until the step budget ends it with exit 1
  (`/var/tmp/opencode/s6b-evidence/noexit.txt`: 120 M budget, exit 1).
- `wait` authorises by parent **pid** only; a pid reused after a reap could theoretically let an
  unrelated process collect a stale child's status. Unreachable in S6b (only the shell spawns and it
  never exits); S7a should add a generation counter when apps can spawn.
- `spawn_path_from` copies the image before `sched_spawn` can still return `-ENOSPC`. Harmless (the
  slot was proven non-busy, so nothing live owns it), but a partial image can be left in a free
  slot.
- `sleep` durations ≥ 2³¹ ticks satisfy the wrap-safe compare immediately; no v1 app does that.
- The shell allocates its four buffers and never frees them (it lives until `HALT`); `mem` proves
  one alloc/free round-trip restores the accounting exactly.
- `put_i32` cannot render `i32::MIN` (prints the magnitude as unsigned); statuses are small.
- `--keys` is a byte queue: a multi-byte UTF-8 sequence arrives as separate bytes (documented in
  `Tools/vrun/src/keys.rs`).
- The boot screenshot's top boot lines scrolled off the 30-row console (the transcript has all 33
  lines); the frame shows the shell session, which is the S6b deliverable.
- Reviewer/requirements lanes have no shell (unchanged since S1): their verdicts are static, and the
  orchestrator's gate/clippy/corpus logs plus the committed conformance cases are the execution
  evidence.

## Blockers

- None.
- **Founder action:** `docs/NORTH-STAR.md` §"Current stage" still says "Next phase: S1"; it is
  founder-owned and must not be edited by agents.
- **Next session:** the periodic alignment audit is due (`sessions_since_alignment_audit` reached
  10) — compare S7a/S7b/S8 plans against `docs/NORTH-STAR.md` at session start, propose retire/
  re-prioritise, then reset the counter.

## Next actions (ordered)

1. Start a **fresh** session with the S7a kickoff prompt from
   `docs/sessions/S7a-disk-fs-gpu-driver.md`; read this handoff first; run the alignment audit.
2. S7a: `disk_init`/`fs_init` (VBFS), `open`/`read`/`close`/`readdir` against the real FS, the GPU
   driver ring (`gpu_submit`/`gpu_upload_shader`), shell `ls`/`cat`/`hexdump`, and the FS-based
   `spawn` that replaces the embedded table (removing `/shell`'s embedded image and the boot
   demo/crash).
3. Parked follow-ups: console scroll cost (GPU fill/blit or a text-grid fast path); `wait` pid
   generation; `__memcpy` word path; register allocator (S9); sema reserved rule for runtime
   symbols; constant-aggregate materialisation; CLI success-path tests for `--emit`/`-o`.

## Uncommitted files

None at close — the closing commit contains the whole S6b change set (`git show --stat`).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| DoD gate, 10/10 | the brief's exact `scripts/gates/task-gate.sh …` block (`/var/tmp/opencode/s6b-gate-cmd.sh`) | `GATE PASSED (10 command(s))`, every step `PASS`, gate exit 0 (`/var/tmp/opencode/s6b-gate.log`). **Quoting note:** the brief's step 6 is `bash -c '…; test $? -eq 1'` inside a double-quoted argument, so the outer shell expands `$?` to the *previous* command's status before the gate sees it (`test 0 -eq 1`). The literal form was run and fails exactly there (`/var/tmp/opencode/s6b-gate-literal-fails.log`: `FAIL`, `test 0 -eq 1`, `GATE FAILED (1 command(s))`); the run script carries the one-character `\$?` fix, after which step 6 receives `test $? -eq 1` and passes on a real exit 1. |
| Kernel builds | gate step 2 (`bash OS/build.sh`) | `wrote build/kernel.vbin (entry=0x00000000 load=0x00000000 size=74059 stack_top=0x000f0000)`; apps shell / demo / crash payloads at `0x100000`/`0x150000`/`0x160000`, each ≤ the ABI §1 cap; embedded blobs are header + payload (`image=payload+24`) |
| Scripted boot reaches the shell, runs the demo, exits 0 | gate step 3 | `steps=87473418 fetched=87473401 exit=0`; transcript: `v-os> help` … `v-os> ps` … `ps: layout ok` … `v-os> run demo` … `demo 2 0..2` … `exit 0` … `v-os> exit` / `goodbye` |
| Prompt present | gate step 4 (`grep -q 'v-os>'`) | `PASS`; transcript has `v-os> ` before every command |
| Demo output present | gate step 5 (`grep -q 'demo'`) | `PASS`; `demo 2 0..2` (boot instance) and `demo 2 0..2` again (the reaped-and-reused pid) |
| `ps` shows `shell` and `demo` | transcript (`/var/tmp/opencode/s6b/boot.txt`) | `pid state slot exit name` / `1 running 0 0 shell` / `2 ready 5 0 demo` / `ps: layout ok` |
| `ps` record is ABI §3-shaped | `ps: layout ok` guard + mutation test | sentinel-filled buffer proves all 32 bytes written, name NUL-padded at 8..24, slot at 24; with `slot` moved to byte 16 the same run prints `ps: layout BAD` and slot `4008636142` (`0xEEEEEEEE`) — `/var/tmp/opencode/s6b-evidence/{ps-ok,mutation-ps}.txt` |
| Crash → real panic, exit 1 | gate step 6 | `steps=23905035 fetched=23905032 exit=1`; `vrun: halted with status 1 … at pc 0x000033cc`; the panic is `HALT(1)` from `panic_trap`, not a budget kill (budget 50 M) |
| `PANIC:` in transcript | gate step 7 | `PANIC: trap` / `cause=3 mtval=0x0 pc=0x160164` (EBREAK in the crash app at slot 6) |
| Frames written | gate steps 8–9 (`test -s`) | both `PASS`; 1,229,438 B each, PNG IHDR 640×480 depth 8 colour type 6 |
| Workspace | gate step 10 (`cargo test --workspace`) | 506 passed, 0 failed, 1 ignored (incl. `smoke`) |
| Corpus incl. the new keyboard case | `cargo run -q -p vrun -- test` (`/var/tmp/opencode/s6b-corpus.log`) | `PASS keyboard (66 steps)` … `11 passed, 0 failed`, exit 0 |
| Clippy (fresh, isolated target) | `CARGO_TARGET_DIR=/var/tmp/opencode/s6b/clippy-target cargo clippy --workspace --all-targets -- -D warnings` (echoed into the log, target dir listed) | exit 0, six crates `Checking`, no warnings (`/var/tmp/opencode/s6b-clippy.log`) |
| Determinism (boot) | three runs of the final image, `cmp` on transcript and PNG (`/var/tmp/opencode/s6b-determinism/sha256-cmp.log`) | `BOOT: 3/3 byte-identical (transcript + png)`; all three: transcript sha256 `e586bb135f955f1c7865f874391df829005072b64284413dd320dad795e4d08e`, PNG sha256 `dbb0902f360ce0da75dbd7fd8bb700f2e2eb4ad5aea5183de25056d38e995efa` |
| Determinism (panic) | three runs | `PANIC: 3/3 byte-identical (transcript + png)`; all three: transcript sha256 `9745e6512e1a95f7c01299c13bb5bf166084aef301353cd1fc3440001ee00dbc`, PNG sha256 `b90c87fa4b0c8b77b3d1f91df2d03866cb1d0717cd1bfdfb6d171818384da3a0` |
| Screenshot — boot | `sha256sum`; @vision on the path (full text `/var/tmp/opencode/s6b-vision.txt`) | sha256 `dbb0902f360ce0da75dbd7fd8bb700f2e2eb4ad5aea5183de25056d38e995efa`; **@vision: PASS** (final re-inspection: "PASS with full verbatim transcription and zero defects"; the earlier inspection of the same layout confirmed every acceptance item visible and uncropped — `v-os> ` prompts, `1 running 0 0 shell`, `2 ready 5 0 demo`, `ps: layout ok`, `exit 0`, `goodbye`, `demo: fd2 (fbcon only)` — with only the top boot lines scrolled off the 30-row console) |
| Screenshot — panic | `sha256sum`; @vision on the path | sha256 `b90c87fa4b0c8b77b3d1f91df2d03866cb1d0717cd1bfdfb6d171818384da3a0`; **@vision: PASS** — uniform dark red across the whole 640×480 frame, two legible white lines `PANIC: trap` and `cause=3 mtval=0x0 pc=0x160164`, cursor underscore, no stale console text, no tearing (the pre-panic console is deliberately wiped by the fill, OS §7) |
| All 20 syscalls behave | the boot/panic transcripts + `/var/tmp/opencode/s6b-evidence/commands.txt` + unit tests + code review | 0 exit (`run demo` → `exit 0`), 1 write (all output; fd 2 banner in the PNG only), 2 read_key (scripted echo), 3 yield (`demo` calls it between lines), 4 sleep (`t=` rises across lines), 8 spawn + 9 wait (`run demo`), 10 time (`ticks 297`), 11/12 alloc/free (`mem` `used 1888 → 2920 → 1888 (restored)`), 14 getpid (`v-os shell pid 1`, `demo 2`), 15 ps (above), 16 readdir (`ls` → `(no files)`), 17 console_clear (`clear` blanks the screen, prompt remains), 18 meminfo (`heap used … free …`). **Staged, code-reviewed only (no execution path by design):** 5 `open` → -ENOENT, 6 `read` → -EBADF, 7 `close` → -EBADF, 13 `gpu_submit` → -EINVAL, 19 `gpu_upload_shader` → -EINVAL |
| fd 1 vs fd 2 | demo banner + transcript | `demo: fd2 (fbcon only)` appears in `s6b-boot.png` and in no `--transcript` |
| Keyboard device rules | `cargo test -p vdev`; `tests/conformance/keyboard.{s,keys}` | 10 keyboard unit tests; corpus case (66 steps) pins STATUS/COUNT/DATA order, pop, IRQ_ACK=0 no-op, IRQ_ACK=1, read-only DATA, empty-read 0 |
| `run` joins / reaps | `--keys "run demo\n"` at the first prompt | joins the live boot demo and prints `exit 0` (`/var/tmp/opencode/s6b-evidence/join.txt`); the canonical smoke reaps the zombie and reuses pid 2 |
| `--keys` CLI contract | `cargo test -p vrun --test cli` (`keys_are_parsed_and_preloaded_into_the_keyboard_queue`) | `--keys "z\n"` echoes `z`; `--keys=\x41` echoes `A`; `--keys "\q"` exits 2 with `unknown escape` |
| No-keys run cannot progress | `--keys` omitted entirely, 100 M budget | `steps=100000000 exit=1` (budget), transcript ends at the prompt + the pre-spawned demo's three lines (`/var/tmp/opencode/s6b-evidence/nokeys.txt`) |
| Canonical smoke committed (OS §10) | `cargo test -p vrun --test smoke` | passes: builds the kernel through `OS/build.sh`, runs `tests/boot_smoke.keys` and asserts every fragment in `tests/boot_smoke.expect` plus exit 0 |
| Backspace editing is visible | differential frame decode of `--keys "ab\x08c\nab\nac\nexit\n"` (`/var/tmp/opencode/s6b-evidence/backspace.{txt,png}`) | the backspace-edited `v-os> ac` row and the directly typed `v-os> ac` row are pixel-identical 16-row bands (16 == 21; 17 == 22 for the `unknown: ac` lines), while `v-os> ab` differs; the transcript keeps the raw `0x08 0x20 0x08` bytes |
| Contracts frozen | `git diff -- docs/specs`; `git diff -- Cpu Gpu Language/vasm Language/vlang/src` | both empty |
| No new dependencies | `git diff -- Cargo.toml Cargo.lock` | empty |
| Gate pinned to the final tree | the gate was re-run after the last source edit (`/var/tmp/opencode/s6b-gate.log`; kernel image 74,059 B in both the build log and the run) | 10/10 PASS; no source file changed after it (only this handoff/state/CHANGELOG) |

## Panel outcome (4 lanes, disjoint scopes)

**Round 1** (all verdicts against the pre-fix tree):

- **R1 (kernel correctness) — CHANGES_REQUESTED, 1 BLOCKING + 1 MAJOR.** BLOCKING: `ps` wrote
  `slot`/`exit_code` at bytes 16/20 (`syscall.vl:338-339`) instead of ABI §3's 24/28, clobbering
  `name[8..16]` and leaving 24–31 unwritten; invisible because `shell.vl` read the same wrong
  offsets. MAJOR: the boot demo's `parent` was 0 (the kernel), so `run demo`'s join returned
  `-ECHILD` and the zombie was unreapable. Minors: `PROC_COUNT` dead/drifting, `stack_top`
  unvalidated, `wait` authorises by pid only, `spawn` copies before `-ENOSPC`, `sleep ≥ 2³¹`, `ps`/
  `meminfo` word stores trap on an unaligned buffer, the shell would spin on a future negative
  `read_key`. **Fixed**: `ps` writes 24/28 with `store_u32` + a sentinel guard, the demo is
  parented to the shell and the shell reaps stale zombies, `PROC_COUNT` removed, `stack_top
  == base + 64 KiB` enforced, byte-wise stores, `sys_yield` on a negative key. **Accepted, not
  fixed** (both benign in S6b and recorded as risks): the image copy still precedes `-ENOSPC`, and
  `sleep ≥ 2³¹` ticks satisfies the wrap-safe compare immediately.
- **R2 (ABI/device/CLI/determinism) — CHANGES_REQUESTED, the same BLOCKING `ps` finding**
  (independently) plus: a `ps`-layout test was missing (now the sentinel guard + mutation test), the
  determinism transcripts were missing (now produced with a sha/cmp log), a `.keys` trim note (now
  documented). Praised the keyboard device, `--keys`, the crate boundary and the error constants.
- **Q1 (verbatim scope) — CHANGES_REQUESTED, implementation complete, EOL deliverables open.**
  Everything in tasks 1–7 holds (with file:line); scope is clean (no disk/FS/GPU/external apps); the
  ticker decision and the staged deviations are recorded; open items were the missing commit
  (expected: the panel precedes the closing commit), `state/session-state.json` (now updated), the
  boot @vision verdict (now recorded + stored), a stale console header comment (fixed) and the
  clippy log not echoing `CARGO_TARGET_DIR` (fixed).
- **Q2 (DoD/evidence) — CHANGES_REQUESTED, recording only, gate genuinely green.** Confirmed the
  10/10 gate, the faithful `\$?` quoting fix, the boot/panic transcripts, the exit codes and budgets,
  the workspace/corpus/clippy numbers, and the stage deviations; open items were the missing
  determinism transcripts (now produced), the false "fd2 appears in both PNGs" claim (corrected),
  the unrecorded boot vision (now recorded), the commit (this ritual's last step), `ls` mis-attributed
  to open/read/close (corrected: it is syscall 16, and 5/6/7/13/19 are staged/code-only), the
  dangling gate-failure citation (now a real log), and the "this session" stage-table wording
  (fixed).

**Round 2** (re-review of the fixes + one fresh whole-tree lane):

- **R1 — APPROVED.** Traced every round-1 finding to a closed state (ps 24/28, demo parent/reap,
  `PROC_COUNT` gone, `stack_top`, `wait` parent check, byte-wise stores, negative-key yield),
  re-derived the invariants the delta could disturb (mepc advance, blocking re-execute,
  exit/wait/reap with the new parents, `sched_pick` bounds, spawn validation order) and confirmed
  the guard is non-vacuous (`ps-ok` passes, the mutant prints `ps: layout BAD` + `0xEEEEEEEE`).
  Notes folded in: the guard now also pins slot bytes 25..27 and the exit word's tail; the handoff
  no longer says "all fixed" for the two accepted minors; `spawn: N apps` counts the table instead
  of a literal; error values are named in `libv.vl`.
- **R2 — APPROVED.** Round-1 blocking closed with runtime evidence; guard sound in both directions
  (no false negative for the old bug, no false positive for a real record); determinism artifacts
  closed; ABI table re-checked row by row. Notes folded in: the README's guard sentence softened to
  the implemented check, the corpus `.keys` trim comment corrected, the reader's alignment
  assumption documented.
- **Q2 — CHANGES_REQUESTED on recording, then fixed** (the gate was confirmed green again): a stale
  "the zombie's parent is the kernel" sentence in `OS/kernel/README.md` and the state risks
  (superseded entries added), the no-keys citation (now a real no-`--keys` run, `nokeys.txt`,
  100 M budget, exit 1), the stored @vision transcription (regenerated from the final transcript),
  the missing panic transcript sha, the uncited all-syscall transcript (now cites `commands.txt`),
  and this section (previously a placeholder). The gate and the three-run determinism were re-run
  after the delta: 10/10, boot 87,461,733 / panic 23,897,910, both 3/3 byte-identical, PNG sha
  unchanged (`a00cce86…` / `b90c87fa…`) because the printed text did not change.
- **Fresh whole-tree lane — CHANGES_REQUESTED, one MAJOR: OS §10's committed smoke was missing.**
  `docs/specs/OS.md:169` requires the canonical S6b smoke to be committed as
  `tests/boot_smoke.keys` + transcript-fragment expectations "at their stage", and no such file
  existed (only the inline gate command). **Fixed**: `tests/boot_smoke.keys` +
  `tests/boot_smoke.expect` are committed and `Tools/vrun/tests/smoke.rs` builds the kernel through
  `OS/build.sh`, runs the script and asserts every fragment plus exit 0 (now part of
  `cargo test --workspace`, 506 tests). Its three MINORs are also fixed: the state file records the
  round-2 verdicts, `Drivers/src/keyboard.rs`'s doc now describes the real handler (ack + wake,
  one DATA pop per `read_key`) instead of "reads DATA until empty", and the console handles byte 8
  as backspace so `OS.md` §7's "backspace + enter" editing is visible on screen (pixel-differential
  verified). Its NOTE (the brief's `$?` quoting trap) was already documented above. After the
  delta the gate and the three-run determinism were re-run: 10/10, boot 87,473,418 / panic
  23,905,035, both 3/3 byte-identical; the boot frame's text changed only because the demo's
  interleaving moved by two ticks, so it was re-inspected (PASS, zero defects).

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S7a-disk-fs-gpu-driver.md` → `docs/specs/{OS.md §6, ABI.md §3, MEMORY-MAP.md §8}`.
- Run the periodic alignment audit first (counter 10).
- The S6b surfaces are pinned: `OS/kernel/syscall.vl` (numbers/args/returns, the spawn validation,
  `ps`'s 32-byte layout), `OS/kernel/sched.vl` (block/wake/exit/reap), `OS/kernel/trap.vl`
  (three-cause dispatch), `OS/boot/trap.s` (frame = OS §3 `saved_frame[33]`, do not change without
  rebuilding the conformance case), `Drivers/src/keyboard.rs` (MEMORY-MAP §7) and
  `tests/conformance/keyboard.s`.
- `--keys` is live: any scripted run must pass its input there; a no-input run idles to its budget.
- **The committed boot smoke still runs `run demo`** (`tests/boot_smoke.keys`); S7a removes the embedded
  spawn table (demo/crash are S6b-only per OS §3), so S7a must update the smoke to its own stage script
  (OS §10's S7b line is `help\nls\ncat /README\nexit\n`) and keep `Tools/vrun/tests/smoke.rs` green.
- The S7a brief's gate step 8 has the same `$?` quoting trap as S6b's step 6 (`test $? -eq 1` inside a
  double-quoted argument); use `\$?` and record the literal-form failure, as this session did
  (`/var/tmp/opencode/s6b-gate-literal-fails.log`).
- Do not: change `docs/specs/*` without an ADR, move host I/O into the V-lang kernel, or claim FS/GPU
  syscalls work before S7a.
