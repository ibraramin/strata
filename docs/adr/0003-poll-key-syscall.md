# ADR-0003 — Non-blocking `poll_key` (syscall 20) + snake self-advance

- Status: Accepted (founder-approved task ①, 2026-12-09)
- Owners: orchestrator (author), founder (approver)
- Supersedes: none; amends the frozen v1 contracts by minor bump (ABI/OS v1.0 → v1.1)

## Context

Snake (S7b) is timer-paced but input-blocked: ABI §3 has no non-blocking key read, so its turn loop
is `sleep(GAME_TICKS)` then a blocking `read_key`, and the snake advances exactly one cell per key
press (including per junk key). A timer-paced game with no fresh input therefore stalls instead of
moving. The ABI syscall table already reserves append-only space ("New syscalls are append-only
(20, 21, …)"), so a new number can be added without renumbering anything frozen.

## Decisions

1. **Append syscall 20, `poll_key`.** Takes no arguments; returns the next queued byte (0–255) or
   `-8 EAGAIN` when the keyboard queue is empty. It never blocks and never touches `DATA` on an
   empty queue: the kernel's `kbd_pop` already returns −1 on empty without touching `DATA`
   (MEMORY-MAP §7), and the syscall layer maps that internal −1 to the public −8. Dispatch is
   appended after the frozen 0–19 chain; both outcomes complete eagerly (`a0` = byte or −8,
   `mepc += 4`), like `sleep`'s eager completion — no `sched_block`, no re-execution on wake.
2. **New error `-8 EAGAIN`** (ABI §3 error list; `ERR_EAGAIN` in kernel `errors.vl` and app
   `libv.vl`). Rejected alternatives:
   - *Reusing −1*: −1 is already `ENOENT`; overloading it for "queue empty" would conflate a
     plainly transient, expected condition with a lookup failure and force every `poll_key`
     caller to context-switch on a value that means something else elsewhere.
   - *A flag on `read_key`* (e.g. a non-blocking mode argument): `read_key`'s frozen semantics
     are "block until a byte is available" and every existing caller (shell, paint, plasma,
     vtext) relies on it; changing its contract — or adding a mode its callers never asked
     for — risks the blocking paths to serve one new caller. An append-only sibling number
     leaves syscall 2 bit-for-bit alone.
3. **Contracts: additive minor bump only.** `docs/specs/ABI.md` gains the syscall-20 table row,
   the −8 entry in the error list, and a non-blocking-sibling note on the `read_key` paragraph;
   `docs/specs/OS.md` gains a note at the blocking-calls list and the snake self-advance
   description. `MEMORY-MAP.md` is untouched (no device or address change). Headers bump
   v1.0 → v1.1 per each file's own convention.
4. **Snake self-advance policy.** Each turn: `sleep(GAME_TICKS)`, then one `poll_key`.
   - `q` quits 0 (unchanged).
   - A direction key that is not a reversal of the current heading updates the heading and the
     snake advances this turn, exactly as today's post-key advance.
   - An empty poll (−8), a non-direction key, or a reversal key keeps the current heading.
   - If a heading has been established by an earlier direction key in this run, the snake
     advances one cell on such a turn too — self-advance with the established heading,
     preserving every existing rule (apple growth, tail-vacate, wall/self death with
     score-as-exit-status, all frees before exit).
   - If no heading has been established yet and the poll is empty, the snake does not advance
     and no heading is fabricated; the loop sleeps and re-polls.
   Shell, paint, plasma and vtext keep their blocking `read_key` loops, untouched.

## Consequences

- The boot log line changes (`syscalls: 0-19` → `syscalls: 0-20`); the canonical smoke
  transcript therefore differs in exactly that line and its parity constants are re-pinned
  (subject to the measured-drift check in the task brief).
- Timer-paced apps can now poll input without stalling the scheduler; interactive apps are
  unaffected.
- `poll_key` callers own the pacing: a tight poll loop would spin, so callers pair it with
  `sleep` (as snake does).
- Frozen syscall numbers 0–19 and error values −1…−7 are unchanged; the only contract delta
  is additive.

## What would change these decisions

- If a future input model needs readiness for several sources at once (keyboard + disk + …),
  a single `poll`/`select`-style call would supersede per-device polling — new ADR, syscall 20
  stays as-is for compatibility.
- If snake's self-advance proves to make the game unplayable (no idle risk at a wall), the
  policy knob is GAME_TICKS/poll cadence in the app, not the syscall shape.
- If `EAGAIN` collides with a future error-allocation scheme, renumbering errors would need
  its own ADR + major contract bump.
