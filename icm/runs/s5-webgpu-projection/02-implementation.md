# TG-011 · Bounded Q1 projection implementation

W07 initially failed to compile because the planner was absent. The
first implementation also exposed a signed/unsigned bound mismatch.
[The planner](../../../crates/tacosgpu-gpu/src/lib.rs) uses u64
intermediates, takes the minimum of the binding, dispatch and budget
constraints, then adjusts for the 4-byte alignment of a transfer.
[Tests](../../../crates/tacosgpu-gpu/tests/tiles.rs) exhaust small
shapes, including an odd number of 18-byte blocks. The same crate
targets WASM to validate each tile and compute the existing scalar
projection when WebGPU cannot complete a request. No core change.

- [index.mjs](../../../web/gpu/index.mjs) admits an immutable tensor
  Blob and snapshots a finite F32 input. It never publishes a partial
  output. Failure on the GPU path restarts from the first row in WASM.
- [device.mjs](../../../web/gpu/device.mjs) owns a device per operation.
  Four reusable buffers, private error scopes and one outstanding
  readback bound the dispatch. Queue and runtime overhead are separate.
- [q1.wgsl](../../../web/gpu/q1.wgsl) selects the half-word at each
  scale and the bit at each column. Each workgroup owns a row.
  Its F32 reduction has a different order than the scalar F64 sum.
- [The Node tests](../../../web/gpu/tests/module.mjs) and W07 run
  in the core workflow. [The browser test](../../../web/gpu/tests/browser.mjs)
  requires a real WebGPU implementation. It distinguishes hardware from
  fallback adapters and accepts the pinned file for a full matrix check.
  Run `scripts/build_gpu.sh`, `node web/gpu/tests/module.mjs`, then
  `node web/gpu/tests/browser.mjs` with local Playwright and Chrome.
  The [declarations](../../../web/gpu/index.d.mts) have a strict type test.

This operation is independent of generation. It deliberately accepts a
tensor range already extracted from a verified file. Device loss replays
the operation alone. It does not resume a model session. The Rust and JS
parts depend only on the workspace and the host runtime in production.
