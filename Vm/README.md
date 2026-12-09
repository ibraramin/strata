# Vm/ — `vmachine`, the shared machine runner

The single host-I/O-free runner core used by both wrappers: the native CLI (`Tools/vrun`)
and the wasm exhibit (`Showcase/vshow`). It exists so the two can never drift: image
validation and boot/device mapping (`validate`, `boot`), the GPU memory view and drain
(`GpuMemory`, `drain_gpu`), and one machine step (`step_once` — timer sync → state handling
with WFI fast-forward → caller budget decision → observational fetch32 → step → GPU drain)
live here exactly once. `no_std` + `alloc`, no external dependencies, no host I/O.

Wrapper policies stay in the wrappers:

- `vrun` keeps CLI parsing, `--keys` handling, `--trace`-gated fetch (passes `want_fetch`),
  trace formatting/file output, diagnostics, exit codes, PNG frame-out and transcript output.
  A GPU-drain error aborts its run.
- `vshow` keeps the C ABI, `thread_local!` session, cumulative `MAX_STEPS` + slice budget
  policy (passed to `step_once` as a `Budget` decision), status-int mapping, trace ring and
  formatting, transcript sync and the embedded images. A GPU-drain error appends a transcript
  diagnostic and reports its error status.

`step_once` returns unformatted trace data (PCs, fetch word, step tag via `step_tag`); string
formatting is wrapper-owned. Native↔wasm parity is pinned by golden tests on both sides
(`Tools/vrun/tests/smoke.rs::parity_golden_…` and `Showcase/test/smoke.mjs`) asserting the
same transcript/framebuffer FNV-1a constants and fetched count for the canonical script.
