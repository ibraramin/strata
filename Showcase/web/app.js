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
let transcriptLen = -1;
let transcriptText = '';
let lastRender = 0;
let dirty = true;
let bootRequested = false;     // Boot clicked before the module finished instantiating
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
    el.instr.textContent = count.toLocaleString('en-US');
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

function resetMachine() {
  if (!exportsRef) return;
  sessionStatus = exportsRef.vshow_reset();
  started = false;
  running = false;
  idle = false;
  sawPrompt = false;
  lastActivity = performance.now();
  transcriptLen = -1;
  lastInstr = -1n;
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
  if (running && sessionStatus === 0 && sawPrompt && !idle && now - lastActivity > IDLE_MS) {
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

for (const button of document.querySelectorAll('button[data-run]')) {
  button.addEventListener('click', () => {
    if (!exportsRef) return;
    ensureSession();
    if (sessionStatus !== 0) return;
    const line = `run ${button.dataset.run}\n`;
    for (const byte of encoder.encode(line)) exportsRef.vshow_key(byte);
    started = true;
    running = true;
    dirty = true;
  });
}

window.addEventListener('keydown', (event) => {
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
