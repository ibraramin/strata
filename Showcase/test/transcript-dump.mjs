// Diagnostic (not in task-gate): dumps the canonical transcript and runs the
// ls-size substitution sole-cause check, from repo root after
// `bash Showcase/build.sh`. Numbers are pin-set-specific; update the
// substitution pairs when apps change size.
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
const { instance } = await WebAssembly.instantiate(readFileSync('Showcase/dist/vshow.wasm'), {});
const ex = instance.exports;
ex.vshow_create(0, 0, 0, 0);
for (const b of Buffer.from('help\nls\ncat /README\nexit\n', 'latin1')) ex.vshow_key(b);
let status = 0, chunks = 0;
while (status === 0 && chunks++ < 100) status = ex.vshow_step(8_000_000);
const t = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), ex.vshow_transcript_len()));
console.log('instr', String(ex.vshow_instr_count()), 'status', status);
console.log('--- ls section ---');
const s = t.toString('latin1');
const i = s.indexOf('ls\n');
console.log(s.slice(Math.max(0, i - 50), i + 500));
function fnv1a(bytes) {
  let h = 0xcbf29ce484222325n; const prime = 0x100000001b3n; const mask = (1n << 64n) - 1n;
  for (const b of bytes) { h ^= BigInt(b); h = (h * prime) & mask; }
  return h;
}
console.log('new fnv', '0x' + fnv1a(t).toString(16).padStart(16, '0'), 'sha', createHash('sha256').update(t).digest('hex'));
const sub = s.replaceAll('11825', '11890').replaceAll('23178', '23186');
const subB = Buffer.from(sub, 'latin1');
console.log('sub fnv', '0x' + fnv1a(subB).toString(16).padStart(16, '0'), 'sha', createHash('sha256').update(subB).digest('hex'));
console.log('changed by sub:', sub !== s);
