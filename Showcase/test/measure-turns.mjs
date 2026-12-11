// Diagnostic (not in task-gate): measures wasm steps + wall time per snake
// turn and per plasma frame, from repo root after `bash Showcase/build.sh`.
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';

const wasmPath = 'Showcase/dist/vshow.wasm';
const bytes = readFileSync(wasmPath);
async function boot() {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const ex = instance.exports;
  if (ex.vshow_create(0, 0, 0, 0) !== 0) throw new Error('create failed');
  return ex;
}
const feed = (ex, s) => { for (const b of Buffer.from(s, 'latin1')) ex.vshow_key(b); };
const transcript = (ex) => Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), ex.vshow_transcript_len())).toString('latin1');
const fbHash = (ex) => createHash('sha256').update(new Uint8Array(ex.memory.buffer, ex.vshow_fb_ptr(), ex.vshow_fb_len())).digest('hex').slice(0, 16);

// --- snake: steps + wall per move ---
{
  const ex = await boot();
  feed(ex, 'run snake\n');
  let guard = 0;
  while (!transcript(ex).includes('score: 0') && guard++ < 400) ex.vshow_step(250_000);
  console.log('snake banner instr', String(ex.vshow_instr_count()));
  let lastH = fbHash(ex), lastI = ex.vshow_instr_count(), lastT = Date.now();
  feed(ex, 's');
  const moves = [];
  guard = 0;
  while (moves.length < 6 && guard++ < 4000) {
    ex.vshow_step(5_000);
    const t = transcript(ex);
    if (t.includes('hit the wall') || t.includes('hit the body')) break;
    const h = fbHash(ex);
    if (h !== lastH) {
      const now = Date.now(), ins = ex.vshow_instr_count();
      moves.push({ dInstr: Number(ins - lastI), dMs: now - lastT });
      lastH = h; lastI = ins; lastT = now;
    }
  }
  console.log('snake moves (5k slices):', JSON.stringify(moves));
  ex.vshow_free();
}
// --- plasma: instr + wall per frame ---
{
  const ex = await boot();
  feed(ex, 'run plasma\n');
  let seen = 0, lastI = ex.vshow_instr_count(), lastT = Date.now();
  const frames = [];
  let guard = 0;
  while (seen < 3 && guard++ < 20000) {
    ex.vshow_step(10_000);
    const n = (transcript(ex).match(/plasma: frame \d shaded\n/g) || []).length;
    if (n > seen) {
      const now = Date.now(), ins = ex.vshow_instr_count();
      frames.push({ frame: n, dInstr: Number(ins - lastI), dMs: now - lastT });
      seen = n; lastI = ins; lastT = now;
    }
  }
  console.log('plasma frames (10k slices):', JSON.stringify(frames));
  ex.vshow_free();
}
