# ADR-0004 — Generation-exact waiting: `wait_gen` (syscall 21) + `pid_gen` (syscall 22)

- Status: Accepted (founder-picked ADR route, 2026-12-11)
- Owners: orchestrator (author), founder (approver)
- Supersedes: none; amends the frozen v1 contracts by minor bump (ABI/OS v1.1 → v1.2)

## Context

Pid reuse is an existing hazard: the process table has 8 pids, a reaped pid is recycled by the
next spawn, and a caller holding only a bare pid cannot tell the holder it meant from a later
holder that reused the same number. The kernel already tracks a per-pid generation internally
(`sched.vl`: `PID_GEN`, incremented on every spawn of that slot, with parent-generation and
wait-target-generation checks in `sys_wait`), and syscall 9 (`wait`) already binds the current
holder implicitly — a reused pid whose parent-generation differs, or whose generation differs
from a recorded wait target, returns `-ECHILD`. But no caller can *name* the generation it
intends to wait on: a parent that spawned a child, reaped it, spawned another child into the
same pid, and then waits with a remembered pid waits on whoever holds the pid *now*. The ABI
syscall table is append-only ("New syscalls are append-only (20, 21, …)"), so exact-generation
waiting can be added without renumbering or redefining anything frozen.

## Decisions

1. **Append syscall 21, `wait_gen(pid, gen)`.** `gen` must be ≥ 1 and must exactly match the
   generation of the pid's current holder; a generation below 1, a mismatch, an out-of-range
   pid, or a free pid all return `-7 ECHILD` (the existing `wait` error; no new error code)
   immediately and never block — the caller's recorded wait target is cleared, mirroring
   `sys_wait`'s failure paths. On an exact match, the parent / parent-generation / recorded
   checks and the reap-or-block paths are identical to syscall 9. A blocked frame re-executes
   the ECALL on wake, so the exact-generation check applies again before reaping.
2. **Append syscall 22, `pid_gen(pid)`.** A non-blocking snapshot query: it returns the
   generation of the pid's current holder at the call instant (> 0), or `-7 ECHILD` for an
   out-of-range or free pid. The returned generation is stable while that holder stays alive
   and unreaped, so the natural caller sequence is `gen = pid_gen(pid)` immediately after a
   successful `spawn`, then `wait_gen(pid, gen)`.
3. **Syscall 9 semantics unchanged.** `wait(pid)` keeps binding the pid's current holder
   generation implicitly (ADR-0003's precedent: never redefine a frozen number when an
   append-only sibling suffices). Existing callers that only ever wait on a just-spawned or
   zombie child keep working with unchanged semantics; `wait_gen` is for callers that must pin
   the exact holder they spawned.
4. **Contracts: additive minor bump only.** `docs/specs/ABI.md` gains the syscall-21/22 table
   rows and the syscall-9 binding note; `docs/specs/OS.md` gains the exact-generation /
   snapshot-query text at the blocking-calls list. Headers bump v1.1 → v1.2 per each file's
   own convention. `MEMORY-MAP.md` is untouched (no device, address or record change).
5. **Rejected alternatives:**
   - *Redefine syscall 9 to take a generation in `a1`*: breaks ADR-0003's frozen-number
     precedent, and the garbage-`a1` problem — existing `wait` callers pass whatever their
     registers happen to hold in `a1`, so a redefined 9 would silently start rejecting (or
     worse, accepting) their waits.
   - *Return the generation from `spawn` in `a1`*: the V-lang `syscall()` wrapper returns
     only `a0` to `libv`, so a generation delivered in `a1` is invisible to every app-side
     caller without changing the calling convention.
   - *Pack a generation into `spawn`'s return value*: breaks the pid ≥ 1 simplicity of the
     return and its symmetry with `getpid`, and forces every `spawn`/`wait` caller to
     pack/unpack a pair the old interface never had.
   - *Extend the `ps` record with the generation*: breaks the frozen 32-byte `ps` record
     layout (pid/state/name/slot/exit) that every `ps` consumer parses.
   - *A `spawn_gen` buffer syscall, or documenting the hazard only*: another syscall with a
     caller buffer to manage, or no enforcement at all; the founder picked the ADR route
     (2026-12-11) — two append-only scalars with the existing `-7` error are the smallest
     enforceable surface.

## Consequences

- The boot log line changes (`syscalls: 0-20` → `syscalls: 0-22`); the canonical smoke
  transcript differs in that line (and in app sizes, since `libv` grows), and its parity
  constants are re-pinned from measured builds.
- The poll-probe fixture that pinned "raw syscall 21 returns `-4` EINVAL (unknown)" moves its
  unknown-syscall probe to 23, which stays unallocated and still returns `-4`.
- Generation wrap is impractical: generations are `u32` counters (surfaced as `i32` through
  the ABI) incremented once per spawn of a pid, so reaching the bound would take billions of
  spawns of the same pid; no wrap handling is specified (`pid_gen` values are compared for
  exact equality only, and `wait_gen` rejects generations below 1 as `i32`).
- Frozen syscall numbers 0–20, error values −1…−8, and the 32-byte `ps` record are unchanged;
  the only contract delta is additive.

## What would change these decisions

- If a future process model grows beyond 8 pids or needs wait-any / wait-by-name semantics, a
  single richer wait call would supersede bare-pid `wait`/`wait_gen` — new ADR, syscalls
  9/21/22 stay as-is for compatibility.
- If `spawn` ever legitimately returns more than a pid (e.g. a handle), the generation could
  ride along and `pid_gen` would become redundant — that would be a new ADR, not a silent
  change to syscall 8's return.
- If generation counters ever approach their bound (e.g. a table with far more than 8 pids
  and spawn churn to match), a wrap/epoch rule would need its own ADR + contract bump.
