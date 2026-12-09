# Handoff — Post-v0.1.0 — Hardening burst 1–3 (memcpy / FS / register allocator)

> Regenerated at the END of the hardening-burst session from `state/handoff/TEMPLATE.md`. It
> supersedes the waitgen handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `4b8a2d9` = wait pid generation, then this burst: `dbb71ac` memcpy, `c1b815f` FS
> hardening, `159d51f` register allocator, plus this EOL commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

Session-start founder pick-one, answered **"1-3"**: implement the deferred-hardening items
**register allocator, word-wise `__memcpy`, FS hardening** as one burst (non-blocking key
poll stayed deferred — it needs an ADR first; not touched). Approved plan (founder-approved
with drift policy "bring drift back to me before re-pinning"): sequence safest→largest —
① word-wise `__memcpy`, ② FS hardening, ③ register allocator — commit + parallel panel per
task, fetched/transcript drift presented to the founder before any golden re-pin, final S9
gate + fresh screenshots + EOL ritual. Contracts frozen; `docs/NORTH-STAR.md` untouched;
tag unmoved throughout.

## Phase / status

- Phase: Post-v0.1.0 hardening burst 1–3 — **GREEN**. All three tasks committed and
  panel-approved; final S9 DoD gate 7/7 on the burst-close tree (workspace 546/0/2);
  fresh screenshots inspected (plasma PASS; boot comparative PASS — see Verification).
- Commits: `dbb71ac` Runtime: word-wise `__memcpy` fast path · `c1b815f` Kernel: FS
  hardening validation + packer sector cap · `159d51f` Compiler: temp-only register
  allocator (t3–t13 linear scan) · this EOL commit (state/handoff/activeContext/CHANGELOG).
- Contracts touched: **none** — `git diff --name-only -- docs/specs docs/NORTH-STAR.md
  Cargo.toml Cargo.lock` empty at every task gate; no ADR needed (no frozen contract
  changed; FS checks fit inside OS §6 as specified). No dependencies added; no tag move.
  `Showcase/dist/` remains gitignored/untracked. Wasm module now 303,574 B sha256
  `2828cc20ac596abb9f1db07cbca548b6438410596a1cef3b9efb0611a65e5b94` (kernel bytes changed
  by FS checks + allocator immediates; machine outputs per below).

## Decisions made (append-only; also mirrored into state/session-state.json)

- **① Word-wise `__memcpy` (`Language/runtime/mem.s` only).** Aligned `lw/sw` fast path when
  `len >= 4` AND `(dst|src)&3==0`; existing byte loop unchanged as fallback and 0–3-byte
  tail; `len==0` returns dst; overlap remains explicitly unsupported (not memmove).
  `__memset/__strlen/__streq` untouched. New `tests/exec/runtime_mem_word` fixture
  (len 0–9 aligned/dst-off/src-off/mixed + neighbour sentinels); existing fixtures unchanged.
- **① Drift accepted by founder before re-pin (presented, then "Accept, re-pin now").**
  mem.s is compiled into every app: each app image +52 B, disk 213→214 sectors, canonical
  transcript differs *only* in observable `ls` sizes/`disk:` count (proven by restoring the
  byte loop and reproducing baseline sha `6217341e…`), fetched 37,882,924 → 37,914,690.
  Parity goldens re-pinned on both runners (transcript FNV `0x82dd0a7756a21086`, framebuffer
  `0x6f5fe13df4528ec5`) + current-value docs. Honest caveat recorded: canonical fetched went
  *up* — the script's copies are mostly small; the win is large aligned copies.
- **Mutation attribution episode (①).** Guard-inversion mutation first appeared to pin the
  word fixture; Q2 correctly showed the 193-step trap was `pointer_index` (sorts earlier).
  Closed properly: with `pointer_index/pointer_struct/recursion` moved aside (≥20-fixture
  guard intact), PASS ends at `runtime_mem` then a cause-4 odd-address trap after 75,069
  steps — demonstrably inside `runtime_mem_word`. Full isolation is blocked by the harness
  ≥20 guard (`exec.rs:164`). Restores verified by git status + green reruns.
- **② FS hardening is additive validation inside frozen OS §6.** `fs_init` now panics
  (`PANIC: fs: …`) on duplicate names, overlapping extents (`ceil(len/512)` spans,
  zero-length overlaps nothing), `/` in names, post-NUL garbage, non-zero reserved words
  (superblock word 12, entry @28) and unknown flag bits. `vrun disk pack` rejects totals
  over 2^20 sectors, mirroring kernel `FS_MAX_SECTORS`, so packer-valid == bootable.
  Eight new bad-disk smoke negatives (exit 1 + exact panic string, incl. corrupt non-shell
  second entry), each kernel check delete-mutation-pinned; packer cap pinned by a sparse
  600 MiB mutation (good exit 1 / mutant exit 0 with 1,228,805 sectors / restored exit 1).
  Out of slice (recorded, untouched): spawn-copy panic after PCB creation, `Disk::offset`
  instance base, kernel-side `.`/`..` name rejection, packer-cap committed unit test.
- **② Drift: fetched-only, founder-accepted.** Valid-disk transcript byte-identical to ①
  (`579cf002…`, cmp-pinned), framebuffer unchanged; fetched 37,914,690 → 37,933,892
  (+19,202 boot-path checks). Fetched-only re-pin on both runners; FNVs untouched.
- **③ Register allocator is temp-only and observables-neutral.** Post-IR liveness +
  linear scan (`backend/regalloc.rs` at the `compile()` seam) allocates single-def
  temporaries to caller-saved `t3–t13`; multi-def bindings, `AddrSlot` targets and
  Call/Syscall/MemCopy-crossing intervals stay spilled; spill slots compact
  (`frame = 40 + 4·n_spilled + aggregates`); arg-scratch/`LocalSlot` layout unchanged.
  `s0–s5` allocation explicitly deferred (no prologue changes). `core.ir` byte-unchanged;
  `core.asm` regenerated via the ignored updater (idempotence pinned by identical sha
  `6cf96ffd…` across a rerun — cite `regalloc-updater.log:534`, there is no `UPDATER_EXIT`
  string); struct-copy FNV re-pinned. Emission swaps `lw/sw`↔`mv` 1-for-1, so canonical
  transcript/fetched/framebuffer are *identical* to ② — no parity re-pin needed or made.
  (Do not overclaim "byte-identical restores": mutation restores are pinned functionally by
  green reruns on the current tree — `FINAL2/FINAL3_EXIT:0` — per Q2 re-review.)
- **③ MMIO test-premise correction (two panel rounds).** The large-frame MMIO regression
  test first lost its teeth in the `let→var` rewrite, then the first restoration was still
  bypassed (fresh lane: scalar-name lowering copies to a fresh single-def temp that
  allocates). Final form: register pressure from 30 live bindings spills the truncate temp,
  which *is* the `MmioWrite` operand; the test asserts its slot-load triple
  (`fp-2220`, distinct from `v`'s own `-2204` copy load) immediately before address
  materialisation, and an emit-order-swap mutation fails it at the exact assertion.
- **North-star alignment:** counter 7, last audit 2026-12-09 — no audit due. This burst
  serves metrics #2/#3/#5 (apps/toolchain inside the machine, nothing faked — a real
  allocator, real FS validation, real word copies, all observable only through the
  emulated machine). `docs/NORTH-STAR.md` still says "Next phase: S1" (founder-owned;
  untouched).

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes per task)

- **① memcpy:** R1/R2/Q1/Q2 APPROVED zero blocking + fresh confirmation APPROVED.
  Q1 round 1 (missing git artifact in-lane + vlang README "22 fixtures") and Q2 round 1
  (evidence persistence) closed by artifacts/doc fixes and re-reviews; Q2 round 2 closed
  the mutation-attribution pin (above). R1 suggestions (leading sentinel for `dst_off==0`,
  src over-read guard) recorded as follow-ups.
- **② FS:** R1/R2/Q1/Q2 APPROVED zero blocking + fresh APPROVED. Q2 round 1 evidence gaps
  (persisted native-parity PASS, transcript cmp) closed by pinned reruns
  (`fs-parity2.log`, `fs-transcript-cmp.log`) and re-review APPROVED. R2's tag question is
  settled by the founder hold: the tag deliberately stays at `a648f81`, not HEAD.
- **③ regalloc:** R1/R2/Q1/Q2 APPROVED zero blocking; fresh lane CHANGES_REQUESTED on the
  MMIO premise → corrected (Route A pressure-spill) → fresh follow-up APPROVED. Q2 evidence
  gaps closed by pinned reruns (`regalloc-final2/3.log`, updater idempotence, shas);
  mutation restores accepted as functionally pinned by green reruns on current files.

## Open risks / known debt

- **Remaining deferred item:** non-blocking key poll — needs an ADR + contract bump before
  any code (unchanged). No other item from the original pick-one list remains.
- **Allocator follow-up slice:** `s0–s5` + binding allocation. Temp-only allocation is
  fetched-neutral by construction (1-for-1 `mv`↔`lw/sw`); real instruction-count gains
  require callee-saved allocation across calls — wider blast radius, founder pick required.
  Also noted: one interval per vreg (disjoint ranges conflict → extra spills), Halt/
  Unreachable fallthrough over-approximates liveness (spills only, never miscompiles),
  and the MMIO ordering test is pressure-brittle by design (commented).
- **FS follow-ups (recorded, untouched):** spawn-copy failure panics after PCB creation
  (`OS/kernel/syscall.vl`) — unreachable on a static disk; `Disk::offset` ignores instance
  base (`Drivers/src/disk.rs`, latent: loader always maps at `DISK_BASE`); kernel-side
  `.`/`..` name rejection (packer already rejects); packer-cap has mutation evidence but no
  committed unit test (a >2^20-sector fixture is too heavy; hand-mirrored constant in
  `diskpack.rs` vs `fs.vl` could drift — R-fresh suggestion: cross-check).
- **① notes:** fixture has no leading sentinel at `dst_off==0` and no src over-read guard
  (writes past `len` are caught; reads past `len` are invisible); aligned `__memcpy` to a
  device region would change semantics vs the byte loop (no in-tree caller does this).
- **Residual by API design (unchanged from waitgen):** bare-pid `wait(old_pid)` from the
  same parent incarnation still names the current pid holder — generation cannot cross the
  ABI without an ADR. Orphan zombies hold PCB slots permanently (8-entry table).
- **Screenshot presentation artifact:** browser canvas glyphs render double-struck/smeared
  in captures (present identically in the previously-passed waitgen/step-tests captures);
  guest framebuffer bytes are hash-identical across the burst. Page/canvas presentation
  polish is not in-tree work done here.
- **Wrapper-policy residual (unchanged):** budgets/trace/status mapping remain duplicated
  in vrun/vshow; the parity golden (fetched 37,933,892, transcript `579cf002…`,
  framebuffer `9d6bd4e3…`) catches divergence on the canonical script only.

## Blockers

- None. Founder-owned nit only: `docs/NORTH-STAR.md` "Current stage" still says S1
  (agents must not edit it).

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; code only on a new founder pick-one. Remaining territory:
   non-blocking key poll (ADR first), allocator `s0–s5` slice, or the recorded follow-ups
   above (spawn-copy panic, `Disk::offset` base, `.`/`..` names, packer-cap test).
2. Demo use: `docs/DEMO.md`; build with `bash OS/build.sh && bash Showcase/build.sh`.

## Uncommitted files

None at close — the three task commits plus this EOL commit contain the whole change;
verified with `git status --porcelain` after committing.

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| ① exec behaviour + fixture coverage | `cargo test -p vlang --test exec` | PASS 3/3 incl. new `runtime_mem_word` (len 0–9 aligned/unaligned/mixed, sentinels); pinned rerun `EXEC2_EXIT:0` (`regalloc-exec2.log` analogue: `memcpy-evidence2.log`) |
| ① mutation sensitivity (guard) | invert `(dst\|src)&3` guard (`bnez→beqz`), move `pointer_index/pointer_struct/recursion` aside, run exec suite | FAIL exit 101 inside `runtime_mem_word`: PASS ends at `runtime_mem`, then cause-4 trap mtval `0x000efbbd` after 75,069 steps (`memcpy-mutation6.log`); restored → PASS |
| ①/② canonical identity (sizes-only diff at ①, identical at ②) | canonical `vrun run` (`help\nls\ncat /README\nexit\n`) + `cmp`/`sha256sum` | ① baseline restored sha `6217341e…daaf`; ① NEW `579cf002…0d66` (diff = 214 sectors + six +52 B sizes only); ② transcript `cmp`-identical to ① (`fs-transcript-cmp.log: CMP_EXIT:0`) |
| ② FS checks + negatives | `cargo test -p vrun --test smoke the_boot_panics_on_fs_hardening_corruptions` (+ existing invalid-disk test, `cargo test -p vrun diskpack`) | PASS (8 new cases exit 1 + exact `PANIC: fs: …`; original 4 unchanged; diskpack 2 passed) — `/var/tmp/opencode/fs-tests.log` |
| ② per-check mutations + packer cap | disable each panic line → run new test; sparse 600 MiB pack mutation | 7 kernel checks FAIL exit 101 case-identified; packer good exit 1 (cap msg) / mutant exit 0 (1,228,805 sectors) / restored exit 1 (`fs-mutations.log`) |
| ③ full vlang suite + fixtures unchanged | `cargo test -p vlang` (pinned FINAL2/FINAL3), `git diff --name-only -- tests/exec` (empty) | 136 lib + 20 backend_core (1 ignored updater) + 3 exec + 13 frontend + 14 spark + 1 doctest, exit 0 on current tree; 23 exec fixtures byte-unchanged PASS |
| ③ mutations (pins load-bearing) | drop AddrSlot pin / drop barrier pin, run exec suite | A: `pointer_basic`+`subword_mem` FAIL; B: all 23 fixtures FAIL; both exit 101, restored green (`regalloc-mutations.log`) |
| ③ MMIO ordering premise | emit-order swap mutation in `Op::MmioWrite` | test FAILS `expected li t2, <off>, got mv t2, t3` exit 101; restored sha `0c06010f…` matches (`regalloc-mmio-mutation.log`); value operand is the pressure-spilled truncate temp (`fp-2220` load triple ≠ `v` copy `-2204`) |
| ③ `core.ir` unchanged / `core.asm` updater provenance | `git diff --exit-code -- core.ir`; run `golden_updater --ignored`, sha before/after | `COREIR_DIFF_EXIT:0`; sha `6cf96ffd…` identical across regeneration (`regalloc-coreasm.log`, `regalloc-updater.log:534` ok) |
| Final S9 DoD gate (burst close) | `scripts/gates/task-gate.sh` with S9's exact 7 commands (fresh screenshot paths substituted) | `GATE PASSED (7 command(s))` exit 0 (`/var/tmp/opencode/hardening-gate.log`); workspace 546 passed / 0 failed / 2 ignored |
| Wasm parity + determinism (final) | gate's `bash Showcase/build.sh` + `node Showcase/test/smoke.mjs` | smoke PASS ×2: transcript `579cf002…0d66`, framebuffer `9d6bd4e3…`, fetched 37,933,892 both runs; wasm 303,574 B sha256 `2828cc20ac596abb9f1db07cbca548b6438410596a1cef3b9efb0611a65e5b94` |
| Boot screenshot (visual) | `python3 Showcase/test/screenshot.py --out /var/tmp/opencode/shots/hardening-boot.png` + @vision | First @vision verdict **FAIL** on canvas glyph smearing; comparative re-inspection vs `waitgen-boot.png` (previously PASS): **PASS** — "A has the same double-struck canvas glyphs… B is content-correct and legible enough to transcribe fully; acceptable evidence of boot/display. The smearing is a pre-existing canvas presentation artifact present in passed A and repeated in C, not B-only corruption"; guest framebuffer bytes hash-identical (`9d6bd4e3…`); PNG sha256 `5ca5aed0c4e239d02e4b887746a0ec632526592ff50d5811ee98a347df1707ad` |
| Plasma screenshot (visual) | `screenshot.py --plasma-out /var/tmp/opencode/shots/hardening-web.png` + @vision | **PASS** — "canvas is filled edge-to-edge with a smooth multi-colour plasma swirl in purple/magenta, lime/yellow-green, and teal/dark blue-green, with no blank, striped, or corrupted regions"; PNG sha256 `54666dedcf4c5a40d844fffc7ba347c36d158da5f60b3bbb17ddba286a2c9a3f` |
| Scope/tag/contract integrity | `git status --porcelain`; per-task `git diff --name-only -- docs/specs docs/NORTH-STAR.md Cargo.toml Cargo.lock`; `git rev-parse v0.1.0`; `git ls-files Showcase/dist` | Task diffs confined to approved files (artifacts `/var/tmp/opencode/memcpy-git-artifact.log`, `fs-git-artifact.log`, `regalloc-git-artifact.log`); forbidden-path diff empty every gate; tag still `a648f817fc5cc4cb460515d424ac27b06c08e1be`; dist untracked |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- Do not: move the `v0.1.0` tag, change frozen contracts, edit `docs/NORTH-STAR.md`, or
  pull deferred items forward (non-blocking key poll needs an ADR first) without a
  founder pick-one.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; `Showcase/dist/` is a build
  artifact, never commit it. Demo: `docs/DEMO.md`. Wasm module is now 303,574 B
  (`2828cc20…`) — update any doc that quotes the old size/hash.
- Canonical fetched count is now **37,933,892** (steps 37,933,920) on both runners;
  transcript `579cf002…` / framebuffer `9d6bd4e3…`. Disk is 214 sectors / 109,568 B
  (app images +52 B each from the word-wise `__memcpy` runtime).
- Kernel scheduler state that must not enter the frozen PCB lives in parallel heap arrays
  in `OS/kernel/sched.vl` (`WAIT_KIND`, `WAKE_AT`, `PID_GEN`, `PARENT_GEN`,
  `WAIT_TARGET_GEN`) — follow that pattern, not a PCB edit. Compiler frame layout is now
  `40 + 4·n_spilled + aggregates` (temp-only allocation); `s0–s5` are still never allocated.
