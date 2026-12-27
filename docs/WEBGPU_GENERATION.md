# Greedy Bonsai with WebGPU projections

This optional TG-011 path runs the [pinned Bonsai model](MODEL.md)
in the [single-worker API](WEB.md). Every Q1_0 matrix-vector product
uses the [baseline WGSL kernel](../web/gpu/q1.wgsl). Rust in WASM
handles model verification, tokenization, embedding lookup, normalization,
rotary positions, attention, the F32 KV cache, activations, greedy choice
and UTF-8 output. The default `auto` and explicit `scalar` modes stay on CPU.

## Use

Run `scripts/build_web.sh` and serve the full `artifacts/web` directory,
including `gpu/`, on a secure origin. Enable module workers and WASM.
Select the pinned GGUF locally. The model stays off the server.

```js
import { loadBonsai } from "./index.mjs";

async function generate(file, prompt, output, signal) {
  const model = await loadBonsai(file, {
    backend: "webgpu", gpuBudgetBytes: 243099464, signal,
  });
  try {
    console.log(model.backend, model.fallback);
    const answer = await model.generate(prompt, {
      maxNewTokens: 128,
      signal,
      onToken({ text }) { output.append(document.createTextNode(text)); },
    });
    output.textContent = answer.text;
    return { stop: answer.stop, gpu: answer.gpu };
  } finally {
    model.dispose();
  }
}
```

The [types](../web/index.d.mts) require a positive 32-bit integer device
budget in bytes. An absent or malformed value rejects with `InvalidBudget`.
WebGPU requires a compatible device and JSPI in the worker. If startup
cannot prepare that path, the worker selects the usual SIMD or scalar
module and reports the reason in `model.fallback`. For GPU-only checks
require `model.backend === "webgpu"` before generation. Software adapters
can implement WebGPU. The desktop test checks the actual adapter separately.

During generation, a device loss or submission failure rejects the
request with `DeviceLost` or `GPUError` and terminates the worker. No
automatic replay follows a streamed ID. Discard any partial answer and
load a fresh model to retry, for example on CPU. The normal
[busy, abort, disposal and request limits](WEB.md#lifecycle) still apply.

## Ownership and memory

A separate `webgpu.wasm` binary imports `env.project`. The worker wraps
this import in `WebAssembly.Suspending` and the generation entry in
`WebAssembly.promising`. Each call from [Projection](../crates/tacosgpu-web/src/device.rs)
lends the current validated packed matrix, input and output to one
[worker-side operation](../web/gpu/generation.mjs). No other call may
enter WASM while that operation is pending. The host writes the exact
output slice before resuming the Rust stack. On failure it discards
the instance. JS retains only numerical offsets into the sealed model
and obtains fresh views after potential memory growth.

The [resident plan](../crates/tacosgpu-web/src/resident.rs) admits
the pinned shapes only. The worker keeps one device and pipeline. Each
table is uploaded lazily at first use and stays on the GPU between
requests. The device needs room for at least 6,144 workgroups in one
dimension and a 1,769,472-byte storage binding and buffer, in addition
to the [kernel limits](WEBGPU.md#limits). The head uses whole-row
tiles capped by the storage, buffer and dispatch limits. Each tile has
one weight buffer. After each dispatch the valid output range is copied
into the corresponding readback range. One map per projection completes
before the next projection begins.

| Explicit GPU buffers per worker | Bytes |
|---|---:|
| 28 blocks × 7 packed matrices and the shared token table | 241,861,536 |
| Input, up to 6,144 F32 | 24,576 |
| Output, up to 151,669 F32 | 606,676 |
| Readback | 606,676 |
| Total | 243,099,464 |

This sum excludes [WASM memory](WEB.md#budgets), the original file,
queue staging, pipeline objects, driver allocation granularity and
browser overhead. A device can still fail to allocate a buffer. Each
additional worker has independent budgets. There is no memory paging.

## What to check

Each successful GPU answer includes the following counters.

- `blocks` counts individual projections, seven per block on every
  prompt and emitted ID. Greedy feeds the final emitted ID back too.
- `heads` counts scoring calls, including a possible final EOS.
  `dispatches` counts all tiles across both kinds. `tileRows` is the
  planned maximum number of rows for the head.
- `uploads` counts newly uploaded matrices in this request, `tables`
  counts all resident matrices, and `gpuBytes` sums requested buffer sizes.

To reproduce in Chrome, install Playwright locally, set `CHROME` and
`TACOSGPU_BONSAI_GGUF` to the browser and pinned file paths, and run

```sh
scripts/build_web.sh
node web/tests/module.mjs
HEADED=1 REQUIRE_HARDWARE=1 node web/gpu/tests/generation.mjs
HEADED=1 REQUIRE_HARDWARE=1 LONG=1 node web/gpu/tests/generation.mjs
```

The [test](../web/gpu/tests/generation.mjs) uses loopback, disconnects
after loading, independently counts actual dispatch calls, and compares
the public one-token fixture followed by eight IDs or the 128-ID
[native digest](../crates/tacosgpu-cli/src/engine/pinned.rs). It then
induces device loss, tests a one-byte budget shortfall and cancels a
fresh GPU request. Extra Chrome switches are accepted through
`CHROME_ARGS` as a JSON array. Timings include test instrumentation.
The WGSL reduction sums in F32 and can change other choices relative
to the ordered F64 CPU sum. Matching these greedy IDs establishes
neither general logit parity nor a speedup.
