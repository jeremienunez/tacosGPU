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

## The plan of a whole model

Before anything is created on a card, the engine counts what a model asks of it. From the
directory of the file, the settings and the limits that the card offers, the plan gives:

- every buffer, its bytes and what it serves;
- every kernel, with its lanes, the memory of its groups, its bindings and the value of each
  constant that its shader leaves open;
- every call of a token, in order, with its groups and the buffer of each binding;
- each limit to ask of the card, with the value that is needed and no more.

The [pinned 1.7B](MODEL.md) and the [hybrid files](HYBRID.md) go through the same plan. No page
runs it yet: its kernels come with the next slice, and until then a page opens the 1.7B alone,
at 512 tokens.

Nothing is created for a plan that is refused, and nothing smaller takes its place:

| Refused | The refusal names |
| --- | --- |
| a context that is null, or longer than the one that the file declares | the setting `context` and both lengths |
| a value of a setting that has no kernel, such as `float` for a hybrid file, groups of other than 32 activations, or keys and values of 16 bits | the setting and what the kernels take |
| a list of homes that is not one for each block | the setting `placement` and both counts |
| a block on the processor beside others on the card | the setting `placement` and the first of these blocks |
| a dimension of the file that the kernels do not take | the dimension, its value and what it must be |
| a limit that the card does not tell, or that is too low | the limit, the buffer or the kernel that needs the most of it, both values, and the setting that the buffer follows |
| the time of each pass, on a card that does not take it | the setting `timed` and the function that is missing |
| a size past 64 bits, or a figure past the 32 bits of a shader | the buffer or the kernel, and the setting that the buffer follows |
| a budget that does not hold the whole context asked for | the setting `gpu-budget-bytes` and both totals |

Sizes are counted on 64 bits. Only `timed` needs an optional function of the card.

The keys and values of a text are counted by place: the plan says what one token keeps in each
block, and what the whole context would take. It does not say who holds these places.

### How it is built, and where to add

Each object of [tacosgpu-gpu](../crates/tacosgpu-gpu/src/lib.rs) knows one thing. Its tests hold
all of them to the same contract.

| Object | What it alone knows |
| --- | --- |
| a [kernel](../crates/tacosgpu-gpu/src/kernel/mod.rs) | its shader, its constants, its groups, its bindings and the sizes that it takes |
| a [stage](../crates/tacosgpu-gpu/src/plan/model.rs) | the weights and the memories of one part of a block, and the order of its kernels |
| a [model](../crates/tacosgpu-gpu/src/plan/model.rs) | its figures, and the order of its stages |
| the [plan](../crates/tacosgpu-gpu/src/plan/mod.rs) | how to count, compare with a card and refuse: no model, no browser, no driver |

| To add | Write | Then change |
| --- | --- | --- |
| a computation | its shader in `kernels/`, its type in `src/kernel/` | the two lines of [kernel/mod.rs](../crates/tacosgpu-gpu/src/kernel/mod.rs) that name it, and the stage that runs it |
| another shader for the tables of a hybrid | the same | the same two lines, and [tables.rs](../crates/tacosgpu-gpu/src/hybrid/tables.rs), which alone picks them |
| a kind of block | a type that is a `Stage`, in `src/hybrid/` | three lines of [hybrid/mod.rs](../crates/tacosgpu-gpu/src/hybrid/mod.rs): its file, its type and its kind. Before them, the files of the [core](../crates/tacosgpu-core/src/hybrid/shape.rs) that name `BlockKind`: they read such a block, size it and compute it |
| a family of models | a type that is a `Model`, in a folder of its own | the two lines of [lib.rs](../crates/tacosgpu-gpu/src/lib.rs) that name it |
| a setting | a field of `Choices`, a constant of `Setting` and its place in `Setting::ALL` | the file that follows it |
| a way to keep keys and values | the kernels that write and read them | [places.rs](../crates/tacosgpu-gpu/src/plan/places.rs), which alone counts them, and the stage of the attention |

The first four also change what a plan holds, so the reference below must say it too: the
kernels, their calls and what each call is given, in the scripts of the family, then the record
written again. The tests compare the two, and fail when one says more than the other.

The stages of a hybrid do not receive the choices of the caller:
[common.rs](../crates/tacosgpu-gpu/src/hybrid/common.rs) still copies the two that they follow,
`context` and `steps`. Until this copy leaves, with the next slice, another setting that they
follow is one more field there.

### Where the expected values come from

[gpu_plan.tsv](../fixtures/hybrid/gpu_plan.tsv) holds the plan of each pinned model, and of the
two small models of the tests, at each context offered and at the one that each file declares.
A [Python script](../scripts/gpu_plan.py) that shares no code with the engine counts it from the
configuration records alone.

```sh
python3 scripts/gpu_plan.py --contexts 512,1024,2048,4096,8192 --steps 8 --lanes 16 \
  --check fixtures/hybrid/gpu_plan.tsv
python3 scripts/tests/test_gpu_plan.py
```

With `--write` in place of `--check` the first command writes the record again. The kernels and
the calls of a family are in [gpu_hybrid.py](../scripts/gpu_hybrid.py) or
[gpu_dense.py](../scripts/gpu_dense.py), and what each call is given in
[gpu_binds.py](../scripts/gpu_binds.py).

These are sizes and counts. None of them is a measure of speed.
