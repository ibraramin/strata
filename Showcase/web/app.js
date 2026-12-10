'use strict';

/*
 * VL Stack exhibit — the whole page is a thin reader of the `vshow` wasm module.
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
const CHUNK_STEPS = 500_000;   // ~15–25 ms of emulation per call
const STEP_MS = 28;            // emulation budget per animation frame
const RENDER_MS = 60;          // repaint at most ~16 Hz
const IDLE_MS = 1000;          // stop stepping after this long without console output
// Session cap shown by the budget meter. The cap is vshow's MAX_STEPS enforced on steps
// (vshow/src/lib.rs:66,140) while the meter numerator is fetched words; the delta is tiny
// (canonical 33) and the trace pane note already explains fetched-vs-steps.
const SESSION_CAP = 400_000_000;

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
};

const ctx = el.screen.getContext('2d', { alpha: false });
ctx.imageSmoothingEnabled = false;
let imageData = ctx.createImageData(WIDTH, HEIGHT);

const decoder = new TextDecoder('utf-8', { fatal: false });
const encoder = new TextEncoder();

let exportsRef = null;
let memory = null;
let started = false;          // has the user pressed Boot / a run button
let running = false;          // should animation frames execute steps
let sessionStatus = -1;       // last vshow status code (0 = running)
let renderedStatus = null;

let lastInstr = -1n;
let lastFbSample = -1;
let lastFbAt = 0;
let transcriptLen = -1;
let transcriptText = '';
let lastRender = 0;
let dirty = true;
let bootRequested = false;     // Boot clicked before the module finished instantiating
let foregroundApp = null;      // app last launched by a run button (quit-key choice on switch-away)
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
  el.state.textContent = text;
  el.state.dataset.tone = tone || '';
}

function drawFrame() {
  if (!exportsRef) return;
  const len = exportsRef.vshow_fb_len();
  const ptr = exportsRef.vshow_fb_ptr();
  el.fb.textContent = len
    ? `${WIDTH} × ${HEIGHT} · ${len.toLocaleString('en-US')} B`
    : 'no session';
  if (!len || !ptr) return;
  if (imageData.data.length !== len) imageData = ctx.createImageData(WIDTH, HEIGHT);
  imageData.data.set(new Uint8Array(memory.buffer, ptr, len));
  ctx.putImageData(imageData, 0, 0);
  // Sampled checksum over every pixel: the idle throttle below pauses only
  // when neither the transcript nor the framebuffer is making visible
  // progress. (A sparse stride was tried first and could miss small
  // framebuffer-only changes; R1 review.)
  let sample = 0;
  for (let i = 0; i < imageData.data.length; i += 4) {
    sample = (sample * 31 + imageData.data[i] + imageData.data[i + 1] * 3 + imageData.data[i + 2] * 7) >>> 0;
  }
  if (sample !== lastFbSample) {
    lastFbSample = sample;
    lastFbAt = performance.now();
  }
}

function readTranscript(force) {
  if (!exportsRef) return;
  const len = exportsRef.vshow_transcript_len();
  if (!force && len === transcriptLen) return;
  const ptr = exportsRef.vshow_transcript_ptr();
  transcriptLen = len;
  transcriptText = len && ptr
    ? decoder.decode(new Uint8Array(memory.buffer, ptr, len))
    : '';
  if (transcriptText.includes('v-os>')) sawPrompt = true;
  lastActivity = performance.now();
  idle = false;
  const pane = el.terminal;
  const atBottom = pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 24;
  pane.textContent = transcriptText || (started ? '' : '(press Boot)');
  if (atBottom) pane.scrollTop = pane.scrollHeight;
}

function readTrace() {
  if (!exportsRef) return;
  const len = exportsRef.vshow_trace_len();
  const ptr = exportsRef.vshow_trace_ptr();
  const text = len && ptr ? decoder.decode(new Uint8Array(memory.buffer, ptr, len)) : '';
  // Show whole lines only: the pane is sized for ten rows, so a scrolled box never clips one.
  // The ring is always re-read: its formatted length is constant once full, so a length check
  // would freeze the pane on the first 32 steps.
  const lines = text.split('\n').filter((line) => line.length > 0).slice(-10);
  const next = lines.length ? lines.join('\n') : '(no steps yet)';
  if (next !== el.trace.textContent) el.trace.textContent = next;
}

function updateStatus() {
  if (!exportsRef) return;
  const count = exportsRef.vshow_instr_count();
  if (count !== lastInstr) {
    const pct = Math.min(100, Number(count / 4_000_000n));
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

function render(force) {
  drawFrame();
  readTranscript(force);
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

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

let runGeneration = 0;

function resetMachine() {
  runGeneration++; // cancel any pending run-button sequence
  foregroundApp = null;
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

function stepFrame() {
  if (!running || sessionStatus !== 0) return;
  const began = performance.now();
  while (running && sessionStatus === 0 && performance.now() - began < STEP_MS) {
    sessionStatus = exportsRef.vshow_step(CHUNK_STEPS);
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
  if (event.ctrlKey && !event.metaKey && !event.altKey && event.key.length === 1) {
    const lowered = event.key.toLowerCase();
    if (lowered === 's') return [19]; // Ctrl+S: editor dump
    if (lowered === 'n') return [14]; // Ctrl+N: editor new scratch
  }
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  switch (event.key) {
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
    exportsRef = result.instance.exports;
    memory = exportsRef.memory;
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
    // key below — the prompt could never arrive.
    running = sessionStatus === 0;
    idle = false;
    lastActivity = performance.now();
    dirty = true;
    render(false);
    if (atShellPrompt()) return true;
    await sleep(120);
  }
  render(false);
  return atShellPrompt();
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
        // 'q' as inserted text: edit.vl's Esc path (411-421) quits when
        // unmodified, and when modified consumes the following byte as the
        // discard-confirm ('y' quits, anything else cancels — harmless when
        // unmodified). Send Esc then 'y' back-to-back in one synchronous
        // loop, never with a delay between them, so edit's short poll window
        // sees 'y' as the confirm byte. Residual: an app started by typing
        // `run edit` manually in the terminal is not tracked in
        // foregroundApp, so switch-away then fails safe (times out, injects
        // nothing) rather than corrupting the editor.
        if (foregroundApp === 'edit') {
          for (const byte of [27, 121]) exportsRef.vshow_key(byte); // Esc, then 'y'
        } else {
          exportsRef.vshow_key(113); // 'q'
        }
        prompt = await waitForShellPrompt(20000, generation);
      }
      if (generation !== runGeneration) return;

      // Phase C: the quit key may have been queued at the shell as a partial
      // line (`v-os> q`); clear the typed remainder with backspaces.
      if (!prompt) {
        const partial = lastLine();
        if (partial.startsWith('v-os>')) {
          const backspaces = Math.max(0, partial.length - 6); // chars past 'v-os> '
          for (let i = 0; i < backspaces; i++) exportsRef.vshow_key(8);
          prompt = await waitForShellPrompt(3000, generation);
        }
      }
      if (generation !== runGeneration) return;

      // Inject nothing unless the shell prompt is really showing: typing
      // into a foreground app would corrupt it instead of running the app.
      if (!prompt || !atShellPrompt()) return;
      const line = `run ${button.dataset.run}\n`;
      for (const byte of encoder.encode(line)) exportsRef.vshow_key(byte);
      foregroundApp = button.dataset.run;
      started = true;
      running = true;
      dirty = true;
    } finally {
      runPending = false;
    }
  });
}

function readCompileText(ptrFn, lenFn) {
  const len = lenFn();
  if (!len) return '';
  const ptr = ptrFn();
  if (!ptr) return '';
  // Always build the view from the current memory.buffer: a grow (ours or the
  // module's, during vcompile_run) detaches the previous ArrayBuffer.
  return decoder.decode(new Uint8Array(memory.buffer, ptr, len));
}

function runCompileSnippet() {
  el.compileRun.blur();
  if (!exportsRef || !memory || typeof exportsRef.vcompile_run !== 'function') {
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
  try {
    // Mirror compile-smoke.mjs: fresh scratch pages at the end of exported
    // memory, grown from JS first so the module allocator can only extend
    // memory beyond them, never into them.
    const ptr = memory.buffer.byteLength;
    memory.grow(Math.ceil(bytes.length / 65536) + 1);
    new Uint8Array(memory.buffer, ptr, bytes.length).set(bytes);
    status = exportsRef.vcompile_run(ptr, bytes.length);
  } catch (error) {
    el.compileStatus.textContent = 'internal error — see diagnostics';
    el.compileStatus.dataset.tone = 'error';
    el.compileDiag.textContent = `${error && error.message ? error.message : error}\n`;
    el.compileTranscript.textContent = '(no output)';
    el.compileAsm.textContent = '(no assembly)';
    return;
  }

  // vcompile_run may have grown (and detached) memory: re-read memory.buffer
  // via the fresh `memory` export before decoding any ptr/len buffers.
  memory = exportsRef.memory;
  const [label, tone] = COMPILE_STATUS_LABEL[status] || [`status ${status}`, 'warn'];
  el.compileStatus.textContent =
    `${label} · ${String(exportsRef.vcompile_instr_count())} instructions`;
  el.compileStatus.dataset.tone = tone;

  const diag = readCompileText(exportsRef.vcompile_diag_ptr, exportsRef.vcompile_diag_len);
  const asm = readCompileText(exportsRef.vcompile_asm_ptr, exportsRef.vcompile_asm_len);
  const transcript = readCompileText(
    exportsRef.vcompile_transcript_ptr,
    exportsRef.vcompile_transcript_len,
  );
  el.compileTranscript.textContent = transcript || '(no output)';
  el.compileDiag.textContent = diag || '(no diagnostics)';
  el.compileAsm.textContent = asm || '(no assembly)';
}

el.compileRun.addEventListener('click', runCompileSnippet);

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
  if (sessionStatus === 0) {
    running = true;
    idle = false;
    lastActivity = performance.now();
    dirty = true;
  }
});

bootPage();
