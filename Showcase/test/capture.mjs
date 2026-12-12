#!/usr/bin/env node
// P5 brag-asset capture driver: deterministic Node-wasm drive of vshow -> hero GIF + tour MP4.
//
// Prerequisites:
//   * Showcase/dist/vshow.wasm built (bash OS/build.sh && bash Showcase/build.sh if missing/stale)
//   * Node >= 18 (Node stdlib only; no npm deps) — enough for --check/--update-golden
//   * ffmpeg with libx264 + gif encoders on PATH (n9.1 verified; gifski NOT required)
//     plus a DejaVu font — only for the full default regen, NOT for --check/--update-golden
//
// Modes:
//   node Showcase/test/capture.mjs --check          canonical gate: drive the wasm, compare the
//                                                   ordered dumped name->FNV-1a32 sequence against
//                                                   capture.golden; exit 1 with a per-line diff on
//                                                   mismatch, PASS + exit 0 on match. Returns before
//                                                   any ffmpeg/title-card/GIF/MP4/poster work and
//                                                   never writes into docs/assets/.
//   node Showcase/test/capture.mjs --update-golden  same drive, then (re)write capture.golden;
//                                                   likewise returns before any ffmpeg/assets work.
//   node Showcase/test/capture.mjs                  full rerun: regenerates all three assets in
//                                                   docs/assets/ (needs ffmpeg + DejaVu font).
// Frames/intermediates go to /var/tmp/opencode/p5-frames (override: P5_FRAMES_DIR=...),
// wiped at start. In --check/--update-golden modes (no P5_FRAMES_DIR override) they instead
// go to a per-process /var/tmp/opencode/capture-<pid>/p5-frames, so concurrent golden runs
// cannot wipe each other's frames; the basename is still exactly p5-frames (wipe guard below).
// Exit non-zero on any anchor bail (transcript tail printed to stderr).
// Guest frames are deterministic for a given dist wasm and capture script; GIF/MP4 bytes depend on the
// local ffmpeg/libx264/font build.
//
// Honesty note: every captured frame is the guest framebuffer itself — the same RGBA bytes
// the browser canvas shows, copied out of wasm memory via vshow_fb_ptr(). Nothing is
// re-rendered or composited except the MP4 title cards (labelled as such). Waits are
// trimmed by repeating stills (holds); machine time itself is never sped up or ramped —
// the guest ran exactly the scripted keys, in order, deterministically (cf. smoke.mjs
// parity goldens). Holds only decide how long a still stays on screen.
//
// Modelled on Showcase/test/smoke.mjs: WebAssembly.instantiate(bytes, {}), vshow_create(0,0,0,0),
// keys via vshow_key(byte) per latin1 byte, vshow_step(n) while status===0.

import { execFileSync } from 'node:child_process';
import {
  existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync, copyFileSync,
} from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateSync } from 'node:zlib';

const here = dirname(fileURLToPath(import.meta.url)); // Showcase/test
const root = resolve(here, '..', '..');
const wasmPath = join(here, '..', 'dist', 'vshow.wasm');
const assetsDir = join(root, 'docs', 'assets');
// ---------- argv: regen (default) | --check | --update-golden ----------
// Parsed before framesDir so the golden modes can pick a per-process frames dir (below).
const USAGE =
  'usage: node Showcase/test/capture.mjs [--check | --update-golden]\n' +
  '  (no args)         full regen of docs/assets brag GIF/MP4 (needs ffmpeg + DejaVu)\n' +
  '  --check           compare dumped frame hashes against capture.golden (no ffmpeg/assets writes)\n' +
  '  --update-golden   (re)write capture.golden from the dumped frame hashes (no ffmpeg/assets writes)';
let mode = 'regen'; // 'regen' | 'check' | 'update-golden'
{
  const argv = process.argv.slice(2);
  if (argv.length === 1 && (argv[0] === '--help' || argv[0] === '-h')) {
    console.log(USAGE);
    process.exit(0);
  }
  if (argv.length === 1 && argv[0] === '--check') mode = 'check';
  else if (argv.length === 1 && argv[0] === '--update-golden') mode = 'update-golden';
  else if (argv.length !== 0) {
    console.error(`capture: unknown or conflicting arguments: ${argv.join(' ')}\n${USAGE}`);
    process.exit(2);
  }
}

// Golden modes (no P5_FRAMES_DIR override) use a per-process frames dir so concurrent
// --check/--update-golden runs cannot wipe each other's frames; regen keeps the shared dir.
const framesDir = resolve(process.env.P5_FRAMES_DIR ||
  (mode === 'check' || mode === 'update-golden'
    ? join('/var/tmp/opencode', `capture-${process.pid}`, 'p5-frames')
    : '/var/tmp/opencode/p5-frames'));
// Wipe guard (before any rmSync of framesDir in main()): only ever wipe a directory
// literally named p5-frames, so a stray P5_FRAMES_DIR (e.g. /var/tmp/opencode, /, the
// repo root, $HOME) can never delete sibling evidence or anything else.
if (basename(framesDir) !== 'p5-frames') {
  console.error(
    `refusing to wipe frames dir "${framesDir}": basename must be exactly "p5-frames" ` +
    `(got "${basename(framesDir)}" from P5_FRAMES_DIR="${process.env.P5_FRAMES_DIR || ''}")`);
  process.exit(1);
}
const pngDir = join(framesDir, 'png');
const gifSeqDir = join(framesDir, 'gifseq');
const mp4SeqDir = join(framesDir, 'mp4seq');
const titleDir = join(framesDir, 'titles');
const goldenPath = join(here, 'capture.golden');

const W = 640, H = 480, FB_BYTES = W * H * 4;
const GLOBAL_MAX_STEPS = 250_000_000; // driver self-cap (session MAX_STEPS is 400M)
const FPS = 10;

if (!existsSync(wasmPath)) {
  console.error(`vshow.wasm missing at ${wasmPath} — run: bash OS/build.sh && bash Showcase/build.sh`);
  process.exit(1);
}

// ---------- tiny PNG writer (zlib deflate + CRC32, RGBA8, filter-0 rows) ----------
const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();
function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function pngChunk(type, data) {
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, 'ascii'), data]);
  const crc = Buffer.alloc(4); crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
}
function encodePng(rgba) {
  const stride = W * 4;
  const raw = Buffer.alloc((stride + 1) * H);
  for (let y = 0; y < H; y++) {
    raw[y * (stride + 1)] = 0; // filter: none
    raw.set(rgba.subarray(y * stride, (y + 1) * stride), y * (stride + 1) + 1);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(W, 0); ihdr.writeUInt32BE(H, 4);
  ihdr[8] = 8; ihdr[9] = 6; // 8-bit RGBA
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    pngChunk('IHDR', ihdr),
    pngChunk('IDAT', deflateSync(raw, { level: 6 })),
    pngChunk('IEND', Buffer.alloc(0)),
  ]);
}

// ---------- ffmpeg helpers ----------
function ffmpeg(args, what) {
  try {
    execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', ...args], { stdio: 'inherit' });
  } catch {
    throw new Error(`ffmpeg failed: ${what}`);
  }
}
function probeFont() {
  const candidates = [
    '/usr/share/fonts/TTF/DejaVuSans.ttf',
    '/usr/share/fonts/TTF/DejaVuSansMono.ttf',
    '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',
    '/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf',
  ];
  for (const c of candidates) if (existsSync(c)) return c;
  return null;
}
function wrapText(text, width = 44) {
  const words = text.split(/\s+/).filter(Boolean);
  const lines = []; let cur = '';
  for (const w of words) {
    if ((cur ? cur + ' ' + w : w).length > width && cur) { lines.push(cur); cur = w; }
    else cur = cur ? cur + ' ' + w : w;
  }
  if (cur) lines.push(cur);
  return lines;
}
// 640x480 black PNG, centred white chapter title + wrapped subtitle (DEMO.md "Say" lines).
function makeTitleCard(name, title, subtitle) {
  const font = probeFont();
  if (!font) throw new Error('no DejaVu font found for title cards (probed /usr/share/fonts/TTF/DejaVuSans.ttf etc.)');
  const titleTxt = join(titleDir, `${name}-title.txt`);
  const subTxt = join(titleDir, `${name}-sub.txt`);
  writeFileSync(titleTxt, title);
  writeFileSync(subTxt, wrapText(subtitle).join('\n'));
  const subLines = wrapText(subtitle).length;
  const blockH = 48 + subLines * 28;
  const titleY = Math.round((H - blockH) / 2);
  const subY = titleY + 58;
  const esc = (p) => p.replace(/\\/g, '\\\\').replace(/:/g, '\\:');
  const filter = [
    `drawtext=fontfile=${esc(font)}:textfile=${esc(titleTxt)}:fontsize=42:fontcolor=white:x=(w-text_w)/2:y=${titleY}`,
    `drawtext=fontfile=${esc(font)}:textfile=${esc(subTxt)}:fontsize=20:fontcolor=white:x=(w-text_w)/2:y=${subY}:line_spacing=8`,
  ].join(',');
  const out = join(pngDir, `title-${name}.png`);
  ffmpeg(['-f', 'lavfi', '-i', `color=c=black:s=${W}x${H}`, '-frames:v', '1', '-vf', filter, out], `title card ${name}`);
  return out;
}

// ---------- machine driver ----------
let ex = null;
let status = 0;
let steppedTotal = 0; // cumulative slice sizes handed to vshow_step

function stepSlice(n) {
  if (status !== 0) return status;
  if (steppedTotal + n > GLOBAL_MAX_STEPS) {
    throw new Error(`global step cap exceeded: ${steppedTotal} + ${n} > ${GLOBAL_MAX_STEPS}`);
  }
  status = ex.vshow_step(n);
  steppedTotal += n;
  return status;
}
function transcriptBuf() {
  return Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), ex.vshow_transcript_len()));
}
function transcriptText() { return transcriptBuf().toString('latin1'); }
function mark() { return ex.vshow_transcript_len(); } // byte offset; anchors search from here
function fbCopy() {
  // Fresh copy: memory.buffer may be detached/replaced by memory.grow inside vshow_step.
  return Uint8Array.from(new Uint8Array(ex.memory.buffer, ex.vshow_fb_ptr(), ex.vshow_fb_len()));
}
function fbHash(bytes) { // FNV-1a 32 over the raw RGBA bytes
  let h = 2166136261 >>> 0;
  for (let i = 0; i < bytes.length; i++) { h ^= bytes[i]; h = Math.imul(h, 16777619); }
  return h >>> 0;
}
function bail(anchor, from, steppedForAnchor) {
  const tail = transcriptText().slice(-2000);
  throw new Error(
    `anchor bail: "${anchor}" not seen after ${steppedForAnchor} steps (status=${status})\n` +
    `--- transcript tail (last 2000 chars) ---\n${tail}\n--- end tail ---`);
}
// Poll transcript between step slices until `anchor` appears at/after byte offset `from`.
function runUntil(anchor, { slice = 1_000_000, maxSteps = 60_000_000, from = 0 } = {}) {
  let stepped = 0;
  for (;;) {
    if (transcriptText().slice(from).includes(anchor)) return stepped;
    if (status !== 0) bail(anchor, from, stepped);
    if (stepped >= maxSteps) bail(anchor, from, stepped);
    const n = Math.min(slice, maxSteps - stepped);
    stepSlice(n); stepped += n;
  }
}
// Send keys one byte at a time with a small step slice between bytes (never preload a script).
function sendKeys(str, sliceBetween = 200_000) {
  for (const byte of Buffer.from(str, 'latin1')) {
    ex.vshow_key(byte);
    if (sliceBetween > 0 && status === 0) stepSlice(sliceBetween);
  }
}
const dumped = new Map(); // name -> png path (and hash, for change checks)
function dumpFrame(name) {
  if (dumped.has(name)) throw new Error(`duplicate dump name "${name}" (already dumped as ${dumped.get(name).path})`);
  const fb = fbCopy();
  if (fb.length !== FB_BYTES) throw new Error(`framebuffer length ${fb.length} != ${FB_BYTES}`);
  const path = join(pngDir, `${name}.png`);
  writeFileSync(path, encodePng(fb));
  const hash = fbHash(fb);
  dumped.set(name, { path, hash });
  console.log(`[dump] ${name}.png  fnv1a32=0x${hash.toString(16).padStart(8, '0')}`);
  return path;
}
function currentHash() { return fbHash(fbCopy()); }

// ---------- golden (--check / --update-golden) ----------
const GOLDEN_HEADER = [
  '# capture.golden — deterministic dumped-frame hashes for Showcase/test/capture.mjs',
  '# One line per dump, in dump order: <name>.png fnv1a32=0x........',
  '# Hash = FNV-1a32 over the raw RGBA guest framebuffer bytes at dump time.',
  '# Deterministic for a given dist wasm (Showcase/dist/vshow.wasm) + this capture script;',
  '# regenerate (never hand-edit) via: node Showcase/test/capture.mjs --update-golden',
];
function goldenLines() { // ordered dumped name->hash sequence, in dump order (Map preserves it)
  return [...dumped.entries()].map(
    ([name, { hash }]) => `${name}.png fnv1a32=0x${hash.toString(16).padStart(8, '0')}`);
}
function writeGolden() {
  writeFileSync(goldenPath, [...GOLDEN_HEADER, ...goldenLines()].join('\n') + '\n');
}
function readGoldenLines() { // data lines only: skip comments/blanks, trim whitespace/CR both ends
  return readFileSync(goldenPath, 'utf8').split('\n')
    .map((l) => l.trim())
    .filter((l) => l !== '' && !l.startsWith('#'));
}
function goldenLineName(line) { // "<name>.png fnv1a32=0x..." -> name, or null if unparsable
  if (!line) return null;
  const tok = line.trim().split(/\s+/)[0];
  return tok ? tok.replace(/\.png$/, '') : null;
}
function checkGolden() {
  const expected = readGoldenLines();
  const actual = goldenLines();
  const diff = [];
  const n = Math.max(expected.length, actual.length);
  for (let i = 0; i < n; i++) {
    // Golden lines carry the dump name ("<name>.png ..."); label by it, ordinal secondary.
    const name = goldenLineName(expected[i]) || goldenLineName(actual[i]);
    const label = name ? `${name} (line ${i + 1})` : `line ${i + 1}`;
    if (i >= actual.length) diff.push(`- missing (expected only): ${label}: ${expected[i]}`);
    else if (i >= expected.length) diff.push(`+ extra (actual only):   ${label}: ${actual[i]}`);
    else if (expected[i] !== actual[i]) {
      diff.push(`${label}:`);
      diff.push(`- expected: ${expected[i]}`);
      diff.push(`+ actual:   ${actual[i]}`);
    }
  }
  return diff;
}

// Settle-step until the framebuffer hash is unchanged across two consecutive slices,
// then dump. Needed for paint scene dumps: OS/apps/paint.vl draw() (paint.vl:218-232)
// prints "paint: scene N" BEFORE building the GPU records and calling sys_gpu_submit,
// so the transcript anchor fires while the framebuffer still shows the PREVIOUS scene
// (label-before-submit race; paint3.png showed scene 2's line fan, paint4.png showed
// scene 3's triangles, and the sprite gallery never appeared). Polling until two
// consecutive 250k slices leave the FB hash unchanged means the submit has drained
// and the labelled scene is actually on screen. Bails loudly if never stable.
// Additionally at least one hash CHANGE from the seed is required before stability
// is accepted: paint.vl:218-232 prints the label before sys_gpu_submit, so if the
// label→submit gap exceeded 2×250k slices the PREVIOUS scene would look "stable"
// from the seed alone and we'd dump it mislabelled. Stability with no change ever
// seen therefore keeps slicing until the cap, then bails. The seed is captured by
// the caller BEFORE dispatching the scene change (pre-key FB): an anchor-time seed
// cannot work for the entry scene — paint1's submit drains inside the anchor slice,
// so an anchor-time seed already IS scene 1 and no change ever follows (observed:
// settle bail stableSlices=20, sawChange=false on paint1 with an anchor-time seed).
// (Plasma anchors print AFTER shading, ls/snake/goodbye are hash-based or synchronous,
// so they do not use this helper — their behaviour is unchanged.)
function dumpPaintScene(name, seedHash) {
  const SLICE = 250_000, MAX_SLICES = 20;
  let lastHash = seedHash; // FB hash captured before the scene change was dispatched
  let stable = 0;
  let sawChange = false; // must see the labelled scene actually replace the seed scene
  for (let i = 0; i < MAX_SLICES && status === 0; i++) {
    stepSlice(SLICE);
    const h = currentHash();
    if (h === lastHash) {
      stable += 1;
      if (stable >= 2 && sawChange) break;
    } else {
      stable = 0;
      sawChange = true;
      lastHash = h;
    }
  }
  if (stable < 2 || !sawChange) {
    throw new Error(
      `paint settle bail: framebuffer never settled on a changed scene before dumping "${name}" ` +
      `(stableSlices=${stable}, sawChange=${sawChange}, status=${status}, steppedTotal=${steppedTotal})`);
  }
  console.log(`[settle] ${name}: framebuffer stable across two consecutive ${SLICE} slices`);
  return dumpFrame(name);
}

// Materialise a numbered %04d.png sequence from [{png, hold}] entries (still duplicated per hold).
function writeSequence(dir, entries) {
  mkdirSync(dir, { recursive: true });
  let i = 1;
  for (const e of entries) {
    for (let k = 0; k < e.hold; k++) {
      copyFileSync(e.png, join(dir, `${String(i++).padStart(4, '0')}.png`));
    }
  }
  return i - 1;
}
function holdsFor(paths, totalFrames) { // spread totalFrames over `paths` distinct stills
  const base = Math.max(1, Math.floor(totalFrames / paths.length));
  const out = paths.map((png) => ({ png, hold: base }));
  let used = base * paths.length;
  let idx = 0;
  while (used < totalFrames) { out[idx++ % out.length].hold += 1; used += 1; }
  return out;
}

async function main() {
  if (mode === 'check' && !existsSync(goldenPath)) {
    throw new Error(
      `capture.golden missing at ${goldenPath} — create it with: ` +
      `node Showcase/test/capture.mjs --update-golden`);
  }
  rmSync(framesDir, { recursive: true, force: true });
  mkdirSync(pngDir, { recursive: true });
  mkdirSync(titleDir, { recursive: true });
  if (mode === 'regen') mkdirSync(assetsDir, { recursive: true }); // golden modes never write docs/assets/

  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  ex = instance.exports;
  const created = ex.vshow_create(0, 0, 0, 0);
  if (created !== 0) throw new Error(`vshow_create failed, status ${created}`);
  if (ex.vshow_fb_len() !== FB_BYTES) throw new Error(`fb len ${ex.vshow_fb_len()} != ${FB_BYTES}`);

  // ----- Boot chapter (MP4): step to prompt, subsample FB every ~4M steps on hash change -----
  const bootPaths = [];
  {
    let slices = 0;
    for (;;) {
      if (transcriptText().includes('v-os> ')) break;
      if (status !== 0) bail('v-os> ', 0, steppedTotal);
      if (steppedTotal > 120_000_000) bail('v-os> ', 0, steppedTotal);
      stepSlice(1_000_000); slices += 1;
      if (slices % 4 === 0 && status === 0 && !transcriptText().includes('v-os> ')) {
        const h = currentHash();
        const last = bootPaths.length ? dumped.get(`boot-${bootPaths.length - 1}`) : null;
        if (!last || h !== last.hash) bootPaths.push(dumpFrame(`boot-${bootPaths.length}`));
      }
    }
  }
  const promptPng = dumpFrame('prompt');
  const bootChapterPaths = [...bootPaths, promptPng];
  console.log(`[boot] ${bootPaths.length} subsampled boot frames + prompt, stepped=${steppedTotal}`);

  // ----- ls chapter -----
  let m = mark();
  sendKeys('l');
  const typeL = dumpFrame('type-l');
  sendKeys('s');
  const typeLs = dumpFrame('type-ls');
  sendKeys('\n');
  runUntil('v-os> ', { from: m, slice: 500_000, maxSteps: 40_000_000 });
  const lsPng = dumpFrame('ls');

  // ----- paint chapter -----
  m = mark();
  const seedPaint1 = currentHash(); // pre-dispatch seed: settle must see a change from this
  sendKeys('run paint\n');
  runUntil('paint: scene 1\n', { from: m, slice: 250_000, maxSteps: 40_000_000 });
  const paint1 = dumpPaintScene('paint1', seedPaint1); // settle: label prints before submit (paint.vl draw())
  m = mark(); const seedPaint2 = currentHash(); sendKeys('2');
  runUntil('paint: scene 2\n', { from: m, slice: 250_000, maxSteps: 40_000_000 });
  const paint2 = dumpPaintScene('paint2', seedPaint2);
  m = mark(); const seedPaint3 = currentHash(); sendKeys('3');
  runUntil('paint: scene 3\n', { from: m, slice: 250_000, maxSteps: 40_000_000 });
  const paint3 = dumpPaintScene('paint3', seedPaint3);
  m = mark(); const seedPaint4 = currentHash(); sendKeys('4');
  runUntil('paint: scene 4\n', { from: m, slice: 250_000, maxSteps: 40_000_000 });
  const paint4 = dumpPaintScene('paint4', seedPaint4);
  m = mark(); sendKeys('q');
  runUntil('v-os> ', { from: m, slice: 500_000, maxSteps: 40_000_000 });
  const promptAfterPaint = dumpFrame('prompt-after-paint');

  // ----- plasma chapter (small slices: frames must be caught individually) -----
  m = mark();
  sendKeys('run plasma\n');
  const plasmaPaths = [];
  for (const f of [1, 2, 3]) {
    runUntil(`plasma: frame ${f} shaded\n`, { from: m, slice: 100_000, maxSteps: 60_000_000 });
    plasmaPaths.push(dumpFrame(`plasma${f}`));
  }
  const plasmaHashes = plasmaPaths.map((_, i) => dumped.get(`plasma${i + 1}`).hash);
  console.log(`[plasma] distinct frame hashes: ${new Set(plasmaHashes).size}/3`);
  m = mark(); sendKeys('q');
  runUntil('v-os> ', { from: m, slice: 500_000, maxSteps: 40_000_000 });
  const promptAfterPlasma = dumpFrame('prompt-after-plasma');

  // ----- snake chapter (MP4 only) -----
  m = mark();
  sendKeys('run snake\n');
  runUntil('score: 0', { from: m, slice: 250_000, maxSteps: 40_000_000 });
  const snakeBanner = dumpFrame('snake-banner');
  sendKeys('s', 0); // NO step after queueing: snake self-advances per turn (~15-20k
  // steps), so the default 200k post-key step would run it into the wall unread.
  const snakePaths = [snakeBanner];
  let snakeEnded = false;
  {
    // Deviation from the generic 250k helper slice, measured: one snake turn costs
    // ~15-20k stepped instructions, so a 250k slice spans all 7 cells to the wall
    // (game over) before any intermediate frame can be dumped. Poll at 10k instead.
    // Cap at 7 moves: from y=7 heading down, move 8 is the wall hit (game over text).
    let lastHash = dumped.get('snake-banner').hash;
    let slices = 0;
    while (snakePaths.length - 1 < 7 && slices < 400 && status === 0) { // <=7 moves
      stepSlice(10_000); slices += 1;
      const t = transcriptText();
      if (t.includes('hit the wall') || t.includes('hit the body')) { snakeEnded = true; break; }
      const h = currentHash();
      if (h !== lastHash) {
        lastHash = h;
        const moveNo = snakePaths.length; // 1-based (banner is index 0): filename and log agree
        snakePaths.push(dumpFrame(`snake-move-${moveNo}`));
        console.log(`[snake] move frame ${moveNo} at slice=${slices} stepped=${steppedTotal}`);
      }
    }
    console.log(`[snake] collected ${snakePaths.length - 1} move frames in ${slices} slices, ended=${snakeEnded}`);
  }
  if (!snakeEnded) {
    m = mark(); sendKeys('q', 0); // no post-step: next snake poll must read this q
    runUntil('v-os> ', { from: m, slice: 10_000, maxSteps: 40_000_000 });
  } else {
    runUntil('v-os> ', { from: m, slice: 250_000, maxSteps: 40_000_000 });
  }
  dumpFrame('prompt-after-snake');

  // ----- exit chapter -----
  m = mark();
  sendKeys('exit\n');
  runUntil('goodbye', { from: m, slice: 500_000, maxSteps: 40_000_000 });
  const goodbyePng = dumpFrame('goodbye');

  const instrCount = ex.vshow_instr_count();
  console.log(`[done] status=${status} steppedSlicesTotal=${steppedTotal} instr_count=${instrCount}`);

  // ----- golden modes: return BEFORE any ffmpeg/title-card/GIF/MP4/poster work -----
  if (mode === 'update-golden') {
    writeGolden();
    console.log(`[golden] wrote ${goldenPath} (${dumped.size} dumps)`);
    return;
  }
  if (mode === 'check') {
    const diff = checkGolden();
    if (diff.length > 0) {
      console.error(`[golden] FAIL — dumped frame hashes differ from ${goldenPath}:\n${diff.join('\n')}`);
      throw new Error('capture golden mismatch (see diff above; regenerate with --update-golden if intended)');
    }
    console.log(`[golden] PASS — ${dumped.size} dumped frame hashes match ${goldenPath}`);
    return;
  }

  // ----- GIF (hero.gif): ~7-9s @10fps, holds on stills -----
  const gifEntries = [
    { png: promptPng, hold: 5 },
    { png: typeL, hold: 3 },
    { png: typeLs, hold: 3 },
    { png: lsPng, hold: 12 },
    { png: paint1, hold: 12 },
    { png: paint2, hold: 10 },
    { png: paint4, hold: 10 },
    { png: plasmaPaths[0], hold: 4 },
    { png: plasmaPaths[1], hold: 4 },
    { png: plasmaPaths[2], hold: 14 },
    { png: promptAfterPlasma, hold: 8 },
  ];
  const gifFrames = writeSequence(gifSeqDir, gifEntries);
  const gifOut = join(assetsDir, 'hero.gif');
  const palette = join(framesDir, 'palette.png');
  ffmpeg(['-framerate', String(FPS), '-i', join(gifSeqDir, '%04d.png'),
    '-vf', 'palettegen=stats_mode=diff', '-frames:v', String(gifFrames), palette], 'gif palettegen');
  ffmpeg(['-framerate', String(FPS), '-i', join(gifSeqDir, '%04d.png'), '-i', palette,
    '-lavfi', '[0:v][1:v] paletteuse=dither=bayer', gifOut], 'gif paletteuse');
  let gifBytes = statSync(gifOut).size;
  console.log(`[gif] ${gifFrames} frames (${(gifFrames / FPS).toFixed(1)}s) ${gifBytes} bytes`);
  if (gifBytes > 5 * 1024 * 1024) {
    // Fallback per spec: 8fps + scale to 560 wide, noted in the run log.
    console.warn('[gif] >5MB hard cap — re-encoding at 8fps scaled to 560x420');
    const gifSeq560 = join(framesDir, 'gifseq560');
    writeSequence(gifSeq560, gifEntries);
    ffmpeg(['-framerate', '8', '-i', join(gifSeq560, '%04d.png'),
      '-vf', 'scale=560:420,palettegen=stats_mode=diff', '-frames:v', String(gifFrames), palette], 'gif palettegen (560)');
    ffmpeg(['-framerate', '8', '-i', join(gifSeq560, '%04d.png'), '-i', palette,
      '-lavfi', '[0:v]scale=560:420[0s];[0s][1:v] paletteuse=dither=bayer', gifOut], 'gif paletteuse (560)');
    gifBytes = statSync(gifOut).size;
    console.log(
      `[gif] fallback ${gifFrames} frames @8fps 560x420 = ${(gifFrames / 8).toFixed(2)}s duration ` +
      `(stretched from ${(gifFrames / FPS).toFixed(2)}s @10fps), ${gifBytes} bytes`);
  }

  // ----- MP4 (tour.mp4): title-card chapters, ~70-85s @10fps -----
  const tBoot = makeTitleCard('boot', 'Boot',
    'This is a computer I built from scratch — CPU, GPU, compiler, OS — booting in your browser.');
  const tLs = makeTitleCard('ls', 'Shell',
    'The OS and its apps live on a disk image I invented, read by a filesystem written in my own language.');
  const tPaint = makeTitleCard('paint', 'Paint',
    'Every pixel after boot is drawn by a GPU command ring, submitted by apps through syscalls — fills, lines, triangles, sprites.');
  const tPlasma = makeTitleCard('plasma', 'Plasma',
    "And this fragment shader was compiled from a small shader language into my GPU's instruction set at build time.");
  const tSnake = makeTitleCard('snake', 'Snake',
    'Even the game runs inside the machine — timer-paced, keyboard-driven, deterministic.');
  const tExit = makeTitleCard('exit', 'Exit',
    'Same machine, same code, headless: the native CLI and the wasm produce byte-identical transcripts.');

  const mp4Entries = [
    { png: tBoot, hold: 30 },
    ...holdsFor(bootChapterPaths, 80),
    { png: tLs, hold: 30 },
    { png: typeL, hold: 8 },
    { png: typeLs, hold: 8 },
    { png: lsPng, hold: 34 },
    { png: tPaint, hold: 30 },
    { png: paint1, hold: 40 },
    { png: paint2, hold: 40 },
    { png: paint3, hold: 40 },
    { png: paint4, hold: 40 },
    { png: promptAfterPaint, hold: 10 },
    { png: tPlasma, hold: 30 },
    { png: plasmaPaths[0], hold: 40 },
    { png: plasmaPaths[1], hold: 40 },
    { png: plasmaPaths[2], hold: 40 },
    { png: promptAfterPlasma, hold: 10 },
    { png: tSnake, hold: 30 },
    { png: snakeBanner, hold: 30 },
    // each distinct snake move ~1s; if the snake ended early keep total snake time near spec
    ...snakePaths.slice(1).map((png) => ({ png, hold: 10 })),
    { png: tExit, hold: 30 },
    { png: goodbyePng, hold: 40 },
  ];
  const mp4Frames = writeSequence(mp4SeqDir, mp4Entries);
  const mp4Out = join(assetsDir, 'tour.mp4');
  ffmpeg(['-framerate', String(FPS), '-i', join(mp4SeqDir, '%04d.png'),
    '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-crf', '16', '-preset', 'medium',
    '-movflags', '+faststart', mp4Out], 'tour mp4 encode');
  console.log(`[mp4] ${mp4Frames} frames (${(mp4Frames / FPS).toFixed(1)}s) ${statSync(mp4Out).size} bytes`);

  // ----- Poster: plasma frame-3 PNG copy -----
  copyFileSync(plasmaPaths[2], join(assetsDir, 'hero-poster.png'));
  console.log(`[poster] hero-poster.png <- plasma3 (${statSync(join(assetsDir, 'hero-poster.png')).size} bytes)`);
  console.log(`[summary] gifFrames=${gifFrames} mp4Frames=${mp4Frames} stepped=${steppedTotal} instr=${instrCount}`);
}

main().catch((err) => {
  console.error(`capture: FAIL — ${err.message}`);
  process.exit(1);
});
