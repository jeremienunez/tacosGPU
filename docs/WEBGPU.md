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

- every buffer, its bytes and what it serves, and where each row is when several share it;
- every kernel, with its lanes, the memory of its groups, its bindings and the value of each
  constant that its shader leaves open;
- every call of a token, in order, with its groups and what each binding receives;
- each limit to ask of the card, with the value that is needed and no more.

The [pinned 1.7B](MODEL.md) and the [hybrid files](HYBRID.md) go through the same plan. Nothing
runs it yet: the code that follows a plan on a card comes with the next slice, and so do five
shaders that only the 1.7B calls. Until then a page opens the 1.7B alone, at 512 tokens, with
[shaders of its own](WEBGPU_GENERATION.md).

Nothing is created for a plan that is refused, and nothing smaller takes its place:

| Refused | The refusal names |
| --- | --- |
| a context that is null, or longer than the one that the file declares | the setting `context` and both lengths |
| a value of a setting that has no kernel, such as `float` for a hybrid file, groups of other than 32 activations, or keys and values of 16 bits | the setting and what the kernels take |
| a list of homes that is not one for each block | the setting `placement` and both counts |
| a block on the processor beside others on the card | the setting `placement` and the first of these blocks |
| a dimension of the file that the kernels do not take | the dimension, its value and what it must be |
| a limit that the card does not tell, or that is too low | the limit, what needs the most of it (a buffer, a row of a shared one, or a kernel), both values, and the setting that the buffer follows |
| the time of each pass, on a card that does not take it | the setting `timed` and the function that is missing |
| a size past 64 bits, or a figure past the 32 bits of a shader | the buffer, the row or the kernel, and the setting that the buffer follows |
| a budget that does not hold the whole context asked for | the setting `gpu-budget-bytes` and both totals |

Sizes are counted on 64 bits. Only `timed` needs an optional function of the card.

The keys and values of a text are counted by place: the plan says what one token keeps in each
block, and what the whole context would take. It does not say who holds these places.

### Rows that share a buffer

A row of a hybrid has a buffer of its own. In the 1.7B the rows of a text share one, called the
arena, and the gains of all the norms share another. The plan gives each row a zone there. It
starts at a multiple of 256 bytes, where every card lets a binding start; the bytes left before
it are counted, and no kernel reads them. A call receives the zones that it works on, not the
whole buffer.

A card follows the use of a buffer as a whole. It refuses a call that receives two zones of one
buffer, one to read only and the other to write. So the plan of the 1.7B binds as written every
buffer that changes. For a hybrid the caller decides, with the setting `separate`: some cards
give stale values when a buffer that was bound to be read only is then written.

### How it is built, and where to add

Each object of [tacosgpu-gpu](../crates/tacosgpu-gpu/src/lib.rs) knows one thing. Its tests hold
all of them to the same contract.

| Object | What it alone knows |
| --- | --- |
| a [kernel](../crates/tacosgpu-gpu/src/kernel/mod.rs) | its shader, its constants, its groups, its bindings and the sizes that it takes |
| a [stage](../crates/tacosgpu-gpu/src/plan/model.rs) | the weights and the memories of one part of a block, and the order of its kernels |
| a [model](../crates/tacosgpu-gpu/src/plan/model.rs) | its figures, and the order of its stages |
| the [plan](../crates/tacosgpu-gpu/src/plan/mod.rs) | how to count, compare with a card and refuse: no model, no browser, no driver |

**No kernel belongs to a model.** A kernel is one computation. The stage that runs it gives it
its rows, with their sizes, and it knows nothing else of the model. Which kernels a model can use
depends on the format of its weights, on how its keys are laid and on what its blocks compute:

| Kernels | Serve | Called in the plan of |
| --- | --- | --- |
| `norm`, `choice` | any model: the norm of a row, the choice of the next token | both families |
| `embedding`, `activations`, `product` of [binary](../crates/tacosgpu-gpu/src/kernel/binary/mod.rs) | any table of [one sign for each weight](FORMAT.md#interleaved-ggml-q1_0-payload) | the 1.7B |
| `embedding`, `activations`, `product`, `rotation` | any [ternary table](HYBRID.md#a-ternary-block) and [its rotated rows](HYBRID.md#the-rotation) | the hybrid files |
| `positions`, `attention` of [striped](../crates/tacosgpu-gpu/src/kernel/striped/mod.rs) | any attention whose keys are laid by stripes of 32 places | the 1.7B |
| `positions`, `attention` | any attention whose heads have gates, and whose places follow one another | the hybrid files |
| `gate` | any feed-forward layer whose gates and values are two rows | the hybrid files |
| `rates`, `convolution`, `recurrence`, `heads` | any [recurrent block](HYBRID.md#a-recurrent-block) | the hybrid files |

A family of models is a folder, `src/dense/` for the 1.7B and `src/hybrid/` for the hybrid files.
It lays the blocks and picks their kernels. Both folders are laid out alike: the figures of the
file, what comes before and after the blocks, each stage, and the way of a row to the tables.

| To add | Write | Then change |
| --- | --- | --- |
| another model of a family | nothing: its figures come from its file, and a size that no kernel takes is refused by its name | nothing |
| a computation | its shader in `kernels/`, its type in `src/kernel/` | the two lines of [kernel/mod.rs](../crates/tacosgpu-gpu/src/kernel/mod.rs) that name it, and the stage that runs it |
| another shader for the tables of a family | the same | the same two lines, and the `tables.rs` of the family, which alone picks the kernels that bring a row to a table and multiply it |
| a format of weights | a folder in `kernels/` and one in `src/kernel/`, as `binary`: its table, and the kernels that read the row of a token, bring a row to the table and multiply it | the line of `kernel/mod.rs` that names the folder, then the family that uses it: `tables.rs`, `ends.rs`, which picks the kernel of the row of a token, and the other files that use the types of the format. Before them, the [types of tensors](../crates/tacosgpu-core/src/gguf/tensor_type.rs) that the core reads |
| a kind of block | a type that is a `Stage`, in `src/hybrid/` | three lines of [hybrid/mod.rs](../crates/tacosgpu-gpu/src/hybrid/mod.rs): its file, its type and its kind. Before them, the files of the [core](../crates/tacosgpu-core/src/hybrid/shape.rs) that name `BlockKind`: they read such a block, size it and compute it |
| a family of models | a type that is a `Model`, in a folder of its own | the two lines of [lib.rs](../crates/tacosgpu-gpu/src/lib.rs) that name it |
| a setting | a field of `Choices`, a constant of `Setting` and its place in `Setting::ALL` | the file that follows it |
| a way to keep keys and values | the kernels that write and read them | [places.rs](../crates/tacosgpu-gpu/src/plan/places.rs), which alone counts them, and the stage of the attention |

A computation, a format, a kind of block or a family also changes what a plan holds, so the
reference below must say it too: the kernels, their calls and what each call is given, in the
scripts of the family, then the record written again. The tests compare the two, and fail when
one says more than the other.

A size of a model comes from its file: no kernel and no shader holds one. What they do name, such
as their lanes or the block of a format, is listed with its reason in
[model_constants.py](../scripts/model_constants.py). One that is not listed fails the
[check of numbers](../scripts/check_literals.py).

The stages do not receive the choices of the caller. The `common.rs` of their family reads them,
and keeps those that its stages follow: another one is one more field there.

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
[gpu_dense.py](../scripts/gpu_dense.py); those of any model are written once, in the first. What
each call is given is in [gpu_binds.py](../scripts/gpu_binds.py). The
[page of the record](../fixtures/hybrid/GPU_PLAN.md) explains its lines and its names.

These are sizes and counts. None of them is a measure of speed.

### Files of the former page

Before this plan, other files computed the 1.7B in a page: `generation.mjs`, `graph.mjs`,
`tables.mjs`, `products.wgsl` and `state.wgsl`, in [web/gpu/](../web/gpu). No page loads them any
more. The [prefill laboratory](../research/prefill/README.md) builds its own graphs by rewriting
them, so they stay there and [build_web.sh](../scripts/build_web.sh) still copies them, with the
`device.mjs` that they and the projection above share. Its tests without a browser run as before.
Its programs that open a browser also need the worker and the module of that time: they are
replayed from the commit
[`1b22fee`](https://github.com/jeremienunez/tacosGPU/tree/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5).
