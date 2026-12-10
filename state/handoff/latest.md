# Handoff — Post-v0.1.0 — Showcase P5 (brag assets + professional README/repo)

> Regenerated at the END of the P5 session from `state/handoff/TEMPLATE.md`. It
> supersedes the P4 handoff as the current entry point; earlier records are preserved
> in `state/session-state.json` decisions and git history (`a648f81` = `v0.1.0`,
> `ea0a6d7` = P1, `f7f2db7` = audit+P2, `4911c69` = P3, `12568d2` = P4, then this
> session's P5 commit). The `v0.1.0` tag is unchanged.

## Objective (what this session was asked to deliver)

P5 (founder order): "research-led — brag GIF/video + professional README/repo pass,
including the OS/fs/README app-list update only under its own drift gate." Session
start read order completed; alignment counter was 3 (audit due ≥10, not due).
Founder GO given at the approval gate on the presented plan ("Do what you
recommended": drift gate approved; GIF hero + chaptered MP4 via deterministic
capture). Contracts: **none touched**; `docs/NORTH-STAR.md` untouched; tag unmoved;
`Showcase/dist/` not committed; `MAX_STEPS` unchanged.

## Phase / status

- Phase: Showcase P5 — **GREEN** (research-first spec recorded before implementation;
  deterministic brag assets landed; professional README/repo pass landed;
  `OS/fs/README` drift gate executed sole-cause-first; final gate 10/10; panel
  round 1 all APPROVED + closure re-reviews + fresh confirmation APPROVED).
- Commit: this P5 commit (assets + capture driver + README/docs pass + drift re-pin
  + EOL files).
- Machine now: canonical pins **re-pinned by the drift gate** — fetched **40,937,767**
  (steps 40,937,800), transcript sha256 `7c9f140cf7c0db3ac98f3b9a4f8575fbcf851b6235cfb46f2f2a142436d2bdf6`
  / FNV `0xa4906126db4382c4`, framebuffer FNV `0x7c3286993036d665`, disk **265
  sectors / 8 files (unchanged)**; wasm **944,356 B** sha256
  `ae417b1bb0db7f49e271d855abbf065a47b6f8bd41540e4a659454a91604b81d` (same size,
  new hash — embedded disk changed); workspace **570/0/2**.

## Decisions made (append-only; also mirrored into state/session-state.json)

- **Research-first (recorded before any edit; researcher lane, per viewer type):**
  casual — "is this real and interesting in 10 seconds": plain-language first line,
  hero GIF above the fold starting on action at the shell prompt, near-zero jargon
  on the first screen, one affordance (GIF + boot-it-yourself link). Portfolio
  reviewer — "did one person really build a whole stack, to what standard":
  layer-cake README (outcome → demo/GIF → what I built → run → verify → limits),
  bold claims linked to verify commands, chaptered 60–90s video with duration shown
  as the slow-machine fallback. Technical peer — "where are the host/guest
  boundaries, can I reproduce determinism": spec-linked dense tables low in the
  README, explicit host/guest boundary, parity table with hashes + fetched-vs-steps
  distinction at full precision. **Adopted specs:** GIF = ls → paint (2, then 4) →
  plasma frame 3 → shell loop seam, ~8s at 10fps, <3MB target/<5MB hard, snake/
  vtext/gputest/edit excluded (MP4/table cover them); MP4 = chapters 1:1 to
  `docs/DEMO.md` beats (~85s target, timings flagged guesswork), H.264, linked under
  the GIF and atop DEMO; README = 9-section layer-cake outline, no CI/download
  badges (none exist), numbers only rerunnable + labelled. Trimmed dead time
  disclosed; never speed-ramped or faked input (researcher spec in session-state).
- **Capture route (reconciled after explorer recon, founder-approved deterministic
  route):** assets show the **guest screen only** — frames dumped from the emulated
  machine's own framebuffer via the Node wasm driver (`Showcase/test/capture.mjs`,
  smoke.mjs pattern, anchor-driven `runUntil`, keys interleaved between slices,
  250M driver self-cap vs the 400M session cap; consumed ~77M). These are the same
  RGBA bytes the browser canvas displays; shell text, paint, plasma and snake all
  render on the framebuffer, so typed commands stay visible. The researcher's
  full-page/trace-pane MP4 assumption was **not** adopted (deterministic FB dump
  cannot show browser chrome); MP4 chapters carry labelled title cards instead and
  the caption was corrected to honest wording ("Nothing in the footage is
  pre-rendered (the tour's chapter title cards are labelled titles, not machine
  output)"). GIF never shows the compile panel; nothing implies `edit` persists.
- **Paint stale-scene race (found by @vision, fixed):** first capture dumps were one
  scene stale (scene-3 dump showed the line fan, scene-4 dump showed triangles, no
  sprites) because `paint.vl` `draw()` prints `paint: scene N` **before** building
  records/`sys_gpu_submit` (`OS/apps/paint.vl:218-232`), so the transcript anchor
  fires while the previous scene is still on screen. Fix: `dumpPaintScene` settle —
  seed hash captured **pre-dispatch**, require ≥1 hash change, then hash-stable
  across two 250k slices (cap+bail). Post-fix @vision: paint3 = triangular wedges,
  paint4 = six-sprite gallery, GIF segment matches (labels absent because scene art
  paints over the fbcon text — guest behaviour, not a capture defect). Plasma
  stills are MTIME-phase sensitive to settle slices (`u0 = tick << 8`); documented
  in the driver header ("deterministic for a given dist wasm **and capture
  script**; encoded bytes depend on local ffmpeg/libx264/font build"). Rerun
  evidence: 22/26 stills byte-identical across the closure change (all
  paint/boot/ls/snake/goodbye); only plasma-phase stills differ.
- **Drift gate (`OS/fs/README`, founder-approved protocol):** added `/edit` to the
  Disk files + Apps lines only (689→720 B, +31 B, honest "RAM-only editor" wording,
  max line 76). Measured before re-pin (fixer lane; only the 6 parity assertions
  failed): fetched **40,558,829 → 40,937,767 (+378,938** ≈ 12,224/byte through the
  pixel-painted console), steps 40,937,800, transcript `1e063461…` → `7c9f140c…` /
  FNV `0xa4906126db4382c4`, FB FNV `0x027ed1286146cb45` → `0x7c3286993036d665`, disk
  **unchanged** 265 sectors/8 files, wasm same size new sha `ae417b1b…`.
  Orchestrator sole-cause verification: transcript diff vs the pre-P5 canonical is
  exactly the `ls` README size (720) + the two edited lines; all app sizes
  unchanged. Re-pin applied by orchestrator (`Tools/vrun/tests/smoke.rs:186-188`,
  `Showcase/test/smoke.mjs:59-61`) and verified green on both runners before the
  final gate; current-value docs updated (Showcase/README parity table + chain
  `…= 40,558,829, +378,938 (OS/fs/README edit app-list fix, +31 B) = 40,937,767`,
  DEMO, README Verify).
- **Docs pass:** root `README.md` rewritten to the layer-cake outline (hero GIF +
  caption + 75s MP4 link above the fold, Try it moved up, glossed layer cake,
  six-app table with `edit` RAM-only explicit, repo map, Verify linking the parity
  table, honest limits incl. host-side halt-mode compile panel, contracts/docs
  links; no badges; old Status paragraph compressed; headless block replaced by a
  DEMO link — DEMO's headless section remains the only copy). `docs/DEMO.md` gains
  GIF/MP4 fallback links + fetched re-pin (orchestrator also fixed its stale
  ~1s throttle note to the P1 progress-aware behavior). `Showcase/README.md` gains
  the capture.mjs tree/Tests/requirements documentation and the corrected
  progress-aware throttle description (was pre-P1 prompt-only copy).
- **Alignment:** counter 3 → 4 at this EOL (last audit 2026-12-10, next due ≥10).
  P5 deepens north-star metrics 4/5 (assets + README = ~10-minute
  understandability; nothing-faked labelling) — no scope drift, no non-goal breach.
  NORTH-STAR still says S1 (founder-owned lag, flagged, untouched). Founder
  showcase goals P2–P5 are now all landed; remaining territory is founder-pick only.

## Panel outcomes (parallel panels, ≥2 + ≥2 lanes)

- **Round 1:** R1 APPROVED, R2 APPROVED, Q1 APPROVED, Q2 APPROVED
  (accept-to-close-on-commit for EOL regeneration, P3 precedent). Zero blocking
  findings in any lane.
- **Closure round (panel suggestions, all non-blocking):** `P5_FRAMES_DIR` wipe
  guard (basename must be exactly `p5-frames`; live-tested refusal exit 1, sibling
  evidence intact — R1+R2); README caption scoped to footage vs host-rendered title
  cards (R2); settle-seed hardening to pre-dispatch seed (evidence-forced deviation:
  anchor-time seeding bails on paint1 whose submit drains inside the anchor slice —
  R1 accepted, strictly stronger); snake 1-based naming (R1 nitpick); GIF-fallback
  duration logging (R1 nitpick); determinism wording "wasm and capture script"
  (R2 nitpick). Fresh-lane micro-fixes after confirmation: `compile-smoke.mjs` tree
  line, ffmpeg+DejaVu capture prerequisites named, `p5-vision.txt` screenshot-hash
  citation corrected to the final gate log.
- **Re-reviews:** R1 closure APPROVED, R2 closure APPROVED, fresh whole-tree
  confirmation APPROVED, fresh micro-fix confirmation APPROVED. Final gate re-run
  on the closure tree: 10/10 (`p5-gate-final.log`); post-panel micro-fixes are
  docs/comment-only accuracy edits (verified `git diff --check` clean; capture.mjs
  change is a comment phrase, no behaviour change — assets not regenerated for it).

## Open risks / known debt

- **Next territory (founder pick only):** showcase goals P2–P5 complete. Still
  excluded without a founder pick: P3 alloc-export hardening (founder-gated),
  bare-pid wait ADR, orphan reparenting (retired at audit), regalloc starvation
  tuning (retired at audit), kernel gutter (~1px x=0 clip, still visible in asset
  frames as clipped first characters — pre-existing, page-mitigated).
- **P5 residuals (panel-noted, non-blocking):** `capture.mjs` is a documented manual
  regeneration command not exercised by the automated gate (gate asserts assets
  exist/not-ignored; R1's suggested committed `[dump]`-hash golden + rerun diff not
  built — a holds/settle regression would be caught only by re-inspecting assets);
  the frames-dir wipe guard accepts any real directory literally named `p5-frames`
  by design and `resolve()` is lexical (symlink canonicalisation not done; no
  concrete deletion case constructed); final-script rerun byte-determinism argued
  (deterministic machine + 22/26 stills identical across the closure change) not
  re-measured in-lane; committed binaries stay in clone history forever (MP4 home
  in-repo vs release asset vs LFS remains a founder call — in-repo chosen for P5).
- **P4 residuals (unchanged, panel-noted, fail-safe):** manual-terminal `run edit`
  switch-away timeout; stale `foregroundApp` opposite direction; `edit`
  dump-wait/quit-confirm transient misroutes the Esc+y couplet; button switch-away
  from modified `edit` discards via pre-sent `y` (RAM-only, labelled); pre-existing
  Phase-C backspace-echo prompt-confirm race (constructed, not reproduced);
  `SESSION_CAP` (app.js) + screenshot 400,000,000 literals duplicate `MAX_STEPS`
  across the wasm boundary; meter reads 99% at step-budget exhaustion (documented).
- **P3 residuals (unchanged, panel-noted):** JS scratch-write/sbrk assumption;
  `copy_in` trusts JS ptr/len; `panic=abort` on hostile compiler input traps the
  shared instance. Alloc-export hardening remains founder-gated (not pulled in).
- **Doc lag (unchanged, founder-visible):** `docs/specs/OS.md` still enumerates the
  v0.1.0 seven-file image without `/edit`; NORTH-STAR still says S1. Neither touched
  (frozen / founder-owned). No `LICENSE` exists in-tree (founder-owned choice,
  flagged in research, not picked here).

## Blockers

- None.

## Next actions (ordered; first is the next session kickoff)

1. Start a fresh session; **founder pick only** — showcase goals P2–P5 are complete
   (alignment counter now 4, next audit at ≥10). Remaining territory unchanged:
   P3 alloc-export hardening (founder-gated), P4 residuals, bare-pid wait ADR,
   kernel gutter; regalloc-starvation + orphan-reparenting retired at the
   2026-12-10 audit.
2. Demo: `docs/DEMO.md` (now leads with the GIF/MP4 fallbacks); build
   `bash OS/build.sh && bash Showcase/build.sh`; regenerate brag assets any time
   with `node Showcase/test/capture.mjs` (needs dist + ffmpeg + DejaVu font).

## Uncommitted files

None at close — the P5 commit contains the capture driver + docs/assets +
README/DEMO/Showcase docs + drift re-pin + eol set; verified with
`git status --porcelain` after committing. `Showcase/dist/` remains
gitignored/untracked (0 tracked files); capture frames live in
`/var/tmp/opencode/p5-frames` (wiped per run, basename-guarded).

## Verification table (claim → command → observed)

| Claim | Command | Observed |
|---|---|---|
| Full gate on final (closure) tree | `bash scripts/gates/task-gate.sh "cargo test --workspace" "cargo clippy --workspace --all-targets -- -D warnings" "bash Showcase/build.sh" "node Showcase/test/smoke.mjs" "node Showcase/test/compile-smoke.mjs" "python3 Showcase/test/screenshot.py" "test -s docs/assets/hero.gif && test -s docs/assets/tour.mp4 && test -s docs/assets/hero-poster.png" "! git check-ignore -q docs/assets/hero.gif && ! git check-ignore -q docs/assets/tour.mp4 && ! git check-ignore -q docs/assets/hero-poster.png" "git diff --check" "git diff --exit-code --quiet -- docs/specs docs/NORTH-STAR.md"` | GATE PASSED 10/10 (`p5-gate-final.log`); workspace **570/0/2** (32 test-result lines, 2 ignored) |
| Drift sole-cause + re-pin both runners | `node Showcase/test/smoke.mjs` + `cargo test -p vrun --test smoke parity_golden_canonical_script_matches_pinned_constants -- --exact` (pre-gate, orchestrator) | PASS both: fetched 40,937,767, transcript sha `7c9f140c…` / FNV `0xa4906126db4382c4`, FB FNV `0x7c3286993036d665`; transcript diff vs pre-P5 canonical = ls size + 2 edited lines only (`p5-drift-transcript.txt`) |
| Brag assets real, sized/documented as claimed | `ffprobe` + `sha256sum docs/assets/*` (orchestrator) | hero.gif 640×480 10fps 85f **8.5s 378,820 B** `3743e5b4…`; tour.mp4 h264 **75.0s 604,537 B** `fa0fd828…`; hero-poster.png **328,289 B** `1470a25c…` (final hashes in `p5-vision.txt` addendum) |
| Visual content of assets | extracted frames + `@vision` rounds 1–3 | PASS: title card text exact; ls listing incl. `README 720` + all apps; paint scenes 1–4 content-match post-fix (scene 3 triangles, scene 4 sprite gallery); plasma full-screen (GIF banding noted, MP4 smooth); snake board legible; goodbye exact; no host chrome/compile panel in any frame. Known pre-existing x=0 first-char clip visible (P0 defect, deprioritised) |
| Exhibit unchanged by P5 page-wise | `python3 Showcase/test/screenshot.py` (gate 6) | PASS full sequence; final captures `s8-web.png` sha `3f6f093a0ee1bbf7c600db70000d89cefc239ac02039dbdecc4dd564d7177568`, plasma `ea0d74a4c398dcc0af9eb2ac7b0b99f59350d4903453d14f0eb764dd8c3312c2`, p4 `a06576f7b9e740c2b84ebc51e59c82e2794c9695074e466886e4d1f09fb1b790` (timing-dependent) |
| Scope/tag/contract integrity | gate 9+10 + parent checks | `git diff --check` PASS; specs/NORTH-STAR diff 0 lines; tag `a648f817…`; `git ls-files Showcase/dist` = 0; `MAX_STEPS` still 400,000,000 (`lib.rs:66`); no LICENSE invented; dist ignored, assets not ignored |
| Capture wipe guard | `P5_FRAMES_DIR=/var/tmp/opencode node Showcase/test/capture.mjs` (orchestrator) | refusal exit 1 ("basename must be exactly p5-frames"), sibling evidence intact |

## Signposts for the next session

- Read: `AGENTS.md` → `state/session-state.json` → this file → `docs/activeContext.md`.
- **Founder pick only next** (showcase P2–P5 complete; audit counter now 4, next
  audit at ≥10): remaining territory is the founder-gated list in Open risks.
- Do not: move the `v0.1.0` tag, change frozen contracts (ABI/OS **v1.1**, syscalls
  0–20), edit `docs/NORTH-STAR.md` (founder-owned), commit `Showcase/dist/`, raise
  `MAX_STEPS`, or claim editor persistence / in-V-OS compiling. The compile panel
  remains host-side Rust→wasm in a **halt-mode** session.
- Exhibit build: `bash OS/build.sh && bash Showcase/build.sh`; serve
  `python3 -m http.server -d Showcase/dist 8000`. Demo: `docs/DEMO.md`.
  Brag assets regen: `node Showcase/test/capture.mjs` (dist + ffmpeg + DejaVu).
- Canonical values now: fetched **40,937,767** (steps 40,937,800); transcript
  `7c9f140c…` / FNV `0xa4906126db4382c4`; framebuffer FNV `0x7c3286993036d665`;
  disk 265 sectors / 8 files; wasm **944,356 B** (`ae417b1b…`); workspace **570/0/2**.
- Evidence this session: `/var/tmp/opencode/p5-{gate,gate-final,capture,capture-run1}.log`,
  `p5-vision.txt`, `p5-drift-*.log`, shots `/var/tmp/opencode/shots/p5-*.png`.
