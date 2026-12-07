# Handoff — S0 — Planning corpus, frozen contracts, session slate

## Objective

Act as overseer: design a roadmap and per-session briefs for a self-built computing stack —
custom virtual CPU, custom GPU, own language running on both, an OS written in that language with
kernel/drivers/apps — packaged as one viewable showcase, finishable in a few weeks.

## Phase / status

- **Phase: S0 — GREEN (planning + contract freeze; no machine code yet).**
- Commits: `9ebded5` (initial corpus), `0abf1e2` (panel revision + session splits), `e0eabe8`
  (confirmation fixes), `794a5ec` (final alignment); this handoff is the closing state commit.
- Contracts: **created v1** (ISA, memory map, ABI, language, OS); panel-driven revisions recorded in
  `docs/adr/0002-contract-revision-splits.md` before any implementation existed.
- Deliverable: 11 build sessions + S9 buffer, each with a copy-paste kickoff prompt, scope bounds,
  and a constructible DoD gate. Calendar: 4 weeks at 3 sessions/week; ordered cut list if it slips.

## Decisions made (mirrored in state/session-state.json, append-only)

- Rust workspace; fully custom 32-bit RISC ISA, machine-mode only (ADR-0001).
- GPU = MMIO framebuffer + 32-byte command ring + spark fragment VM, synchronous submit.
- V-lang strict C-like, 32-bit ints, freestanding; spark shader target.
- V-OS single address space, 8 fixed slots, RR preemption, VBFS flat read-only FS.
- Showcase = wasm32 raw-C-ABI module + static page (no bindgen, no CDN).
- Panel fixes (ADR-0002): trap-stack split (`0xE0000/0xF0000` regions), `li/la` = LUI+ORI,
  cause-2 control-transfer alignment, EBREAK/mtvec==0 unhandled stop, WFI wake/deadlock rules,
  32-bit HALT status, `a1` secondary result, `--base` biasing, loader class caps, syscalls 16–19,
  `ps` 32-byte records, absolute `/name` paths, single `_start`, staged OS init, straight-line spark
  with 64-bit intermediates, session splits S4a/b, S6a/b, S7a/b.

## Open risks / known debt

- **Critical path:** S4b (aggregates), S6b (syscalls/shell), S7a (disk/FS/driver). Cut order is in
  `docs/ROADMAP.md`; plasma is cut #2.
- **NORTH-STAR.md is founder-owned and unsigned** (draft v0; deadline says 3 build + 1 buffer weeks
  while the roadmap spreads build sessions across 4 weeks — the founder should reconcile/approve).
- **Review depth at the tail:** after the 4-lane panel + one fresh confirmation lane, four small
  mechanical fixes (LUI+ORI, spark 64-bit, OS roster, plasma uniform) were verified by arithmetic
  and a narrow lane; no full 4-lane panel was re-run on the final micro-fixes (scope was docs-only,
  and the session directive was lightest-workflow). Treat S1's panel as the first code-bearing gate.
- **No runtime evidence exists yet** — all gates in the briefs are future commands; S0's own DoD is
  documentation/structural evidence below.

## Blockers

- None. Founder approved `docs/NORTH-STAR.md` on 2026-12-08; S1 may start immediately.

## Next actions (ordered)

1. Founder: review/edit `docs/NORTH-STAR.md` (goal, non-goals, success metrics, deadline, FOUNDER-FILL).
2. Start a **fresh session** and paste the S1 kickoff prompt from `docs/sessions/S1-vcpu-core.md`.
3. Follow the EOL ritual after S1: gate → 4-lane panel → state/handoff/CHANGELOG → commit → `/new`.

## Uncommitted files

- None after the closing commit (this file is committed with it).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full planning corpus present (12 briefs, 5 specs, 2 ADRs, state, gate) | `find . -type f -not -path './.git/*' \| wc -l`; `ls docs/sessions/S*.md \| wc -l` | 38 files; 12 briefs |
| State JSON valid and current | `node -e "const j=JSON.parse(require('fs').readFileSync('state/session-state.json','utf8'));console.log(j.decisions.length,j.artifacts.length)"` | `15 24` |
| Gate script executable and honest | `ls -l scripts/gates/task-gate.sh`; `scripts/gates/task-gate.sh "true"; scripts/gates/task-gate.sh "false"; echo $?` | mode 755; PASSED / exit 1 on failure |
| Every brief has Goal/Read-first/Tasks/Out-of-scope/DoD/Kickoff | header loop over `docs/sessions/S*.md` | 12/12 ok |
| Markdown fences balanced | Node fence scan over all `*.md` | 34 files, balanced |
| No stale contract/session strings | `grep -rn "LUI+ADDI\|+0x800\|0x000F_F000\|S4-lang\|S6-kernel-v0\|S7-drivers-fs\|examples/ok\|reserved\[4\]\|append-only (16" docs docs/sessions README.md AGENTS.md CHANGELOG.md` | none (only the superseding decision line in state) |
| `li/la` math exact | Python check: `hi=imm>>12`, `lo=imm&0xFFF`, `(hi<<12)\|lo` for 0x800, 0x12345ABC, 0x10000800, 0xFFFFFFFF, 0x80000000 | all exact |
| Spark 16.16 math exact | Python: `(65536*65536)>>16`, `(65536<<16)//65536`, `isqrt(262144<<16)` | `65536`, `65536`, `131072` (1.0, 1.0, 2.0) |
| Panel findings resolved | 4-lane verdicts + confirmation lanes | Q1 CHANGES→handoff written; R1/R2/Q2 blocking findings fixed in contracts/gates; confirmation CHANGES (li, LUI, spark, roster) fixed at `e0eabe8`; narrow lane CHANGES (plasma `u0`) fixed at `794a5ec` |
| Git repository and clean tree | `git log --oneline -4`; `git status --porcelain` | `794a5ec, e0eabe8, 0abf1e2, 9ebded5`; empty |
| Visual evidence | n/a | no visual/UI work this session (screenshot gate not triggered) |
| North star approved | founder message: "All approved" (2026-12-08) | status `approved v1`; deadline aligned to 4 weeks; `blocked_by` cleared |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md` →
  `docs/sessions/S1-vcpu-core.md`.
- Do not: implement the assembler/CLI (S2), change frozen contracts without an ADR, or pull S6/S7 work
  forward. S1 is machine core + ≥60 conformance vectors only.
