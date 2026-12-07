# S9 — Buffer / hardening (only if needed)

## Goal

Spend the buffer deliberately: close cut-list gaps, eliminate flakes, finish docs, rehearse the
demo from a clean clone. **No new features.** If all build sessions are green and verified, this
session is one short hardening pass, not a rebuild.

## Read first

1. `state/*`, `docs/activeContext.md`, the S8 handoff.
2. `docs/ROADMAP.md` (cut list + never-cut list), `docs/NORTH-STAR.md` success metrics.

## Tasks (pick by evidence, not by mood)

1. Run the full gate suite and fix only real failures/flakes; no behavior changes:
   `cargo test --workspace`, `cargo clippy --workspace -- -D warnings` (if installed),
   `bash OS/build.sh`, `bash Showcase/build.sh`, `node Showcase/test/smoke.mjs`.
2. Clean-clone proof:
   `rm -rf /var/tmp/s9-clone && git clone "$(git rev-parse --show-toplevel)" /var/tmp/s9-clone`
   then run the documented quickstart inside the clone; capture the boot transcript and browser
   screenshot into `/var/tmp/opencode/shots/s9-clean-boot.png` and `s9-clean-web.png`.
3. Docs pass: README accuracy (commands, crate map), `docs/activeContext.md` final state,
   CHANGELOG release section; no invented claims (read-code-first).
4. Demo runbook `docs/DEMO.md`: 60-second script (boot → ls → paint → plasma → snake), what to say,
   what to show, fallback screenshots if the demo machine misbehaves.
5. Optional: address cut-list items only if every never-cut metric is already met; otherwise leave
   cuts recorded and frozen.
6. Final parallel review panel (full 4 lanes) + `git tag v0.1.0` after founder approval.

## Out of scope

New features, new apps, re-architecture, contract changes, cutting never-cut items without founder
approval.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "cargo test --workspace" \
  "bash OS/build.sh" \
  "bash Showcase/build.sh" \
  "node Showcase/test/smoke.mjs" \
  "test -s /var/tmp/opencode/shots/s9-clean-boot.png" \
  "test -s /var/tmp/opencode/shots/s9-clean-web.png" \
  "git diff --check"
```

Expected: all green; `git diff --check` clean; verify a clean working tree after the closing commit
with `git status --porcelain`. Copy the DoD output into the handoff.

## Evidence / handoff

- Verification table: clean-clone transcript, screenshot verdicts + sha256, test totals, tag.
- Commit `S9: hardening + demo runbook`. Regenerate handoff with "project complete, tag v0.1.0"
  and any known cut items explicitly listed.

## Kickoff prompt

> Read AGENTS.md, state/, and the S8 handoff, then execute docs/sessions/S9-buffer.md. Hardening
> only — no new features. Clean-clone proof, screenshots, docs, demo runbook, final panel, tag.
