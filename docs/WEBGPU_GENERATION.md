# GPU-resident greedy generation

The opt-in WebGPU path keeps the 28 blocks, F32 KV cache, normalization,
rotary transforms, attention, gated feed-forward layers, logits and greedy
token choice on the device. The dedicated worker verifies the local file
and runs the Rust tokenizer and UTF-8 decoder in WASM. The default CPU
worker and the standalone [projection API](WEBGPU.md) remain available.

## Use

See [hardware coverage](DEVICES.md) for the OnePlus and the two desktop
adapters. The [lab profiles](../research/prefill/README.md) for permanent
KV sharing, calibration and ordered RTX projections are separate builds.
The normal build below does not enable them. The 4B, 9B and 27B
[desktop study](../research/scaling/README.md) used BitGPU for inference.

Run `scripts/build_web.sh` and serve all of `artifacts/web` on one secure
origin, including the `gpu` subdirectory. Use a local file input to select
the [pinned Bonsai 1.7B Q1_0](MODEL.md). No weights are served by the site.

```js
import { loadBonsai } from "./index.mjs";

const model = await loadBonsai(file, {
  backend: "webgpu", gpuBudgetBytes: 384 * 1024 * 1024, precision: "int8", context: 512,
});
try {
  console.log(model.backend, model.fallback);
  const answer = await model.generate(prompt, {
    maxNewTokens: 128,
    signal,
    onToken({text}) { output.append(document.createTextNode(text)); },
  });
  output.textContent = answer.text;
  console.log(answer.stop, answer.gpu);
} finally {
  model.dispose();
}
```

- This variant holds the [context](WEB.md#context) of its kernels, 512 tokens,
  until its plan is computed from the model file. It refuses any other with
  `UnsupportedContext`, and so the length that the file declares when no
  context is given.
- The caller gives a positive integer budget in bytes and a `precision`: no
  file says them, and the module writes no default. `int8` quantizes the
  activations, `f32` does not. Both retain F32 KV.
- Without `maxNewTokens`, or with one past the room, the text goes to its end
  or to [that of the context](WEB.md#how-a-generation-ends). The device then
  chooses one token more than the room holds. It is only compared with the end
  of the text, never given.
- WebGPU and WebAssembly JSPI must be available in the worker. Before
  generation, missing support, a device limit or insufficient budget
  selects a CPU backend with a fallback reason. Check `model.backend`.
  That fallback exists at the context of the kernels only: another one
  is refused first, whatever kept the device away.
  A WebGPU implementation can be software. The desktop validation also
  checks the adapter vendor and fallback flag.
- Invalid input leaves the model usable. The worker accepts one request
  at a time. On active device loss, a GPU failure or cancellation, discard
  the partial response and reopen. No replay duplicates streamed tokens.
  Terminating a worker releases its instance and device resources. See
  the [client API](../web/index.d.mts).

## Device graph and memory

`webgpu.wasm` enters [a single service loop](../crates/tacosgpu-web/src/device.rs)
once per verified model. JSPI keeps the tokenizer, per-layer gains,
checked Q1 views and 512-position rotation table live across requests.
The host copies input only while Rust awaits it. No typed array view
across a possible memory growth and no WASM reentry during suspension.
The [loader](../web/gpu/tables.mjs) separates masks and binary16 scales
in bounded chunks and uploads each of the 197 source tables once.
Q/K/V and gate/up share their respective projections. The output head
reuses the token embedding weights.

| Device buffers | Bytes |
|---|---:|
| Packed Q1 weights and scales | 241,861,536 |
| Keys and values, 28 blocks at 512 slots | 117,440,512 |
| Gains and precomputed rotary pairs | 757,760 |
| Activations, positions, logits and reductions | 786,432 |
| Two readbacks of nine words | 72 |
| Total | 360,846,312 |

The [plan](../crates/tacosgpu-web/src/resident.rs) covers explicit GPU
buffers. Allow additional room for the original file, WASM memory, JavaScript
staging, queue copies, driver alignment and pipelines. Each worker owns
its own budget. A single storage binding must fit the 43,680,672-byte
embedding table. The KV buffer binds one 4 MiB slice per layer.

[Command recording](../web/gpu/graph.mjs) advances a GPU cursor through
the prompt and generated positions. Every request starts at position zero.
Each block overwrites the current K/V row before attending to its prefix.
Keys are packed in stripes of 32 positions and values are grouped by head.
The last prompt position predicts the first token. The next step consumes
that ID directly. A final ID need not be fed back into a discarded session.

The [device loop](../web/gpu/generation.mjs) submits at most eight
positions at a time, with bounded prompt work. The first token is read
immediately. Later IDs arrive in batches of up to eight, with two slots
for overlapping submission and readback. Each transfer contains an error
word and IDs. At EOS, speculative work can finish but Rust discards the
suffix, including the stop ID. Reported counters include this work.
For 15 input and 128 output IDs at the limit the graph does 27,832 block
projections and 128 heads, with 19 submissions and 17 readbacks.
`uploads` counts new table uploads during that request, normally zero.
`tables` counts the already resident matrices.

The [product shader](../web/gpu/products.wgsl) uses groups of 32
symmetric signed INT8 activations with seven magnitude planes and one sign
plane. It sums selected magnitudes by popcount, subtracts the complement
and applies both scales. The F32 path builds eight signed sums per four
inputs and uses sign symmetry for the other eight. Neither requires
subgroups or shader-f16. The Xe-LPG layout uses four cooperating lanes
per pair of rows, other adapters use sixteen. [Normalization and attention](../web/gpu/state.wgsl)
use F32. Ties in the final selection prefer the lower token ID.
Matching a greedy trace does not guarantee bit-identical logits or
corpus-level accuracy. Both GPU paths can differ from ordered CPU F64 sums.

## Desktop checks and reproduction

Use the [browser test](../web/gpu/tests/generation.mjs) with Playwright
available to Node, `CHROME` set to the executable and `TACOSGPU_BONSAI_GGUF`
set to the pinned file. `CHROME_ARGS` accepts a JSON array for a test
browser. Set `HEADED=1 REQUIRE_HARDWARE=1 LONG=1` to require hardware and
the full 128-ID replay. The test checks dispatches, actual map calls,
offline generation, device loss, budget fallback and abort.

For the optional paired benchmark, clone [BitGPU](https://github.com/stfurkan/bitgpu)
outside this workspace. The build below uses Node 24 and esbuild from
the development environment. The comparison imports the local engine,
manifest and auxiliary table. No external runtime code is vendored.

```sh
export BITGPU_REPO=/absolute/path/to/bitgpu
export BITGPU_MODULE=/absolute/path/to/bitgpu.mjs
(
  cd "$BITGPU_REPO" || exit 1
  git checkout --detach fb2d6c00a9a6800a1d92722b87af03007c59ab10
  node scripts/gen-shaders.ts
  esbuild src/index.ts --bundle --platform=browser --target=es2023 --format=esm --outfile="$BITGPU_MODULE"
)
scripts/build_web.sh
VENDOR=nvidia PRECISION=int8 node web/gpu/tests/comparison.mjs artifacts/web artifacts
```

Use `VENDOR=intel` for Intel and `PRECISION=f32` for the floating path.
`FLAGS` is an optional JSON array of Chrome flags for this benchmark.
See the [desktop comparison](../icm/runs/s5-resident-decode/03-validation.md)
for exact hardware, measurement boundaries and limitations.

### Longer paired input

The [128-input desktop results](../icm/runs/s6-long-input/03-validation.md)
include both latency and decode rates for NVIDIA and Intel.
The default comparison uses the 15-token fixture. Select the second
[fixed workload](../web/gpu/tests/workload.mjs) with `INPUT_TOKENS=128`.
The two cases write separate files. Both allow 128 new tokens and
validate the whole continuation against the native reference.

```sh
INPUT_TOKENS=128 VENDOR=nvidia PRECISION=int8 \
  node web/gpu/tests/comparison.mjs artifacts/web artifacts
```

The long case extends the sequence of even numbers through 66 with
a final comma and space. For this particular pinned input, each digit
is one token. The check uses the tokenizer's IDs for commas and spaces
too. To reproduce the native output hash with Bash and the release CLI
from the repository root, stop if the CLI fails or the trace is short.

```sh
set -eo pipefail
mkdir -p artifacts
node --input-type=module -e '
  import { workload } from "./web/gpu/tests/workload.mjs"
  process.stdout.write(workload("128").prompt)
' | target/release/tacosgpu --model "$TACOSGPU_BONSAI_GGUF" \
      --context 512 --max-new-tokens 128 --trace-ids >/dev/null 2>artifacts/trace.txt
test "$(tail -1 artifacts/trace.txt)" = "stop Limit"
test "$(grep -c '^token ' artifacts/trace.txt)" = 128
awk '/^token / { printf "%s%s", sep, $2; sep=" " }' artifacts/trace.txt | sha256sum
```
