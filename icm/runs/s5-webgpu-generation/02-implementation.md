# TG-011 · Worker implementation

- `eae0698` adds [Q1Matrix::packed_bytes](../../../crates/tacosgpu-core/src/q1.rs)
  and checks that even a stripe returns the exact borrowed range. No core
  allocation or unsafe code. W08 first failed to compile due to the absent
  resident module. `41b037e` adds the [plan](https://github.com/jeremienunez/tacosGPU/blob/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5/crates/tacosgpu-web/src/resident.rs),
  checks it against the reference directory, and enables a separate
  [WASM projection strategy](https://github.com/jeremienunez/tacosGPU/blob/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5/crates/tacosgpu-web/src/device.rs).
  Its host call lends exactly one matrix, input and mutable result. The
  worker rejects overlap and never calls into WASM during a suspension.
- `49b0366` builds an opt-in module with a third required import.
  [The worker](../../../web/worker.mjs) selects it only for an explicit
  request. It falls back to CPU before model loading if device preparation
  fails. [The GPU module](../../../web/gpu/generation.mjs) owns a single
  device and pipeline. It keys immutable tables by their offset and
  copies head tiles into one readback. A failed operation terminates
  the worker and discards all state. It cannot replay an emitted ID.
- `4d435bf` checks the CPU type contract, missing JSPI and
  [browser cases](../../../web/gpu/tests/generation.mjs), including
  independent interception of dispatches. See the [usage and
  reproduction guide](../../../docs/WEBGPU_GENERATION.md). Run the
  workspace tests, build the web modules, check the ABI with Node,
  then test Chrome with and without `LONG=1`.

The [original projection API](../../../docs/WEBGPU.md) remains available.
Generation requires all pinned tables to fit on the device. Actual driver
costs fall outside the explicit buffer budget. The prototype keeps one
readback per projection and uses WGSL F32 reductions. Neither full GPU
placement nor bitwise equality of logits is a requirement of this run.
