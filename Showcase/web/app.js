'use strict';

/*
 * Strata exhibit — the whole page is a thin reader of the `vshow` wasm module.
 *
 * The module owns the machine: RAM, devices, GPU, the kernel image and the disk image. This file
 * only (1) calls `vshow_create` once, (2) pumps `vshow_step` in short slices inside
 * requestAnimationFrame so the page stays responsive, (3) copies the framebuffer, transcript and
 * trace byte ranges out of linear memory, and (4) forwards keystrokes to `vshow_key`.
 *
 * There is no machine logic here on purpose: no timer, no scheduling, no drawing. If this page
 * shows it, the emulated machine produced it.
 */

const WIDTH = 640;
const HEIGHT = 480;
const CHUNK_STEPS = 100_000;   // smaller slices: deadline checked between slices, so slice time bounds overshoot
const PLASMA_SLICE_STEPS = 10_000; // plasma steps are far costlier per step (measured ~7ms/10k): slice must fit the 10ms STEP_MS budget so a paint lands between frames
const SNAKE_STEPS_PER_SEC = 120_000; // exhibit pacing: ~15–20k steps/turn => ~6–8 turns/sec
const SNAKE_BURST_CAP = 40_000;      // snake allowance burst cap (steps)
const STEP_MS = 10;            // emulation budget per animation frame
const RENDER_MS = 0;           // repaint every animation frame (vsync); render() is cheap when unchanged
const IDLE_MS = 1000;          // stop stepping after this long without console output
// Session cap shown by the budget meter. The cap is vshow's MAX_STEPS enforced on steps
// (vshow/src/lib.rs) while the meter numerator is fetched words; the delta is tiny
// (canonical 33) and the trace pane note already explains fetched-vs-steps. After the
// module instantiates the cap is read from its vshow_max_steps export (the single source
// of truth); the literal here is only the pre-boot placeholder index.html paints first.
// smoke.mjs pins the export value and screenshot.py pins the displayed meter text, so a
// drift in either fails the gate loudly.
let SESSION_CAP = 400_000_000;
let SESSION_CAP_BIGINT = 400_000_000n;

const $ = (id) => document.getElementById(id);
const el = {
  screen: $('screen'),
  boot: $('boot'),
  reset: $('reset'),
  state: $('state'),
  instr: $('instr'),
  fb: $('fb'),
  terminal: $('terminal'),
  trace: $('trace'),
  compileSource: $('compile-source'),
  compileRun: $('compile-run'),
  compileStatus: $('compile-status'),
  compileTranscript: $('compile-transcript'),
  compileDiag: $('compile-diag'),
  compileAsm: $('compile-asm'),
  appHint: $('app-hint'),
  editNew: $('edit-new'),
  editDump: $('edit-dump'),
};

const ctx = el.screen.getContext('2d', { alpha: false });
ctx.imageSmoothingEnabled = false;
let imageData = ctx.createImageData(WIDTH, HEIGHT);

const decoder = new TextDecoder('utf-8', { fatal: false });
const encoder = new TextEncoder();

let exportsRef = null;
let memory = null;
let wasmModule = null;        // compiled module retained from boot, for the compile-only instance
let compileInstance = null;   // lazily instantiated, compile-only instance (never boots a machine)
let compileInstancePromise = null; // in-flight compile instantiation shared by concurrent callers
let compileInFlight = false;  // re-entrancy guard: one compile run at a time
let started = false;          // has the user pressed Boot / a run button
let running = false;          // should animation frames execute steps
let sessionStatus = -1;       // last vshow status code (0 = running)
let renderedStatus = null;
let renderedStateText = null; // last text/tone written by setState (skip unchanged DOM writes)
let renderedStateTone = null;
let lastFbText = null;        // last framebuffer size text written to el.fb
let lastTraceInstr = null;    // instr count at last trace decode (skip unchanged)
let transcriptPaneText = null; // exact text last shown in el.terminal (delta-append guard)

let lastInstr = -1n;
let lastFbSample = -1;
let lastFbAt = 0;
let transcriptLen = -1;
let transcriptText = '';
let lastRender = 0;
let dirty = true;
let bootRequested = false;     // Boot clicked before the module finished instantiating
let foregroundApp = null;      // app last launched by a run button or a manual `run <app>` (quit-key choice on switch-away)
let shellLineBuffer = '';      // physical keys typed at the shell prompt while no app is foreground
let foregroundSawNonPrompt = false; // stale-clear armed: non-prompt transcript seen while an app is foreground
let editQuitConfirmPending = false; // physical Esc in tracked edit, not yet answered (confirm prompt is fb-only, edit.vl:290)
let editDumpMarkerIndex = -1;  // lastIndexOf('--- END DUMP: ') in the transcript (edit.vl:277, FD_OUT)
let editDumpFbSample = null;   // framebuffer sample of the settled dump screen
let editDumpCandidate = null;  // first sample seen after the END line; must repeat next render
let editDumpSettled = false;   // dump fb sample stable across two consecutive renders
let editDumpDismissed = false; // editor redrawn (fb sample changed) since the dump marker
const CANONICAL_APPS = ['paint', 'snake', 'plasma', 'vtext', 'gputest', 'edit']; // shell.vl:108 help order
const EDIT_DUMP_END_RE = /--- END DUMP: \d+ lines to terminal, NOT to disk \(VBFS read-only\) ---\n$/;
let idle = false;              // stopped stepping because the machine produced no output
let lastActivity = performance.now();
let sawPrompt = false;         // V-OS reached its shell at least once

const STATUS_LABEL = {
  0: ['running', 'ok'],
  1: ['halted · status 0', 'ok'],
  2: ['halted · non-zero status', 'warn'],
  3: ['unhandled trap', 'error'],
  4: ['deadlock (WFI)', 'error'],
  5: ['step budget reached', 'warn'],
  '-1': ['error', 'error'],
};

// vcompile_* status namespace (compile.rs) — distinct from STATUS_LABEL above.
const COMPILE_MAX_SOURCE_BYTES = 64 * 1024;
const COMPILE_STATUS_LABEL = {
  0: ['halted (exit 0)', 'ok'],
  1: ['compile error — see diagnostics', 'error'],
  2: ['assembly error — see diagnostics', 'error'],
  3: ['halted with non-zero status', 'warn'],
  4: ['unhandled trap', 'error'],
  5: ['step budget exhausted', 'warn'],
  6: ['deadlock (suspended)', 'error'],
  7: ['invalid input', 'error'],
  '-1': ['internal error — see diagnostics', 'error'],
};

function setState(text, tone) {
  const nextTone = tone || '';
  if (text === renderedStateText && nextTone === renderedStateTone) return;
  renderedStateText = text;
  renderedStateTone = nextTone;
  el.state.textContent = text;
  el.state.dataset.tone = nextTone;
}

function drawFrame() {
  if (!exportsRef) return;
  const len = exportsRef.vshow_fb_len();
  const ptr = exportsRef.vshow_fb_ptr();
  const fbText = len
    ? `${WIDTH} × ${HEIGHT} · ${len.toLocaleString('en-US')} B`
    : 'no session';
  if (fbText !== lastFbText) {
    el.fb.textContent = fbText;
    lastFbText = fbText;
  }
  if (!len || !ptr) return;
  // Sampled checksum over every pixel: the idle throttle below pauses only
  // when neither the transcript nor the framebuffer is making visible
  // progress. (A sparse stride was tried first and could miss small
  // framebuffer-only changes; R1 review.) The checksum runs over a
  // Uint32Array view of the guest bytes (full coverage, ~4x fewer
  // iterations); equality/change-detection semantics are unchanged. When
  // the sample is unchanged the canvas already shows these pixels, so the
  // 1.23MB copy + putImageData are skipped entirely.
  let sample = 0;
  if (len % 4 === 0 && ptr % 4 === 0) {
    const words = new Uint32Array(memory.buffer, ptr, len >>> 2);
    for (let i = 0; i < words.length; i++) {
      sample = (sample * 31 + words[i]) >>> 0;
    }
  } else {
    const bytes = new Uint8Array(memory.buffer, ptr, len);
    for (let i = 0; i < bytes.length; i += 4) {
      sample = (sample * 31 + bytes[i] + bytes[i + 1] * 3 + bytes[i + 2] * 7) >>> 0;
    }
  }
  if (sample !== lastFbSample) {
    lastFbSample = sample;
    lastFbAt = performance.now();
    if (imageData.data.length !== len) imageData = ctx.createImageData(WIDTH, HEIGHT);
    imageData.data.set(new Uint8Array(memory.buffer, ptr, len));
    ctx.putImageData(imageData, 0, 0);
  }
}

function readTranscript(force) {
  if (!exportsRef) return;
  const len = exportsRef.vshow_transcript_len();
  if (!force && len === transcriptLen) return;
  const ptr = exportsRef.vshow_transcript_ptr();
  const prevLen = transcriptLen;
  const prevText = transcriptText;
  const progressed = len !== transcriptLen;
  transcriptLen = len;
  transcriptText = len && ptr
    ? decoder.decode(new Uint8Array(memory.buffer, ptr, len))
    : '';
  if (transcriptText.includes('v-os>')) sawPrompt = true;
  if (foregroundApp === 'snake'
      && (transcriptText.match(/score: 0/g) || []).length > snakeBannerBaseline) {
    snakeBannerSeen = true;
  }
  // Activity is progress-based only: a forced re-read with no new bytes
  // must not refresh lastActivity (that would defeat the idle throttle).
  if (progressed) {
    lastActivity = performance.now();
    idle = false;
  }
  const pane = el.terminal;
  const paneTarget = transcriptText || (started ? '' : '(press Boot)');
  // Scroll is read once, before the single pane write (append or replace).
  const atBottom = pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 24;
  // Append-only fast path for the pane: transcriptText above is still the
  // full decode (all logic scans byte-identical); the pane delta is sliced
  // from that same string, so the pane ends byte-identical to a full
  // replace. Guarded to a pure append (same session prefix, pane known to
  // show prevText, single text node) — anything else (force/reset/shrink/
  // placeholder) falls back to the full replace.
  let appended = false;
  if (!force && prevLen >= 0 && len > prevLen
      && transcriptPaneText === prevText && paneTarget.startsWith(prevText)) {
    const delta = paneTarget.slice(prevText.length);
    if (pane.childNodes.length === 1 && pane.firstChild.nodeType === 3) {
      pane.firstChild.data += delta;
      appended = true;
    } else if (pane.childNodes.length === 0 && prevText === '') {
      pane.appendChild(document.createTextNode(delta));
      appended = true;
    }
  }
  if (!appended) pane.textContent = paneTarget;
  transcriptPaneText = paneTarget;
  if (atBottom) pane.scrollTop = pane.scrollHeight;
}

function readTrace() {
  if (!exportsRef) return;
  // Trace content is a pure function of steps executed: unchanged instr
  // count since the last decode means the pane text is already current.
  const instrCount = exportsRef.vshow_instr_count();
  if (instrCount === lastTraceInstr) return;
  lastTraceInstr = instrCount;
  const len = exportsRef.vshow_trace_len();
  const ptr = exportsRef.vshow_trace_ptr();
  const text = len && ptr ? decoder.decode(new Uint8Array(memory.buffer, ptr, len)) : '';
  // Show whole lines only: the pane is sized for ten rows, so a scrolled box never clips one.
  // The ring's formatted length is constant once full, so a length check
  // would freeze the pane on the first 32 steps; the instr-count gate above
  // is what skips re-reads, and it changes on every executed step.
  const lines = text.split('\n').filter((line) => line.length > 0).slice(-10);
  const next = lines.length ? lines.join('\n') : '(no steps yet)';
  if (next !== el.trace.textContent) el.trace.textContent = next;
}

function updateStatus() {
  if (!exportsRef) return;
  const count = exportsRef.vshow_instr_count();
  if (count !== lastInstr) {
    const pct = Math.min(100, Number((count * 100n) / SESSION_CAP_BIGINT));
    el.instr.textContent =
      `${count.toLocaleString('en-US')} / ${SESSION_CAP.toLocaleString('en-US')} · ${pct}% used`;
    lastInstr = count;
  }
  if (sessionStatus === 0) {
    if (!started) setState('ready · press Boot', 'ok');
    else if (idle) setState('waiting for input · stepping paused', 'ok');
    else setState('running', 'ok');
    return;
  }
  const [label, tone] = STATUS_LABEL[sessionStatus] || ['unknown', 'warn'];
  setState(label, tone);
}

// One hint line under the canvas, verb-first, keys verified against OS/apps/*.vl.
const APP_HINTS = {
  paint: '1-4 picture · Q back',
  snake: 'WASD move · Q back',
  plasma: 'Q back',
  edit: 'F2 new · F4 dump · Esc quit',
  gputest: 'One-shot GPU test — back at prompt',
  vtext: 'Space next page · Q back',
};

function updateAppHint() {
  if (!el.appHint) return;
  el.appHint.textContent = (foregroundApp && APP_HINTS[foregroundApp])
    || 'Type help, or click Run';
}

let snakeBannerBaseline = 0;
let snakeBannerSeen = false;

function setForegroundApp(app) {
  foregroundApp = app;
  if (app === 'snake') {
    // Pace only once this launch prints its first score (after the board
    // submit): the spawn copy, banner and board-record building before
    // it make no visible progress for long stretches and must run at
    // full speed (the idle throttle would freeze them at governor rate,
    // and the banner alone precedes the expensive board draw).
    // Baseline-count handles repeat launches, since the transcript is
    // cumulative.
    snakeBannerBaseline = (transcriptText.match(/score: 0/g) || []).length;
    snakeBannerSeen = false;
  }
  foregroundSawNonPrompt = false;
  if (app === null) {
    shellLineBuffer = '';
    editQuitConfirmPending = false;
  }
  updateAppHint();
}

function updateForegroundFromTranscript() {
  if (!foregroundApp) return;
  if (!atShellPrompt()) {
    foregroundSawNonPrompt = true; // arm: the app really ran past the prompt
  } else if (foregroundSawNonPrompt) {
    setForegroundApp(null); // app exited and the shell prompt returned: drop stale tracking
  }
}

function editDumpTailShowing() {
  return editDumpMarkerIndex >= 0 && EDIT_DUMP_END_RE.test(transcriptText) && !editDumpDismissed;
}

function editDumpInProgress() {
  // BEGIN marker seen but its END line not yet: the dump is still printing
  // and edit has not blocked on its any-key read yet — equally off-limits.
  return transcriptText.lastIndexOf('--- EDIT DUMP') > transcriptText.lastIndexOf('--- END DUMP: ');
}

function editDumpActive() {
  return editDumpInProgress() || editDumpTailShowing();
}

function updateEditDumpState() {
  const idx = transcriptText.lastIndexOf('--- END DUMP: ');
  if (idx !== editDumpMarkerIndex) {
    editDumpMarkerIndex = idx;
    editDumpDismissed = false;
    editDumpFbSample = null;
    editDumpCandidate = null;
    editDumpSettled = false;
    // A new dump supersedes any Esc-mirror confirm state: an Esc pressed
    // before this dump's BEGIN rendered was consumed as the dump's any-key,
    // not as a quit-confirm entry, so a later switch must not take y-only.
    editQuitConfirmPending = false;
    return;
  }
  if (idx < 0) return;
  if (!editDumpSettled) {
    // Capture the dump screen only once the full END line is in the
    // transcript, and only when the sample repeats on the next render, so
    // the trailing fb-only "Press any key to return to editor" (edit.vl:280)
    // is in and printing-time fb changes cannot be mistaken for dismissal.
    if (!EDIT_DUMP_END_RE.test(transcriptText)) return;
    if (editDumpCandidate === lastFbSample) {
      editDumpFbSample = lastFbSample;
      editDumpSettled = true;
    } else {
      editDumpCandidate = lastFbSample;
    }
    return;
  }
  if (!editDumpDismissed && editDumpFbSample !== null && lastFbSample !== editDumpFbSample
      && EDIT_DUMP_END_RE.test(transcriptText)) {
    editDumpDismissed = true; // dismissal repaints the editor (edit.vl:282 paint(null), fb-only)
    editQuitConfirmPending = false; // dismissal key was consumed by the dump, never a confirm answer
  }
}

function render(force) {
  drawFrame();
  readTranscript(force);
  updateForegroundFromTranscript();
  updateEditDumpState();
  readTrace();
  updateStatus();
  renderedStatus = sessionStatus;
  dirty = false;
}

function atShellPrompt() {
  return transcriptText.endsWith('v-os> ');
}

function lastLine() {
  const index = transcriptText.lastIndexOf('\n');
  return index === -1 ? transcriptText : transcriptText.slice(index + 1);
}

function shellPromptRemainder() {
  // Net typed characters on the current prompt line, or -1 when the last
  // transcript line is not a shell prompt line. The shell echoes each
  // backspace as `\b`, space, `\b` (shell.vl read_line), so a cleared line
  // leaves that echo tail in the transcript and atShellPrompt() can never
  // match again — simulate the echo stream instead: printable bytes push,
  // `\b` pops. Zero means the machine is sitting at an empty prompt.
  const line = lastLine();
  if (!line.startsWith('v-os> ')) return -1;
  let depth = 0;
  for (const ch of line.slice(6)) {
    if (ch === '\b') depth = Math.max(0, depth - 1);
    else depth += 1;
  }
  return depth;
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

let runGeneration = 0;

function resetMachine() {
  runGeneration++; // cancel any pending run-button sequence
  setForegroundApp(null);
  editDumpMarkerIndex = -1;
  editDumpFbSample = null;
  editDumpCandidate = null;
  editDumpSettled = false;
  editDumpDismissed = false;
  if (!exportsRef) return;
  sessionStatus = exportsRef.vshow_reset();
  started = false;
  running = false;
  idle = false;
  sawPrompt = false;
  lastActivity = performance.now();
  transcriptLen = -1;
  lastInstr = -1n;
  lastFbSample = -1;
  lastFbAt = performance.now();
  el.terminal.textContent = '(press Boot)';
  transcriptPaneText = '(press Boot)';
  lastTraceInstr = null;
  el.trace.textContent = '(no steps yet)';
  render(true);
  if (sessionStatus !== 0) {
    started = true; // let the transcript pane show the boot diagnostic
    running = false;
    render(true);
  }
}

function ensureSession() {
  if (!exportsRef) {
    bootRequested = true;
    return;
  }
  if (sessionStatus !== 0) resetMachine();
  started = true;
  running = sessionStatus === 0;
  idle = false;
  lastActivity = performance.now();
  dirty = true;
}

let snakeCredit = SNAKE_BURST_CAP;
let snakeCreditAt = performance.now();

function stepFrame() {
  if (!running || sessionStatus !== 0) return;
  const began = performance.now();
  if (foregroundApp === 'snake' && snakeBannerSeen) {
    // Exhibit pacing (page-side only, never guest-visible): accrue step
    // credit from elapsed wall time so turns advance at human speed.
    const now = performance.now();
    const elapsed = now - snakeCreditAt;
    if (elapsed > 0) {
      snakeCredit = Math.min(
        SNAKE_BURST_CAP, snakeCredit + elapsed * SNAKE_STEPS_PER_SEC / 1000);
      snakeCreditAt = now;
    }
    while (running && sessionStatus === 0 && snakeCredit >= 1
        && performance.now() - began < STEP_MS) {
      const chunk = Math.min(CHUNK_STEPS, Math.floor(snakeCredit));
      if (chunk < 1) break;
      snakeCredit -= chunk;
      sessionStatus = exportsRef.vshow_step(chunk);
      if (sessionStatus !== 0) {
        running = false;
        dirty = true;
      }
    }
    dirty = true;
    return;
  }
  const slice = foregroundApp === 'plasma' ? PLASMA_SLICE_STEPS : CHUNK_STEPS;
  while (running && sessionStatus === 0 && performance.now() - began < STEP_MS) {
    sessionStatus = exportsRef.vshow_step(slice);
    if (sessionStatus !== 0) {
      running = false;
      // Paint the terminal state immediately, even mid-frame.
      dirty = true;
    }
  }
  dirty = true;
}

function loop(now) {
  requestAnimationFrame(loop);
  if (!exportsRef) return;
  // Pause only when the machine is making no visible progress: neither the
  // transcript nor the framebuffer has changed for IDLE_MS. This covers the
  // shell prompt and apps blocked silently on a key (paint), while snake
  // turns and plasma frames keep changing the framebuffer and never pause.
  // (A prompt-only rule was tried first and burned the 400M step budget
  // while a silent app sat open; see the P1 screenshot-sequence gate.)
  if (running && sessionStatus === 0 && sawPrompt && !idle && now - Math.max(lastActivity, lastFbAt) > IDLE_MS) {
    idle = true;  // waiting on input: pause the clock instead of burning the step budget
    dirty = true;
  }
  if (!idle) stepFrame();
  if (now - lastRender >= RENDER_MS || (dirty && !running && renderedStatus !== sessionStatus)) {
    lastRender = now;
    render(false);
  }
}

function keyBytes(event) {
  // Ctrl+S / Ctrl+N are browser-reserved (save / new window): never map them.
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  switch (event.key) {
    case 'F2': return [14]; // editor new scratch (edit.vl byte 14)
    case 'F4': return [19]; // editor dump (edit.vl byte 19)
    case 'Enter': return [10];
    case 'Backspace': return [8];
    case 'Tab': return [9];
    case 'Escape': return [27];
    case 'ArrowUp': return [27, 91, 65];
    case 'ArrowDown': return [27, 91, 66];
    case 'ArrowRight': return [27, 91, 67];
    case 'ArrowLeft': return [27, 91, 68];
    default: break;
  }
  if (event.key.length === 1) {
    const code = event.key.charCodeAt(0);
    if (code >= 0x20 && code <= 0x7e) return [code];
  }
  return null;
}

function trackPhysicalKey(event, bytes) {
  // Physical keys only: button-injected keys go straight to vshow_key and
  // never pass through here, so they cannot double-set the tracking below.
  if (foregroundApp === 'edit') {
    if (editQuitConfirmPending) {
      editQuitConfirmPending = false; // this key is the pending confirm's answer
    } else if (event.key === 'Escape' && !editDumpActive()) {
      // edit.vl's Esc path (380-397) enters quit_flow: unmodified exits at
      // once (the prompt-return stale-clear then drops this flag), modified
      // blocks on the confirm prompt. That prompt is painted to FD_ERR
      // (edit.vl:290 -> paint -> eputs), so it never reaches the transcript
      // (libv.vl FD_ERR is fb-only); the physical Esc is the page-side signal.
      editQuitConfirmPending = true;
    }
    return; // keys typed while an app is foreground never touch the shell buffer
  }
  if (foregroundApp || sessionStatus !== 0) return;
  if (bytes.length !== 1) return; // escape sequences (arrows etc.) never pollute the buffer
  if (bytes[0] === 10) { // Enter: parse the trimmed line, then reset the buffer
    const tokens = shellLineBuffer.trim().split(/\s+/).filter(Boolean);
    shellLineBuffer = '';
    // Mirror shell.vl: run_app strips one leading '/' from the app name
    // (421-434) and ignores any extra args after it (run: 513-518; bare
    // <app> alias: 525-526), so the first app token decides.
    const appOf = (token) => (token.startsWith('/') ? token.slice(1) : token);
    if (tokens.length >= 2 && tokens[0] === 'run' && CANONICAL_APPS.includes(appOf(tokens[1]))) {
      setForegroundApp(appOf(tokens[1]));
    } else if (tokens.length >= 1 && CANONICAL_APPS.includes(appOf(tokens[0]))) {
      setForegroundApp(appOf(tokens[0])); // bare <app> is the shell's `run` alias (shell.vl:525-526)
    } else if (tokens.length === 1 && tokens[0] === 'exit') {
      setForegroundApp(null);
    }
    return;
  }
  if (bytes[0] === 8) { // Backspace pops one buffered character
    shellLineBuffer = shellLineBuffer.slice(0, -1);
    return;
  }
  if (bytes[0] >= 0x20 && bytes[0] <= 0x7e) {
    shellLineBuffer += String.fromCharCode(bytes[0]);
  }
}

async function bootPage() {
  try {
    let result;
    try {
      result = await WebAssembly.instantiateStreaming(fetch('vshow.wasm'), {});
    } catch (_streamingError) {
      // Some static servers answer .wasm with the wrong MIME type; plain bytes always work.
      const response = await fetch('vshow.wasm');
      if (!response.ok) throw new Error(`vshow.wasm: HTTP ${response.status}`);
      result = await WebAssembly.instantiate(await response.arrayBuffer(), {});
    }
    wasmModule = result.module;
    exportsRef = result.instance.exports;
    memory = exportsRef.memory;
    if (typeof exportsRef.vshow_max_steps === 'function') {
      const cap = exportsRef.vshow_max_steps();
      if (cap > 0n) {
        SESSION_CAP = Number(cap);
        SESSION_CAP_BIGINT = cap;
        lastInstr = -1n; // force the meter to repaint with the module-sourced cap
      }
    }
    sessionStatus = exportsRef.vshow_create(0, 0, 0, 0);
    started = false;
    running = false;
    render(true);
    requestAnimationFrame(loop);
    if (bootRequested) {
      bootRequested = false;
      ensureSession();
    }
    if (pendingRunApp) {
      const app = pendingRunApp;
      pendingRunApp = null;
      const button = document.querySelector(`button[data-run="${app}"]`);
      if (button) button.click(); // replay through the normal handler
    }
  } catch (error) {
    setState('failed to load', 'error');
    el.terminal.textContent = `Could not start the machine: ${error.message}\n`;
  }
}

el.boot.addEventListener('click', () => {
  ensureSession();
  el.screen.focus({ preventScroll: true });
});

el.reset.addEventListener('click', () => {
  resetMachine();
});

let runPending = false;
let pendingRunApp = null;

async function waitForShellPrompt(timeoutMs, generation) {
  const deadline = performance.now() + timeoutMs;
  while (performance.now() < deadline) {
    if (generation !== runGeneration || sessionStatus !== 0) return false;
    // Keep stepping while polling: a foreground app blocked on a key is
    // idle-paused, and without resuming it would never consume the quit
    // key below — the prompt could never arrive. lastActivity is NOT
    // refreshed here: render() bumps it only on transcript/framebuffer
    // progress, so idle-throttle ageing stays honest while polling.
    running = sessionStatus === 0;
    idle = false;
    dirty = true;
    render(false);
    if (atShellPrompt()) return true;
    await sleep(120);
  }
  render(false);
  return atShellPrompt();
}

async function waitForEditDumpDismissed(timeoutMs, generation) {
  // Poll for the editor redraw that follows a dump dismissal (edit.vl:281-282:
  // sys_read_key returns, then paint(null)). The redraw is fb-only, so the
  // page-side signal is the framebuffer sample changing from the settled dump
  // screen (updateEditDumpState) — the dump screen itself is static while
  // edit blocks on the key. Sends nothing: a stray 'y' here would be consumed
  // by the dump as its any-key, then inserted into the RAM buffer.
  const deadline = performance.now() + timeoutMs;
  while (performance.now() < deadline) {
    if (generation !== runGeneration || sessionStatus !== 0) return false;
    running = sessionStatus === 0;
    idle = false;
    dirty = true;
    render(false);
    if (editDumpInProgress()) { await sleep(120); continue; } // still printing: yield so rAF can step the machine to dump completion (continuing without awaiting would busy-spin and freeze stepping)
    if (editDumpDismissed || !EDIT_DUMP_END_RE.test(transcriptText)) return true;
    await sleep(120);
  }
  render(false);
  return !editDumpInProgress()
    && (editDumpDismissed || !EDIT_DUMP_END_RE.test(transcriptText));
}

for (const button of document.querySelectorAll('button[data-run]')) {
  button.addEventListener('click', async () => {
    if (runPending) return;
    if (!exportsRef) {
      // Module still loading: remember the intent and replay it on boot
      // (bootPage re-clicks the button once exports exist).
      pendingRunApp = button.dataset.run;
      ensureSession();
      return;
    }
    ensureSession();
    if (sessionStatus !== 0 || !exportsRef) return;
    runPending = true;
    const generation = runGeneration;
    try {
      el.screen.focus({ preventScroll: true });
      started = true;
      running = true;
      idle = false;
      lastActivity = performance.now();
      dirty = true;
      button.blur();

      // Phase A: the shell may already be at its prompt. Before the first
      // prompt the machine is still booting, so wait much longer — sending
      // 'q' into the boot stream would corrupt the queued run line.
      let prompt = await waitForShellPrompt(sawPrompt ? 600 : 60000, generation);
      if (generation !== runGeneration) return;

      // Phase B: a foreground app may be running (and swallowing the typed
      // `run ...` line into itself); ask it to quit, then wait for the shell.
      if (!prompt) {
        // Quit keys differ per foreground app. 'q' (113) quits
        // paint/plasma/snake/vtext (gputest self-exits), but edit consumes
        // 'q' as inserted text: edit.vl's Esc path quits at once when
        // unmodified (bare-Esc quit_flow, 394-397; or a following byte,
        // 411-416), and when modified consumes the following byte as the
        // discard-confirm ('y' quits, anything else cancels — harmless when
        // unmodified). Send Esc then 'y' back-to-back in one synchronous
        // loop, never with a delay between them, so edit's short poll window
        // sees 'y' as the confirm byte. Manual `run <app>` launches are
        // tracked too (trackPhysicalKey), and the stale-clear drops tracking
        // once the prompt returns after an app exits.
        let shellForeground = false;
        if (foregroundApp === 'edit') {
          render(false);
          if (editDumpActive()) {
            // F4 dump is showing (transcript tail is edit.vl's END DUMP
            // line): Esc would be consumed as the dump's any-key and the
            // following 'y' inserted into the RAM buffer. Send nothing and
            // poll for the dismissal redraw within the Phase-B timeout; on
            // timeout abort the switch fail-safe (inject nothing).
            const dismissed = await waitForEditDumpDismissed(20000, generation);
            if (generation !== runGeneration) return;
            if (!dismissed) return;
          }
          if (atShellPrompt()) {
            prompt = true;
          } else if (editQuitConfirmPending) {
            // The editor is already blocked on its discard-confirm prompt:
            // answer it with 'y' only — a preceding Esc would cancel the
            // confirm and the 'y' would land in the buffer as text.
            exportsRef.vshow_key(121); // 'y'
            editQuitConfirmPending = false;
          } else {
            for (const byte of [27, 121]) exportsRef.vshow_key(byte); // Esc, then 'y'
          }
        } else if (foregroundApp === null) {
          render(false);
          if (shellPromptRemainder() >= 0) {
            // Shell is foreground (empty or partial prompt line): a quit key
            // would only append to the line, and the prompt can never return
            // while the shell awaits Enter — skip the send and the 20 s wait
            // (polling there just burns the step budget) and fall through to
            // the Phase-C settle loop below.
            shellForeground = true;
          } else {
            exportsRef.vshow_key(113); // 'q' (unknown/boot state, as before)
          }
        } else {
          exportsRef.vshow_key(113); // 'q'
        }
        if (!prompt && !shellForeground) {
          // Bounded post-quit poll, local to Phase B (waitForShellPrompt keeps
          // its exact-prompt semantics): also stop when the shell line itself
          // is showing (shellPromptRemainder() >= 0). The unmodified-edit
          // couplet can leak its 'y' to the shell (bare Esc exits edit at
          // once, edit.vl:394-397), leaving remainder 1 — stop polling there
          // and let Phase C clear it instead of burning the full 20 s.
          const deadline = performance.now() + 20000;
          while (performance.now() < deadline) {
            if (generation !== runGeneration || sessionStatus !== 0) break;
            running = sessionStatus === 0;
            idle = false;
            dirty = true;
            render(false);
            const remainder = shellPromptRemainder();
            if (atShellPrompt() || remainder === 0) { prompt = true; break; }
            if (remainder > 0) break; // shell line showing: Phase C settles it
            await sleep(120);
          }
          if (!prompt) {
            render(false);
            prompt = atShellPrompt() || shellPromptRemainder() === 0;
          }
        }
      }
      if (generation !== runGeneration) return;

      // Phase C: the quit key may have been queued at the shell as a partial
      // line (`v-os> q`); clear the typed remainder with backspaces. Bounded
      // settle loop: re-snapshot the prompt line, send the needed backspaces,
      // step/wait, and re-check until the line is clear or the budget ends.
      if (!prompt) {
        const deadline = performance.now() + 3000;
        for (let attempt = 0; attempt < 10 && !prompt && performance.now() < deadline; attempt++) {
          render(false);
          const remainder = shellPromptRemainder();
          if (remainder === 0) {
            prompt = true; // empty prompt line (raw tail may be backspace echoes)
            break;
          }
          if (remainder < 0) break;
          for (let i = 0; i < remainder; i++) exportsRef.vshow_key(8);
          shellLineBuffer = '';
          await waitForShellPrompt(
            Math.min(400, Math.max(0, deadline - performance.now())), generation);
        }
      }
      if (generation !== runGeneration) return;

      // Inject nothing unless the shell prompt is really showing: typing
      // into a foreground app would corrupt it instead of running the app.
      // After a Phase-C clear the transcript tail is backspace echoes, so
      // accept a net-empty prompt line as showing too.
      if (!prompt || !(atShellPrompt() || shellPromptRemainder() === 0)) return;
      const line = `run ${button.dataset.run}\n`;
      for (const byte of encoder.encode(line)) exportsRef.vshow_key(byte);
      setForegroundApp(button.dataset.run);
      started = true;
      running = true;
      dirty = true;
    } finally {
      runPending = false;
    }
  });
}

function readCompileText(ptrFn, lenFn, mem) {
  const len = lenFn();
  if (!len) return '';
  const ptr = ptrFn();
  if (!ptr) return '';
  // Always build the view from the current memory.buffer: a grow (ours or the
  // module's, during vcompile_run) detaches the previous ArrayBuffer.
  return decoder.decode(new Uint8Array(mem.buffer, ptr, len));
}

// Lazily instantiates a separate compile-only instance from the module retained
// at boot. It never calls vshow_create, so a compile-side trap/abort or memory
// growth cannot poison the machine instance.
async function ensureCompileInstance() {
  if (!compileInstance) {
    if (!compileInstancePromise) {
      compileInstancePromise = (async () => {
        // instantiate(Module) resolves to the Instance itself (unlike the
        // instantiate(bytes) form, which resolves to {instance, module}).
        compileInstance = await WebAssembly.instantiate(wasmModule, {});
        return compileInstance;
      })();
    }
    compileInstance = await compileInstancePromise;
  }
  return compileInstance;
}

async function runCompileSnippet() {
  if (compileInFlight) return;
  compileInFlight = true;
  try {
    el.compileRun.blur();
    if (!exportsRef || !wasmModule || typeof exportsRef.vcompile_run !== 'function') {
      el.compileStatus.textContent = 'module not loaded yet — try again in a moment';
      el.compileStatus.dataset.tone = 'warn';
      return;
    }
    const bytes = encoder.encode(el.compileSource.value);
    if (bytes.length > COMPILE_MAX_SOURCE_BYTES) {
      el.compileStatus.textContent =
        `invalid input — source too large: ${bytes.length} bytes (max ${COMPILE_MAX_SOURCE_BYTES})`;
      el.compileStatus.dataset.tone = COMPILE_STATUS_LABEL[7][1];
      el.compileDiag.textContent =
        `source too large: ${bytes.length} bytes (max ${COMPILE_MAX_SOURCE_BYTES})\n`;
      el.compileTranscript.textContent = '(no output)';
      el.compileAsm.textContent = '(no assembly)';
      return;
    }

    el.compileStatus.textContent = 'compiling and running…';
    el.compileStatus.dataset.tone = '';

    let status;
    let compileExports;
    let compileMemory;
    try {
      const instance = await ensureCompileInstance();
      compileExports = instance.exports;
      compileMemory = compileExports.memory;
      // Mirror compile-smoke.mjs: fresh scratch pages at the end of exported
      // memory, grown from JS first so the module allocator can only extend
      // memory beyond them, never into them.
      const ptr = compileMemory.buffer.byteLength;
      compileMemory.grow(Math.ceil(bytes.length / 65536) + 1);
      new Uint8Array(compileMemory.buffer, ptr, bytes.length).set(bytes);
      status = compileExports.vcompile_run(ptr, bytes.length);
    } catch (error) {
      // Discard the compile instance so the next run respawns clean; the
      // machine instance is untouched.
      compileInstance = null;
      compileInstancePromise = null;
      el.compileStatus.textContent = 'internal error — see diagnostics';
      el.compileStatus.dataset.tone = 'error';
      el.compileDiag.textContent = `${error && error.message ? error.message : error}\n`;
      el.compileTranscript.textContent = '(no output)';
      el.compileAsm.textContent = '(no assembly)';
      return;
    }

    // vcompile_run may have grown (and detached) memory: re-read memory.buffer
    // via the fresh `memory` export before decoding any ptr/len buffers.
    compileMemory = compileExports.memory;
    const [label, tone] = COMPILE_STATUS_LABEL[status] || [`status ${status}`, 'warn'];
    el.compileStatus.textContent =
      `${label} · ${String(compileExports.vcompile_instr_count())} instructions`;
    el.compileStatus.dataset.tone = tone;

    const diag = readCompileText(compileExports.vcompile_diag_ptr, compileExports.vcompile_diag_len, compileMemory);
    const asm = readCompileText(compileExports.vcompile_asm_ptr, compileExports.vcompile_asm_len, compileMemory);
    const transcript = readCompileText(
      compileExports.vcompile_transcript_ptr,
      compileExports.vcompile_transcript_len,
      compileMemory,
    );
    el.compileTranscript.textContent = transcript || '(no output)';
    el.compileDiag.textContent = diag || '(no diagnostics)';
    el.compileAsm.textContent = asm || '(no assembly)';
  } finally {
    compileInFlight = false;
  }
}

el.compileRun.addEventListener('click', () => { void runCompileSnippet(); });

el.screen.addEventListener('click', () => {
  el.screen.focus({ preventScroll: true });
});

// Same send/wake path as physical keys, minus trackPhysicalKey: button-
// injected bytes go straight to vshow_key (see trackPhysicalKey comment).
function sendKeyBytes(bytes) {
  if (!exportsRef || !started) return;
  for (const byte of bytes) exportsRef.vshow_key(byte);
  if (sessionStatus === 0) {
    running = true;
    idle = false;
    lastActivity = performance.now();
    dirty = true;
  }
}

if (el.editNew) {
  el.editNew.addEventListener('click', () => {
    sendKeyBytes([14]); // F2: editor new scratch
    el.screen.focus({ preventScroll: true });
  });
}
if (el.editDump) {
  el.editDump.addEventListener('click', () => {
    sendKeyBytes([19]); // F4: editor dump
    el.screen.focus({ preventScroll: true });
  });
}

updateAppHint();

window.addEventListener('keydown', (event) => {
  // Typing in the compile panel (above all the source textarea) edits text —
  // it must never reach the emulated keyboard or be swallowed by it.
  const target = event.target;
  if (target && typeof target.closest === 'function' && target.closest('#compile')) return;
  if (!exportsRef || !started) return;
  const bytes = keyBytes(event);
  if (!bytes) return;
  event.preventDefault();
  for (const byte of bytes) exportsRef.vshow_key(byte);
  trackPhysicalKey(event, bytes);
  if (sessionStatus === 0) {
    running = true;
    idle = false;
    lastActivity = performance.now();
    dirty = true;
  }
});

// Deep-link autostart (?app=plasma, used by the Programs-page cards): validate
// against the canonical app list, then replay through the normal pre-load
// pending-run path (bootPage re-clicks the button once the module is ready).
// Missing/unknown values are ignored — plain index.html behaves as before.
const autostartApp = new URLSearchParams(location.search).get('app');
if (autostartApp && CANONICAL_APPS.includes(autostartApp)) {
  pendingRunApp = autostartApp;
  bootRequested = true;
}

bootPage();
