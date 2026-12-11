#!/usr/bin/env node
// S8 node smoke gate for the browser exhibit (docs/sessions/S8-showcase.md, task 4).
//
// Instantiates the raw-C-ABI wasm module (no imports at all), boots the embedded V-OS, feeds the
// canonical shell script on the emulated keyboard, and asserts the observable machine state:
//   * the transcript contains the shell prompt (`v-os>`) and the README text,
//   * the framebuffer has the console's white-on-#101018 text (non-background pixels),
//   * the instruction count is non-zero and the machine halted cleanly (status 0),
//   * the export surface is the 25 exports exact-set pinned here (13 machine + 9 compile functions + `memory` + 2 linker globals),
//   * a second, independent instance produces byte-identical transcript + framebuffer and the same
//     instruction count (the ABI §6 determinism requirement, observed from the wasm boundary).
//
// Exit 0 = pass; exit 1 = any failed assertion. No files are written (the gate only reads the
// built `Showcase/dist/vshow.wasm`).

import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const wasmPath = join(here, '..', 'dist', 'vshow.wasm');
const KEYS = 'help\nls\ncat /README\nexit\n';
const FB_BYTES = 640 * 480 * 4;
const BACKGROUND = [0x10, 0x10, 0x18];
const EXPORTS = [
  'vshow_create', 'vshow_step', 'vshow_fb_ptr', 'vshow_fb_len',
  'vshow_transcript_ptr', 'vshow_transcript_len', 'vshow_key',
  'vshow_instr_count', 'vshow_max_steps', 'vshow_trace_ptr', 'vshow_trace_len',
  'vshow_reset', 'vshow_free',
];
// Exact export set (sorted): 22 functions + `memory` + 2 linker globals
// (`__data_end`/`__heap_base` are Global objects, `memory` a Memory, the rest functions).
const EXPECTED_EXPORTS = [
  '__data_end', '__heap_base', 'memory',
  'vcompile_asm_len', 'vcompile_asm_ptr', 'vcompile_diag_len', 'vcompile_diag_ptr',
  'vcompile_instr_count', 'vcompile_run', 'vcompile_status',
  'vcompile_transcript_len', 'vcompile_transcript_ptr',
  'vshow_create', 'vshow_fb_len', 'vshow_fb_ptr', 'vshow_free', 'vshow_instr_count',
  'vshow_key', 'vshow_max_steps', 'vshow_reset', 'vshow_step', 'vshow_trace_len',
  'vshow_trace_ptr', 'vshow_transcript_len', 'vshow_transcript_ptr',
];
const KERNEL_MAX_BYTES = 512 * 1024;
const DISK_MAX_BYTES = 1024 * 1024;

let failures = 0;
function check(name, ok, detail) {
  if (ok) {
    console.log(`PASS ${name}${detail === undefined ? '' : ` — ${detail}`}`);
  } else {
    failures += 1;
    console.error(`FAIL ${name}${detail === undefined ? '' : ` — ${detail}`}`);
  }
}

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

// Native-vs-wasm parity golden (canonical script KEYS above). Hand-rolled FNV-1a 64, identical
// to vrun's frame hash and to Tools/vrun/tests/smoke.rs::parity_golden_...; derived empirically
// from BOTH sides on the pre-refactor duplicated code (they agreed exactly) and must survive the
// shared-vmachine extraction unchanged. No external dependency.
function fnv1a(bytes) {
  let hash = 0xcbf29ce484222325n;
  const prime = 0x100000001b3n;
  const mask = (1n << 64n) - 1n;
  for (const byte of bytes) {
    hash ^= BigInt(byte);
    hash = (hash * prime) & mask;
  }
  return hash;
}
const PARITY_TRANSCRIPT_FNV = 0x3c1e22b53ea71c98n;
const PARITY_FRAMEBUFFER_FNV = 0xf1dcfcf9a8c42be5n;
const PARITY_INSTR_COUNT = 41165547n;
// The page budget meter reads the cap from this export instead of a JS literal; pin the
// value here so an export change cannot silently desync the meter from MAX_STEPS.
const EXPECTED_MAX_STEPS = 400_000_000n;

async function bootAndRun(label) {
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  const ex = instance.exports;

  const missing = EXPORTS.filter((name) => typeof ex[name] !== 'function');
  check(`${label}: export surface`, missing.length === 0, missing.length ? `missing ${missing.join(', ')}` : `${EXPORTS.length} exports`);
  const actualExports = Object.keys(ex).sort();
  const missingExact = EXPECTED_EXPORTS.filter((name) => !actualExports.includes(name));
  const extraExact = actualExports.filter((name) => !EXPECTED_EXPORTS.includes(name));
  check(
    `${label}: exact export set`,
    JSON.stringify(actualExports) === JSON.stringify(EXPECTED_EXPORTS),
    missingExact.length || extraExact.length
      ? `missing ${missingExact.join(', ') || '(none)'}; extra ${extraExact.join(', ') || '(none)'}`
      : `${actualExports.length} exports`,
  );
  const maxSteps = typeof ex.vshow_max_steps === 'function' ? ex.vshow_max_steps() : null;
  check(`${label}: session cap export`, maxSteps === EXPECTED_MAX_STEPS, `${maxSteps} steps`);

  const created = ex.vshow_create(0, 0, 0, 0);
  check(`${label}: create from embedded images`, created === 0, `status ${created}`);
  if (created !== 0) return null;

  const fbLenAtBoot = ex.vshow_fb_len();
  check(`${label}: framebuffer length`, fbLenAtBoot === FB_BYTES, `${fbLenAtBoot} bytes`);

  for (const byte of Buffer.from(KEYS, 'latin1')) ex.vshow_key(byte);

  let status = 0;
  let chunks = 0;
  while (status === 0) {
    status = ex.vshow_step(8_000_000);
    chunks += 1;
    if (chunks > 100) throw new Error(`${label}: machine did not terminate`);
  }
  check(`${label}: halted with status 0`, status === 1, `status ${status}`);

  const transcriptLen = ex.vshow_transcript_len();
  const transcript = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), transcriptLen));
  const frame = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_fb_ptr(), ex.vshow_fb_len()));
  const traceLen = ex.vshow_trace_len();
  const trace = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_trace_ptr(), traceLen));
  const instr = ex.vshow_instr_count();

  check(`${label}: transcript non-empty`, transcriptLen > 0, `${transcriptLen} bytes`);
  check(`${label}: transcript has the shell prompt`, transcript.includes('v-os>'));
  check(`${label}: transcript has README content`, transcript.includes('README'));

  let nonBackground = 0;
  const colours = new Set();
  for (let i = 0; i + 3 < frame.length; i += 4) {
    const r = frame[i], g = frame[i + 1], b = frame[i + 2];
    colours.add((r << 16) | (g << 8) | b);
    if (r !== BACKGROUND[0] || g !== BACKGROUND[1] || b !== BACKGROUND[2]) nonBackground += 1;
  }
  check(`${label}: framebuffer has text pixels`, nonBackground > 1000, `${nonBackground} pixels off-background`);
  check(`${label}: framebuffer has more than one colour`, colours.size > 1, `${colours.size} colours`);
  check(`${label}: instruction count > 0`, instr > 0n, `${instr} instructions fetched`);
  check(`${label}: parity golden transcript FNV-1a`, fnv1a(transcript) === PARITY_TRANSCRIPT_FNV, `0x${fnv1a(transcript).toString(16).padStart(16, '0')}`);
  check(`${label}: parity golden framebuffer FNV-1a`, fnv1a(frame) === PARITY_FRAMEBUFFER_FNV, `0x${fnv1a(frame).toString(16).padStart(16, '0')}`);
  check(`${label}: parity golden instr_count`, instr === PARITY_INSTR_COUNT, `${instr} instructions fetched`);
  check(`${label}: trace recorded steps`, traceLen > 0 && trace.toString('latin1').includes('halt'), `${traceLen} bytes`);

  return {
    status,
    instr,
    transcriptSha: sha256(transcript),
    frameSha: sha256(frame),
    transcript,
    frame,
  };
}

if (!readFileSync(wasmPath).length) {
  console.error(`FAIL wasm module missing at ${wasmPath} (run bash Showcase/build.sh first)`);
  process.exit(1);
}

const first = await bootAndRun('run 1');
const second = await bootAndRun('run 2');

if (first && second) {
  check('determinism: identical transcript bytes', first.transcriptSha === second.transcriptSha, first.transcriptSha);
  check('determinism: identical framebuffer bytes', first.frameSha === second.frameSha, first.frameSha);
  check('determinism: identical instruction count', first.instr === second.instr, `${first.instr} / ${second.instr}`);
  check(
    'transcript ends with a clean shutdown',
    first.transcript.toString('latin1').includes('goodbye'),
    JSON.stringify(first.transcript.toString('latin1').slice(-24)),
  );
}

// Bad-image negative on a FRESH instance: an out-of-bounds kernel ptr/len>0 must
// return -1 (not trap), and the instance must still boot from embedded images.
{
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  const ex = instance.exports;
  const oobPtr = ex.memory.buffer.byteLength + 65536;
  const badCreated = ex.vshow_create(oobPtr, 0, 16, 0);
  check('bad image: OOB kernel ptr returns -1', badCreated === -1, `status ${badCreated}`);
  const diagLen = ex.vshow_transcript_len();
  const diag = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), diagLen)).toString('latin1');
  check('bad image: diag mentions kernel bounds', diag.includes('kernel image') && diag.includes('out of bounds'), JSON.stringify(diag));
  const recovered = ex.vshow_create(0, 0, 0, 0);
  check('bad image: embedded create recovers (status 0)', recovered === 0, `status ${recovered}`);
  ex.vshow_free();
}

// Disk-OOB negative on a FRESH instance: an out-of-bounds disk ptr/len>0 must
// return -1 (not trap), and the instance must still boot from embedded images.
// The offset is far past the end (not +64 KiB): the kernel vec (72,603 B) is allocated
// before the disk bounds check, so a near-end ptr is not a stable out-of-bounds probe;
// measured memory after a full boot is 1,310,720 -> 7,340,032 B. +16 MiB stays OOB regardless.
{
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  const ex = instance.exports;
  const oobPtr = ex.memory.buffer.byteLength + 16 * 1024 * 1024;
  const badCreated = ex.vshow_create(0, oobPtr, 0, 16);
  check('bad disk: OOB disk ptr returns -1', badCreated === -1, `status ${badCreated}`);
  const diagLen = ex.vshow_transcript_len();
  const diag = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), diagLen)).toString('latin1');
  check('bad disk: diag mentions disk bounds', diag.includes('disk image') && diag.includes('out of bounds'), JSON.stringify(diag));
  const recovered = ex.vshow_create(0, 0, 0, 0);
  check('bad disk: embedded create recovers (status 0)', recovered === 0, `status ${recovered}`);
  ex.vshow_free();
}

// Kernel-cap negative on a FRESH instance: grow memory so the range is in bounds,
// but len = KERNEL_MAX_BYTES+1 must still be rejected with an 'exceeds' diag.
{
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  const ex = instance.exports;
  const start = ex.memory.buffer.byteLength;
  ex.memory.grow(16);
  const badCreated = ex.vshow_create(start, 0, KERNEL_MAX_BYTES + 1, 0);
  check('kernel cap: oversized kernel len returns -1', badCreated === -1, `status ${badCreated}`);
  const diagLen = ex.vshow_transcript_len();
  const diag = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), diagLen)).toString('latin1');
  check('kernel cap: diag mentions kernel exceeds', diag.includes('kernel image') && diag.includes('exceeds'), JSON.stringify(diag));
  const recovered = ex.vshow_create(0, 0, 0, 0);
  check('kernel cap: embedded create recovers (status 0)', recovered === 0, `status ${recovered}`);
  ex.vshow_free();
}

// Disk-cap negative on a FRESH instance: grow ~17 pages so the range is in bounds,
// but len = DISK_MAX_BYTES+1 must still be rejected with an 'exceeds' diag.
{
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  const ex = instance.exports;
  const start = ex.memory.buffer.byteLength;
  ex.memory.grow(17);
  const badCreated = ex.vshow_create(0, start, 0, DISK_MAX_BYTES + 1);
  check('disk cap: oversized disk len returns -1', badCreated === -1, `status ${badCreated}`);
  const diagLen = ex.vshow_transcript_len();
  const diag = Buffer.from(new Uint8Array(ex.memory.buffer, ex.vshow_transcript_ptr(), diagLen)).toString('latin1');
  check('disk cap: diag mentions disk exceeds', diag.includes('disk image') && diag.includes('exceeds'), JSON.stringify(diag));
  const recovered = ex.vshow_create(0, 0, 0, 0);
  check('disk cap: embedded create recovers (status 0)', recovered === 0, `status ${recovered}`);
  ex.vshow_free();
}

console.log('');
if (failures > 0) {
  console.error(`smoke: FAIL (${failures} assertion(s))`);
  process.exit(1);
}
console.log(`smoke: PASS — instructions=${first.instr} transcript=${first.transcriptSha} framebuffer=${first.frameSha}`);
