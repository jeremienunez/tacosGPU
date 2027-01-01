# GPU-resident greedy generation

The opt-in WebGPU path keeps the blocks, the keys and values, attention, the
logits and the greedy choice of each token on the graphics card. The dedicated
worker reads and verifies the local file, and runs the Rust tokenizer and UTF-8
decoder in WASM. It [follows the plan](WEBGPU.md#a-plan-followed-on-a-card) that
the engine counts from the file. The default CPU worker and the standalone
[projection API](WEBGPU.md) remain available.

## Use

See [hardware coverage](DEVICES.md) for the OnePlus and the two desktop
adapters. Those records are older than this path. The
[lab profiles](../research/prefill/README.md) for permanent KV sharing,
calibration and ordered RTX projections are separate builds. The normal build
below does not enable them. The 4B, 9B and 27B
[desktop study](../research/scaling/README.md) used BitGPU for inference.

Run `scripts/build_web.sh` and serve all of `artifacts/web` on one secure
origin, including the `gpu` subdirectory. Use a local file input to select a
published file: the [pinned Bonsai 1.7B Q1_0](MODEL.md) or one of the
[hybrid files](HYBRID.md). No weights are served by the site.

```js
import { loadBonsai } from "./index.mjs";

const settings = {
  activation: "int8", "activation-group": 32, "kv-format": "f32", "kv-home": "card",
  placement: "card", steps: 8, lanes: 16,
};
const model = await loadBonsai(file, { backend: "webgpu", settings, context: 512 });
try {
  console.log(model.backend, model.fallback);
  const answer = await model.generate(prompt, {
    maxNewTokens: 128,
    signal,
    onToken({text}) { output.append(document.createTextNode(text)); },
  });
  output.textContent = answer.text;
  console.log(answer.stop, answer.account);
} finally {
  model.dispose();
}
```

- The `context` is any length from 1 to the one that the file declares. Without
  it, it is that length. The card, the budget or the file may refuse it, each by
  its name. No smaller context takes its place. The card takes the places of a
  text [as the text goes on](WEBGPU.md#the-keys-and-values-that-follow-a-text),
  not those of the whole context when the model opens.
- `settings` are the choices of the plan. The module writes no default: what it
  needs and nobody gives is refused by its name. See the
  [client API](../web/index.d.mts).
- `gpu-budget-bytes` is optional. Without it, the card alone is the limit. It
  must hold the whole context, even for a short text.
- `activation` says what a table receives: `int8` rounds the values to 8 bits,
  with one scale for each group of `activation-group` values, and `float` does
  not. Keys and values stay F32.
- Without `maxNewTokens`, or with one past the room, the text goes to its end
  or to [that of the context](WEB.md#how-a-generation-ends). The card then
  chooses one token more than the room holds. It is only compared with the end
  of the text, never given.
- A card may have no memory for the next token before that end. The answer keeps
  its tokens, `stop` is `"memory"`, and the model stays open. A prompt whose
  places have no room is refused as `InsufficientMemory`, with the setting
  `context`.
- WebGPU and WebAssembly JSPI must be available in the worker. The processor
  stands in only when there is no card for the engine (`NoJSPI`,
  `BackendUnavailable`, `SoftwareCard`), and only for the file that it serves,
  the 1.7B. `model.fallback` then says why, and `model.backend` says what
  computes.
- Anything that the plan or the card refuses is a refusal, with its reason. No
  processor takes the place of a card that refuses the model.
- The worker takes one request at a time. A request that is aborted leaves the
  model open for the next one. After a lost card or a failure of the card,
  discard the partial answer and open the model again. No request is played
  again by itself, so no token comes twice.

## Device graph and memory

The worker reads the file by pieces, and counts its SHA-256 on the way. Each
piece goes to the card as it comes, so the file is never held whole. No token is
computed before the whole file is proven. The plan counts every buffer before
any of them is created. For the 1.7B at 512 tokens, with the settings above, once
a text fills the context:

| Device buffers | Bytes |
|---|---:|
| Packed Q1 weights and scales | 241,861,536 |
| Keys and values, 28 blocks at 512 slots | 117,440,512 |
| Gains and precomputed rotary pairs | 757,760 |
| Activations, positions, logits and reductions | 786,432 |
| Two readbacks of nine words | 72 |
| Total | 360,846,312 |

Only the keys and values follow the text. After 15 tokens of prompt and 128 of
answer, the card holds 256 places and 302,126,056 bytes in all. In the account of
a request, `card.bytes` is what the card holds when the request ends, and
`card.whole` what the whole context would take. While a text takes more places,
the card holds [one piece of one block](WEBGPU.md#the-keys-and-values-that-follow-a-text)
more.

[The plan](WEBGPU.md#the-plan-of-a-whole-model) covers the buffers of the card.
Allow additional room for the original file, WASM memory, JavaScript staging,
queue copies, driver alignment and pipelines. The largest buffer, the
43,680,672-byte embedding table, must fit one buffer and one binding of the card.

The [product shader](../crates/tacosgpu-gpu/kernels/binary/product.wgsl) of the
1.7B takes activations rounded to 8 bits by groups, or F32. Neither needs
subgroups or shader-f16. [Normalization](../crates/tacosgpu-gpu/kernels/norm.wgsl)
and [attention](../crates/tacosgpu-gpu/kernels/striped/attention.wgsl) use F32.
Ties in the final choice prefer the lower token ID. Matching a greedy trace does
not guarantee bit-identical logits or corpus-level accuracy. The GPU can differ
from the ordered F64 sums of the processor.

## Desktop checks and reproduction

Use the [browser test](../web/gpu/tests/generation.mjs) with Playwright
available to Node, `CHROME` set to the executable and `TACOSGPU_BONSAI_GGUF`
set to the pinned file. `CHROME_ARGS` accepts a JSON array for a test
browser. Set `HEADED=1 REQUIRE_HARDWARE=1 LONG=1` to require hardware and
the full 128-ID replay. The test checks the calls and the submissions that the
account gives, the bytes that the card holds, offline generation, device loss,
the refusal of a budget of one byte less and an aborted request. `LONG=1` also
opens the whole context that the file declares. [Recorded
requests](../web/gpu/tests/requests.mjs) are played with the token numbers of a
list, and compared with the answers of a reference.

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
