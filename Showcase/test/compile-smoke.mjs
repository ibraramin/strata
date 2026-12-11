#!/usr/bin/env node
// P3 Stage-1 node smoke gate for the host-side compile-and-run harness (`vcompile_*`).
//
// Instantiates the raw-C-ABI wasm module (no imports), asserts the `vcompile_*` export
// surface, writes V-lang source bytes into exported linear memory (into freshly grown
// scratch pages past the previous end of memory, so the module's own allocator can only
// grow beyond them), compiles+runs it via `vcompile_run`, and asserts: clean halt, empty
// diagnostics, assembly containing `_start:`/`call main`, the exact UART transcript, a
// non-zero instruction count, byte-identical results on a second run, and a frontend-error
// result (status 1, `snippet.vl:` diagnostics) for a type-error snippet.
//
// Exit 0 = pass; exit 1 = any failed assertion. No files are written.

import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const wasmPath = join(here, '..', 'dist', 'vshow.wasm');
const EXPORTS = [
  'vcompile_run', 'vcompile_status',
  'vcompile_diag_ptr', 'vcompile_diag_len',
  'vcompile_asm_ptr', 'vcompile_asm_len',
  'vcompile_transcript_ptr', 'vcompile_transcript_len',
  'vcompile_instr_count',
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

// Same preset source as the native test in Showcase/vshow/src/compile.rs.
const PRESET = String.raw`
const UART_TX: u32 = 0x701000;

fn putc(c: u8) {
    mmio_write8(UART_TX, c);
}

fn puts(s: *u8) {
    var i: u32 = 0;
    while s[i] != 0 {
        putc(s[i]);
        i += 1;
    }
}

fn putu(n: i32) {
    if n >= 10 {
        putu(n / 10);
    }
    putc((n % 10 + 48) as u8);
}

#[entry]
fn main() -> i32 {
    var a: i32 = 0;
    var b: i32 = 1;
    for i in 0..10 {
        let next: i32 = a + b;
        a = b;
        b = next;
    }
    puts("fib(10)=");
    putu(a);
    putc('\n');
    return 0;
}
`;

const TYPE_ERROR = '#[entry]\nfn main() -> i32 { return "x"; }\n';
const EXPECTED_TRANSCRIPT = 'fib(10)=55\n';

let failures = 0;
function check(name, ok, detail) {
  if (ok) {
    console.log(`PASS ${name}${detail === undefined ? '' : ` — ${detail}`}`);
  } else {
    failures += 1;
    console.error(`FAIL ${name}${detail === undefined ? '' : ` — ${detail}`}`);
  }
}

if (!readFileSync(wasmPath).length) {
  console.error(`FAIL wasm module missing at ${wasmPath} (run bash Showcase/build.sh first)`);
  process.exit(1);
}

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const ex = instance.exports;

const missing = EXPORTS.filter((name) => typeof ex[name] !== 'function');
check('export surface', missing.length === 0, missing.length ? `missing ${missing.join(', ')}` : `${EXPORTS.length} vcompile_* exports`);
const actualExports = Object.keys(ex).sort();
const missingExact = EXPECTED_EXPORTS.filter((name) => !actualExports.includes(name));
const extraExact = actualExports.filter((name) => !EXPECTED_EXPORTS.includes(name));
check(
  'exact export set',
  JSON.stringify(actualExports) === JSON.stringify(EXPECTED_EXPORTS),
  missingExact.length || extraExact.length
    ? `missing ${missingExact.join(', ') || '(none)'}; extra ${extraExact.join(', ') || '(none)'}`
    : `${actualExports.length} exports`,
);
check('memory exported', ex.memory instanceof WebAssembly.Memory);
if (missing.length || !(ex.memory instanceof WebAssembly.Memory)) {
  process.exit(1);
}

// Writes `text` into freshly grown scratch pages at the end of linear memory and returns
// [ptr, len]. Growing from JS first means the module allocator's sbrk can only extend
// memory beyond the scratch pages, never into them.
function writeSource(text) {
  const bytes = Buffer.from(text, 'utf8');
  const start = ex.memory.buffer.byteLength;
  ex.memory.grow(Math.ceil(bytes.length / 65536) + 1);
  new Uint8Array(ex.memory.buffer, start, bytes.length).set(bytes);
  return [start, bytes.length];
}

// Same scratch-page write as `writeSource`, for raw byte strings (e.g. invalid UTF-8).
function writeBytes(bytes) {
  const start = ex.memory.buffer.byteLength;
  ex.memory.grow(Math.ceil(bytes.length / 65536) + 1);
  new Uint8Array(ex.memory.buffer, start, bytes.length).set(bytes);
  return [start, bytes.length];
}

function readText(ptrFn, lenFn) {
  const len = lenFn();
  return Buffer.from(new Uint8Array(ex.memory.buffer, ptrFn(), len)).toString('utf8');
}

function compileAndRun(label, source) {
  const [ptr, len] = writeSource(source);
  const status = ex.vcompile_run(ptr, len);
  return {
    status,
    storedStatus: ex.vcompile_status(),
    diag: readText(ex.vcompile_diag_ptr, ex.vcompile_diag_len),
    asm: readText(ex.vcompile_asm_ptr, ex.vcompile_asm_len),
    transcript: readText(ex.vcompile_transcript_ptr, ex.vcompile_transcript_len),
    instr: ex.vcompile_instr_count(),
  };
}

const first = compileAndRun('run 1', PRESET);
check('run 1: status 0 (COMPILE_OK)', first.status === 0 && first.storedStatus === 0, `status ${first.status}`);
check('run 1: diag empty', first.diag === '', JSON.stringify(first.diag));
check('run 1: asm contains _start:', first.asm.includes('_start:'));
check('run 1: asm contains call main', first.asm.includes('call main'));
check('run 1: transcript exact', first.transcript === EXPECTED_TRANSCRIPT, JSON.stringify(first.transcript));
check('run 1: instr_count > 0', first.instr > 0n, `${first.instr} instructions`);

const second = compileAndRun('run 2', PRESET);
check('determinism: identical status', second.status === first.status, `status ${second.status}`);
check('determinism: identical transcript', second.transcript === first.transcript, JSON.stringify(second.transcript));
check('determinism: identical asm', second.asm === first.asm, `${second.asm.length} bytes`);
check('determinism: identical instr_count', second.instr === first.instr, `${second.instr}`);

const errorRun = compileAndRun('error', TYPE_ERROR);
check('type error: status 1 (COMPILE_FRONTEND_ERROR)', errorRun.status === 1 && errorRun.storedStatus === 1, `status ${errorRun.status}`);
check('type error: diag mentions snippet.vl', errorRun.diag.includes('snippet.vl'), JSON.stringify(errorRun.diag.split('\n')[0] ?? ''));
check('type error: no transcript', errorRun.transcript === '');

const invalidBytes = new Uint8Array([0xff, 0xfe, 0x61, 0x80, 0x62]);
const [invalidPtr, invalidLen] = writeBytes(invalidBytes);
const invalidStatus = ex.vcompile_run(invalidPtr, invalidLen);
const invalidDiag = readText(ex.vcompile_diag_ptr, ex.vcompile_diag_len);
check('invalid UTF-8: status 7 (COMPILE_INVALID_INPUT)', invalidStatus === 7 && ex.vcompile_status() === 7, `status ${invalidStatus}`);
check('invalid UTF-8: diag mentions UTF-8', invalidDiag.includes('UTF-8'), JSON.stringify(invalidDiag));

// Out-of-bounds pointer/length negatives (each len ≤ 64 KiB so the size cap does
// not mask the bounds check): must return status 7, not trap.
function badRun(ptr, len) {
  const status = ex.vcompile_run(ptr, len);
  return { status, diag: readText(ex.vcompile_diag_ptr, ex.vcompile_diag_len) };
}
const beyond = badRun(ex.memory.buffer.byteLength + 65536, 16);
check('OOB ptr beyond memory: status 7', beyond.status === 7 && ex.vcompile_status() === 7, `status ${beyond.status} diag=${JSON.stringify(beyond.diag)}`);
check('OOB ptr beyond memory: diag mentions bounds', beyond.diag.includes('out of bounds'), JSON.stringify(beyond.diag));

const overflow = badRun(0xfffffff0, 0x20);
check('OOB ptr+len overflow: status 7', overflow.status === 7 && ex.vcompile_status() === 7, `status ${overflow.status} diag=${JSON.stringify(overflow.diag)}`);
check('OOB ptr+len overflow: diag mentions bounds', overflow.diag.includes('out of bounds'), JSON.stringify(overflow.diag));

const nullPtr = badRun(0, 16);
check('OOB null ptr with len>0: status 7', nullPtr.status === 7 && ex.vcompile_status() === 7, `status ${nullPtr.status} diag=${JSON.stringify(nullPtr.diag)}`);
check('OOB null ptr with len>0: diag mentions bounds', nullPtr.diag.includes('out of bounds'), JSON.stringify(nullPtr.diag));

// Oversized source negative: 65537 zero bytes (> 64 KiB cap) must return status 7
// with a 'too large' diag, not run the pipeline.
{
  const [bigPtr, bigLen] = writeBytes(new Uint8Array(65537));
  const bigStatus = ex.vcompile_run(bigPtr, bigLen);
  const bigDiag = readText(ex.vcompile_diag_ptr, ex.vcompile_diag_len);
  check('oversized source: status 7 (COMPILE_INVALID_INPUT)', bigStatus === 7 && ex.vcompile_status() === 7, `status ${bigStatus}`);
  check('oversized source: diag mentions too large', bigDiag.includes('too large'), JSON.stringify(bigDiag));
}

// Instance unpoisoned: a valid run still succeeds after the negatives.
const afterBad = compileAndRun('after OOB', PRESET);
check('after OOB negatives: valid run status 0', afterBad.status === 0 && afterBad.storedStatus === 0, `status ${afterBad.status}`);
check('after OOB negatives: transcript exact', afterBad.transcript === EXPECTED_TRANSCRIPT, JSON.stringify(afterBad.transcript));

console.log('');
if (failures > 0) {
  console.error(`compile-smoke: FAIL (${failures} assertion(s))`);
  process.exit(1);
}
console.log(`compile-smoke: PASS — instructions=${first.instr} asm=${first.asm.length} bytes`);
