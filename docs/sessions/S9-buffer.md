# S9 — Buffer / hardening (only if needed)

## Goal

Spend the buffer deliberately: close cut-list gaps, eliminate flakes, finish docs, rehearse the
demo from a clean clone. **No new features.** If S1–S8 are all green and verified, this session is
one short hardening pass, not a rebuild.

## Read first

1. `state/*`, `docs/activeContext.md`, the S8 handoff.
2. `docs/ROADMAP.md` (cut list + never-cut list), `docs/NORTH-STAR.md` success metrics.

## Tasks (pick by evidence, not by mood)

1. Run `scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace -- -D warnings" "bash OS/build.sh" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs"` and fix only
   real failures/flakes; no behavior changes.
2. Clean-clone proof: `git clone <repo> /var/tmp/s9-clone`, run documented quickstart, capture the
   boot transcript + browser screenshot into `/var/tmp/opencode/shots/s9-clean-*.png`.
3. Docs pass: README accuracy (commands, crate map), `docs/activeContext.md` final state, CHANGELOG
   release section, ARCHITECTURE.md if any doc is missing (write-code-first; no invented claims).
4. Demo runbook `docs/DEMO.md`: 60-second script (boot → ls → paint → plasma → snake), what to say,
   what to show, fallback screenshots if the demo machine misbehaves.
5. Optional: address cut-list items only if every never-cut metric is already met; otherwise leave
   cuts recorded and frozen.
6. Final parallel review panel (full 4 lanes) + `git tag v0.1.0` after founder approval.

## DoD (run through the gate)

```
scripts/gates/task-gate.sh \
  "cargo test --workspace" \
  "bash OS/build.sh" \
  "bash Showcase/build.sh" \
  "node Showcase/test/smoke.mjs" \
  "test -s /var/tmp/opencode/shots/s9-clean-web.png" \
  "git status --porcelain"
```

Expected: all green; clean tree; copy the DoD output into the handoff.

## Evidence / handoff

- Verification table: clean-clone transcript, screenshot observation, test totals, tag.
- Commit `S9: hardening + demo runbook`. Regenerate handoff with "project complete, tag v0.1.0"
  and the three known cut items (if any) explicitly listed.

## Kickoff prompt

> Read AGENTS.md, state/, and the S8 handoff, then execute docs/sessions/S9-buffer.md. Hardening
> only — no new features. Clean-clone proof, screenshots, docs, demo runbook, final panel, tag.
