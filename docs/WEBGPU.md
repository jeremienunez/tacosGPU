# WebGPU · Q1_0 matrix by vector

The first TG-011 operation projects a single vector through one table of
[GGML Q1_0 weights](FORMAT.md#interleaved-ggml-q1_0-payload). The
[Rust planner](../crates/tacosgpu-gpu/src/lib.rs) chooses a number of
whole rows per upload. The [browser module](../web/gpu/index.mjs) submits
the [WGSL kernel](../web/gpu/q1.wgsl). The same WASM module checks each
tile and supplies the existing scalar projection when requested or
when GPU execution fails.

This API runs an isolated projection. For end-to-end inference see
[greedy Bonsai with WebGPU projections](WEBGPU_GENERATION.md).

## Build and run

Install the `wasm32-unknown-unknown` target for Rust. From the project root
run the following commands.

```sh
scripts/build_gpu.sh
node web/gpu/tests/module.mjs
```

Serve the contents of `artifacts/gpu` together over a secure origin.
Use a JavaScript MIME type for the modules. Load the bridge in a dedicated
worker to keep validation and potential CPU replay off the UI thread.
This example constructs the [Q11](../features/quantization.feature) row.

```js
import { loadProjection } from "./index.mjs";

const project = await loadProjection();
const row = new Uint8Array(18);
row[1] = 0x38;
row[2] = 0x81;
row[3] = 1;
row[17] = 0x80;
const result = await project({
  weights: new Blob([row]),
  rows: 1,
  input: new Float32Array(128).fill(1),
  budgetBytes: 540,
});
console.log(result.backend, result.output[0]); // -60 on either path
```

Pass `null` to `loadProjection` to force the Rust reference. The
[declarations](../web/gpu/index.d.mts) describe the arguments and
failure codes. A model caller must verify the model, extract exactly
the desired tensor range as a Blob or File slice and supply its shape.
The projection validates the dimensions, scales and input values.
It cannot authenticate the file or infer which table was selected.

## Limits

Let C be the number of input floats, a positive multiple of 128, and T
the row count of a tile. The input and result use little-endian F32.
The [four GPU buffers](../web/gpu/device.mjs) have the following sizes.

| Allocation | Bytes |
|---|---:|
| Input | 4 × C |
| Packed weights | 18 × (C / 128) × T, rounded up to 4 |
| Output | 4 × T |
| Readback | 4 × T |

The total must fit the supplied positive 32-bit byte budget. Each
allocation must fit both the device buffer limit and the storage binding
limit, with a conservative signed 32-bit bound for WASM slices. There
is one workgroup per row. The count also respects the device's maximum
dispatch dimension. An odd number of blocks adds two zero padding bytes
only at the end of the transfer. Each readback completes before reuse.
Only valid rows in the last tile are dispatched and copied.

The budget also bounds the full host result separately. Allow room in
addition to the four GPU buffers for the result, input snapshot, a Blob
slice read into JavaScript, the three WASM rows (input, a packed tile
and an output tile), the original file and runtime overhead. The
`gpuBytes` field reports the planned size of the four buffers for the
attempt, including a failed GPU dispatch. It is zero when no GPU dispatch
was prepared. This count cannot estimate process RSS or driver allocations.
Concurrent calls require independent budgets.

## Numerical behavior and recovery

Each of 64 lanes reads two signs per block. For every scale, WGSL picks
the correct half of its word and reconstructs the F32 value, including
binary16 subnormals. A clear sign bit negates that scale. The baseline
requests no optional features. It uses F32 products and a workgroup
tree reduction. The [scalar implementation](../crates/tacosgpu-core/src/q1.rs)
sums ordered F32 products into F64. Rounding can differ. The exact toy
vectors and the per-row tolerance for one pinned matrix are documented
in the [validation record](../icm/runs/s5-webgpu-projection/03-validation.md).
They give no general error bound or throughput estimate.

An unavailable adapter, insufficient device limits, unsafe F32 range
or failed dispatch selects WASM. Each projection owns its device and
buffers. After device loss the module discards partial GPU output,
replays every row in the same request and returns `backend: "wasm"`
with a fallback reason. Failure to load the WASM runtime, malformed
payload, a budget too small for one tile or a local read failure ends
the operation with an error. There is no model state to resume.

## Optional browser check

Install Playwright locally in the development environment and use a
Chrome executable that supports WebGPU. The test starts an isolated
loopback server that serves only the runtime files and a blank file
input. Set `TACOSGPU_BONSAI_GGUF` to the [pinned GGUF](MODEL.md) to
add all 2,048 rows of its first attention query projection. The model
stays local. Without this variable only synthetic cases run.

```sh
CHROME=/path/to/chrome HEADED=1 REQUIRE_HARDWARE=1 node web/gpu/tests/browser.mjs
```

`CHROME_ARGS` accepts a JSON array of extra switches for an isolated
test browser. The hardware check requires an explicit non-fallback
adapter report. Omit it to test a software backend separately.
