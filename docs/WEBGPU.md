# WebGPU · Q1_0 matrix by vector

The first TG-011 operation projects a single vector through one table of
[GGML Q1_0 weights](FORMAT.md#interleaved-ggml-q1_0-payload). The
[Rust planner](../crates/tacosgpu-gpu/src/lib.rs) chooses a number of
whole rows per upload. The [browser module](../web/gpu/index.mjs) submits
the [WGSL kernel](../web/gpu/q1.wgsl). The same WASM module checks each
tile and supplies the existing scalar projection when requested or
when GPU execution fails.

This API runs an isolated projection. For end-to-end inference see
[generation on the graphics card](WEBGPU_GENERATION.md).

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

The [pinned 1.7B](MODEL.md) and the [hybrid files](HYBRID.md) go through the same plan, and the
same code [follows it on a card](#a-plan-followed-on-a-card). The web module of a card uses that
code for [every published file](WEBGPU_GENERATION.md). Its pages open the 1.7B alone today.

Nothing is created for a plan that is refused, and nothing smaller takes its place:

| Refused | The refusal names |
| --- | --- |
| a context that is null, or longer than the one that the file declares | the setting `context` and both lengths |
| a value of a setting that has no kernel, such as `float` for a hybrid file, other than 4 or 16 `lanes`, groups of other than 32 activations, keys and values of 16 bits, or in pages for the 1.7B | the setting and what the kernels take |
| a list of homes that is not one for each block | the setting `placement` and both counts |
| a block on the processor beside others on the card | the setting `placement` and the first of these blocks |
| a dimension of the file that the kernels do not take | the dimension, its value and what it must be |
| a limit that the card does not tell, or that is too low | the limit, what needs the most of it, both values, and the setting that it follows. What needs it is a kernel, a row of a shared buffer, or a buffer, told by the tensors of the file that it holds: `blk.0.ffn_gate.weight and 1 more` |
| the time of each pass, on a card that does not take it | the setting `timed` and the function that is missing |
| a size past 64 bits, or a figure past the 32 bits of a shader | the buffer, the row or the kernel, and the setting that the buffer follows |
| a budget that does not hold the whole context asked for | the setting `gpu-budget-bytes` and both totals |

Sizes are counted on 64 bits. Only `timed` needs an optional function of the card.

The keys and values of a text are counted by steps of places, those that the kernels lay
together: one for a hybrid in floats, 32 for the 1.7B, and [a page](#keys-and-values-in-pages) of 128
for a hybrid in 4 or 2 bits. The plan says what a step takes in each block, and what the whole
context would take. [growth.rs](../crates/tacosgpu-gpu/src/plan/growth.rs)
gives the places that a text starts with, then each step of its growth. No kernel, no constant and
no other buffer changes with them. The plan does not say who holds these places: the code that
follows it does, [as the text goes on](#the-keys-and-values-that-follow-a-text).

### Rows that share a buffer

A row of a hybrid has a buffer of its own. In the 1.7B the rows of a text share one, called the
arena, and the gains of all the norms share another. The plan gives each row a zone there. It
starts at a multiple of 256 bytes, where every card lets a binding start; the bytes left before
it are counted, and no kernel reads them. A call receives the zones that it works on, not the
whole buffer.

A card follows the use of a buffer as a whole. It refuses a call that receives two zones of one
buffer, one to read only and the other to write. So the plan of the 1.7B binds as written every
buffer that changes. For a hybrid the caller decides, with the setting `separate`: some cards
give stale values when a buffer that was bound to be read only is then written. A card also wants
the shader to say the same: in the text that it compiles, the bindings that the plan binds as
written are declared so.

### How it is built, and where to add

Each object of [tacosgpu-gpu](../crates/tacosgpu-gpu/src/lib.rs) knows one thing. Its tests hold
all of them to the same contract.

| Object | What it alone knows |
| --- | --- |
| a [kernel](../crates/tacosgpu-gpu/src/kernel/mod.rs) | its shader, its constants, its groups, its bindings and the sizes that it takes |
| a [stage](../crates/tacosgpu-gpu/src/plan/model.rs) | the weights and the memories of one part of a block, and the order of its kernels |
| a [model](../crates/tacosgpu-gpu/src/plan/model.rs) | its figures, the order of its stages, and the values that its file does not hold: the angles of its places, the signs of its rotation |
| a [format](../crates/tacosgpu-gpu/src/weights/mod.rs) | how a file stores the values of a tensor, and what they become on a card |
| the [plan](../crates/tacosgpu-gpu/src/plan/mod.rs) | how to count, compare with a card and refuse: no model, no browser, no driver |
| [what follows a plan](../crates/tacosgpu-gpu/src/run/mod.rs) | how to ask a card for what the plan says, and where a text stops: no size, no model |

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
| `positions`, `attention` and those of [paged](../crates/tacosgpu-gpu/src/kernel/paged/mod.rs) | such an attention whose keys and values close in [pages](#keys-and-values-in-pages) | the hybrid files, in `h4` or `h2` |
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
| a format of weights | a folder in `kernels/` and one in `src/kernel/`, as `binary`: its table, and the kernels that read the row of a token, bring a row to the table and multiply it. In `src/weights/`, a type that is a `Format`: what a block of the file becomes on the card | the line of `kernel/mod.rs` that names the folder and the two lines of [weights/mod.rs](../crates/tacosgpu-gpu/src/weights/mod.rs) that name the type, then the family that uses it: `tables.rs`, which also says which tensor fills each table, `ends.rs`, which picks the kernel of the row of a token, and the other files that use the types of the format. Before them, the [types of tensors](../crates/tacosgpu-core/src/gguf/tensor_type.rs) that the core reads |
| a kind of block | a type that is a `Stage`, in `src/hybrid/` | three lines of [hybrid/mod.rs](../crates/tacosgpu-gpu/src/hybrid/mod.rs): its file, its type and its kind. Before them, the files of the [core](../crates/tacosgpu-core/src/hybrid/shape.rs) that name `BlockKind`: they read such a block, size it and compute it |
| a family of models | a type that is a `Model`, in a folder of its own, and one that is a `Turns`: the angles of its places. `Model::made` gives the other rows that its stages ask the engine to compute | the two lines of [lib.rs](../crates/tacosgpu-gpu/src/lib.rs) that name it |
| a setting | a field of `Choices`, a constant of `Setting` and its place in `Setting::ALL` | the file that follows it |
| a way to keep keys and values | the kernels that write and read them, and its type in [keeping](../crates/tacosgpu-gpu/src/hybrid/keeping/mod.rs) | [places.rs](../crates/tacosgpu-gpu/src/plan/places.rs), which alone counts them, [pieces.rs](../crates/tacosgpu-gpu/src/run/pieces.rs), which alone holds them, and the line of `keeping` that names the format |
| what drives a card, as a browser or a native driver | a type that is an `Adapter`, and the `Card` that it opens | nothing: the plan and the code that follows it are the same |

A computation, a format, a kind of block or a family also changes what a plan holds, so the
reference below must say it too: the kernels, their calls and what each call is given, in the
scripts of the family, then the record written again. The tests compare the two, and fail when
one says more than the other.

A size of a model comes from its file: no kernel and no shader holds one. What they do name, such
as their lanes or the block of a format, is listed with its reason in
[model_constants.py](../scripts/model_constants.py). One that is not listed fails the
[check of numbers](../scripts/check_literals.py).

The stages find the choices of the caller in the `common.rs` of their family. Those of a hybrid
receive them whole. Those of the 1.7B receive the context, and the way of a row to its tables:
another choice is one more field there.

### Where the expected values come from

[gpu_plan.tsv](../fixtures/hybrid/gpu_plan.tsv) holds the plan of each pinned model, and of the
two small models of the tests, at each context offered and at the one that each file declares.
A [Python script](../scripts/gpu_plan.py) that shares no code with the engine counts it from the
configuration records alone.

```sh
python3 scripts/gpu_plan.py --contexts 512,1024,2048,4096,8192 --steps 8 --lanes 16 \
  --check fixtures/hybrid/gpu_plan.tsv
python3 scripts/tests/test_gpu_plan.py
python3 scripts/gpu_room.py --prompts 1,1000,100000 --steps 8 --lanes 16 \
  --check crates/tacosgpu-gpu/tests/records/room.tsv
python3 scripts/tests/test_gpu_room.py
```

The last two hold the [record](../crates/tacosgpu-gpu/tests/records/room.tsv) of the keys and
values that follow a text. For each pinned model and each of these prompts,
[gpu_room.py](../scripts/gpu_room.py) counts every step up to the context of the file: the places,
the pieces, the copies and the total.

With `--write` in place of `--check` a command writes its record again. The kernels and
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

## A plan followed on a card

One piece of code, [src/run/](../crates/tacosgpu-gpu/src/run/mod.rs), follows the plan of any
model on any card. It chooses nothing: every size, every order and every place is in the plan. It
asks a card for a few things only. Whatever answers them can drive the card: a browser, a native
driver, or the simulated card of the tests.

| Asked of | What |
| --- | --- |
| an `Adapter` | what the card offers, then the card itself, opened with the limits and the functions that the plan needs and no others |
| its `Memory` | all the buffers of a demand or none, writes, zeros in whole buffers, a copy from the start of one buffer to another, the return of a buffer, and to wait until all is done |
| its `Kernels` | to compile each kernel once, to hold lists of calls ready to be run again, and to let go of them |
| its `Queue` | to run lists one after the other, and to bring a few words back |

A card does things in the order that they are asked. A demand that does not wait for the card
tells no fault: the next one that waits tells it.
[port.rs](../crates/tacosgpu-gpu/src/run/port.rs) is the whole agreement.

Two cards answer these demands in this repository. That of the tests is simulated, and computes
nothing. It holds the bytes that it is given, and fails the test when a demand breaks one of the
rules of WebGPU that it knows: a limit that was not asked for, a part that passes its buffer, a
buffer read and written in one call. The other is [that of a browser](#the-card-of-a-browser).

### Opening a model

The plan is counted from the offer of the card, and a refusal stops there. The card is then
opened, and compiles the kernels from the shaders that the build put in the program. Every buffer
of the plan is taken at once, then the keys and values of a first token. When one has no room, the
refusal says what it holds, its bytes, those of the whole plan, and the setting that makes it
smaller when there is one. The card is closed and gives back what it took.

The engine computes a few rows itself: the signs of the rotation of a hybrid, and the angles that
mark the places of a text. The plan only counts them. They are computed once the card has given
their buffers, so a file that announces an absurd size is refused at no cost. The 1.7B keeps the
angles of the whole context on the card. A hybrid receives those of each submission.

### Laying the file

A model file may be larger than the memory of the program, so it is never held whole. Its bytes
come in order, cut anywhere, and go to the card as they come. At most 1.25 MiB wait outside the
card, whatever the length of the file. Each [format](../crates/tacosgpu-gpu/src/weights/mod.rs)
says what a block of the file becomes:

| Type in the file | One block | On the card |
| --- | --- | --- |
| `F32` | a value | the same value |
| [`Q1_0`](FORMAT.md#interleaved-ggml-q1_0-payload) | a scale and 128 signs | the signs, and the scales apart |
| [`PTQ1_0`](HYBRID.md#a-ternary-block) | 128 values among -1, 0 and 1, and their scale | two bits for each value, and the scales apart |

A missing byte refuses the file for good, and so does a tensor whose type or size is not what the
plan reads. Nothing gives a token before `finish`, which the caller asks for once it has checked
the whole file against its published digest. `finish` writes every buffer of a text and computes
one token for nothing. Some systems grant memory that they do not have: it is missed there, and
not in the first answer. For the places that a text takes later, it is missed in the answer: the
fault is then `Refused`, not `Memory`.

### The tokens of a text

The card receives the prompt, chooses each token of the answer and gives it to the next one by
itself. A submission is the calls of up to `steps` tokens:

| Tokens | How they go | What comes back |
| --- | --- | --- |
| the prompt but its last token | four submissions, then the code waits for the card. Before each of them it asks whether the text is still wanted | nothing |
| the last token of the prompt | alone, so that the answer starts soon | the first token of the answer |
| those of the answer | two submissions under way at a time, so that the card does not wait for the host | the tokens chosen |

One word comes back with the tokens: it says whether a score was infinite or no number. The scores
stay on the card. A new text waits for what the last one left under way and drops it, then puts
zeros in every buffer that remembers.

The keys and values stand in pieces, whose largest size the plan gives, and a submission stays in
one piece. Only [pieces.rs](../crates/tacosgpu-gpu/src/run/pieces.rs) knows how they are held.
[In pages](#keys-and-values-in-pages), the calls that close a page go right after the token or the
batch that filled it, in the same submission.

### A prompt read by batches

The setting `batch` gives the most tokens of a prompt that go through a block together. Without it,
each token goes alone. The [home page](WEB.md#home-page) gives it the value of `steps` for a hybrid, in a
browser that has what it needs. No command gives it, and no measure of this code says which value serves.

| Point | Rule |
| --- | --- |
| which tokens | those of the prompt but the last one. That one, and those of the answer, go alone |
| one submission | holds one batch at most. A `batch` above `steps` is brought to it |
| the rest of a prompt | is a smaller batch. One token left goes alone |
| keys and values in pages | a batch stops at the end of a page |
| the attention | still runs once for each token, in their order |
| memory | the rows of work are held once for each token of the batch. The keys, the values and the scores take no more |
| what it needs | `packed_4x8_integer_dot_product`, a feature of the language of the shaders. Without it, a batch of several tokens is refused by the name `batch`, before anything is created |
| which models | the hybrids. The 1.7B refuses it by the same name |

In the account of a request, `card.batch` is the batch that held, `card.batchHeldBy` the setting that
brought it down, or null, and `card.batches` how many were sent.

Two limits are known. The card keeps one list of calls for each length of batch that it met: 31 for
batches of 2 to 32 tokens, up to 32,829 calls in all for the 4B. That was counted, not measured. And a
refused memory may name `batch` for a buffer that does not grow with it, such as the scores.

### The keys and values that follow a text

The card takes their places as the text needs them:

| When | Places in each block |
| --- | --- |
| the model opens | those of one token: 32 for the 1.7B, whose kernels lay 32 places together, one for a hybrid in floats and 128 for one in pages |
| a prompt is longer than the places held | those of the prompt |
| the next submission would pass the places held | twice as many, up to the whole context |

They come before the submission that needs them: while the card has room, none is cut for them. A
text never has fewer places than the tokens sent to the card, and it never takes more than twice as
many, rounded up to 32 for the 1.7B and to a page in pages. The places stay for the next texts, until
the model is closed.

[growing.rs](../crates/tacosgpu-gpu/src/run/growing.rs) takes them in two steps:

1. Every block has its new pieces, or none has.
2. One block after the other, its last piece and the new one that fills it up are joined in a larger
   one by a copy on the card, and given back. During a copy the card holds this larger piece more,
   and never all the keys and values twice.

The lists of calls held ready are then made again. No kernel is compiled again. When memory is
missing:

| No room for | What happens |
| --- | --- |
| twice as many places | half of the increase is asked for, then half of that, down to the place of the next token |
| the copy of a block | its pieces stay apart, and so do those of the blocks after it |
| the place of the next token | the tokens already chosen are given, then the text stops. The model stays open |
| the places of a prompt | the request is refused |

The last two are the fault `Memory`, which names the setting `context`. A budget still has to hold
the whole context before anything is created. It then holds at every instant, during a copy too.

### Keys and values in pages

With `h4` or `h2`, a hybrid keeps on the card the [format of the processor](KV_CACHE.md): the same
mix of a head by signs and Walsh-Hadamard, the same pages and codes. For `K` heads of keys of `H`
values and a code of `b` bits, each block of attention keeps:

| What | Where | Words of 32 bits |
| --- | --- | --- |
| the page that fills, in 16 bits, then the first 4 tokens of the text, which stay in 16 bits | one buffer of the block | `(128 + 4) · K · H` |
| each full page: for each head of keys, then of values, its mean in 16 bits, a scale for each row and the codes | the pieces of the text | `2 K (H / 2 + 64 + 4 H b)` for a page |

A page closes once its last token is read, even the last one of the context. The rows that a token
reads the pages with are shared by the blocks. The signs of the mix are computed by the engine, as
those of the rotation. `f16`, `m4` and `m2` have no kernel on a card, and neither have pages for
the 1.7B: each is refused by the name `kv-format`.

### Where a text stops

The engine decides it, not the card and not the page, in
[answer.rs](../crates/tacosgpu-gpu/src/run/answer.rs). For each token, in this order:

1. the quota of the request is spent: the text stops;
2. the token is one of those that end a text: it stops, and the token is not given;
3. the context has no place left for the token: it stops, and says that the context is full;
4. otherwise the token is given.

A card that has [no place for the next token](#the-keys-and-values-that-follow-a-text) ends the text
too, after the tokens that it has already chosen.

It is the rule of the [sessions on the processor](GENERATION.md#what-stops-a-session), and the
tests compare the two. A request is refused before the card hears of it when its prompt is empty
or longer than the context, or when a token is out of the vocabulary. What computes the tokens
stands behind an interface, `Executor`, which reads a prompt and gives the next tokens. The tests
put a list of tokens in its place.

### When something fails

No token is ever computed elsewhere instead. Each [fault](../crates/tacosgpu-gpu/src/run/trouble.rs)
has a name, and gives the setting to change when one is the cause.

| Fault | What happened | After it |
| --- | --- | --- |
| `Plan` | the plan is refused | nothing was created |
| `Memory` | a buffer has no room on the card, or a text has no room for its next place | at the opening, the card gave back what it took. In a text, the model stays open |
| `Tensor`, `Cut` | the file has not the tensor that the plan reads, or bytes are missing | the model is not opened |
| `Refused`, `Lost` | the driver refused a demand, in its own words, or the card is lost | the card is asked nothing more |
| `NotFinite` | a score was infinite or no number | the text ends without that token, and the engine can start another. The page closes its model |
| `Request` | the request is refused, or the text is no longer wanted | another can start |
| `Answer` | what computes the tokens gave none, too many, or one out of the vocabulary | the text ends |

### The card of a browser

Three files answer these demands with WebGPU, for the WebAssembly module of the page.
[find-card.mjs](../web/gpu/find-card.mjs) says which card serves, or why none does:

| Code | Why |
| --- | --- |
| `NoJSPI` | the browser cannot suspend a WebAssembly module while it waits for the card, a function called JSPI |
| `BackendUnavailable` | the browser gives no card, asked twice: one that has just started may find it late |
| `SoftwareCard` | the processor imitates the card: its speed would pass for that of a card |

[card.mjs](../web/gpu/card.mjs) drives the card, and
[card-buffers.mjs](../web/gpu/card-buffers.mjs) holds its buffers. They know no model, no size and no
kernel: they create the buffers, compile the kernels and submit the calls that they are told, by
their numbers. The number of a buffer given back goes to no other one. The limits, the buffers, the
kernels and the calls held ready are told as [JSON](../crates/tacosgpu-web/src/card/demand.rs), at
the opening or when a text takes more places. What each token asks goes by
[numbers](../crates/tacosgpu-web/src/card/host.rs) alone. Nothing enters the module while it is
suspended.

Buffers are taken one after the other. At the first that has no room, all those of the demand are
given back, and the answer says which one it was. What the driver says of a fault comes back in
its own words with the next demand that waits. A card that is lost is told as lost, whatever the
driver says.

### The proofs on a card

A simulated card computes nothing. So one judge holds a real card to the processor, with the small
models of the tests: the two hybrids, and one of the family of the 1.7B, whose activations are
rounded to 8 bits or not. It lives beside the tests, in
[judge/](../crates/tacosgpu-gpu/tests/support/judge/mod.rs), and the product has none of it.

- The hybrids give the choices, the scores and the memories of their
  [record](../fixtures/hybrid/README.md), then go to the end of their context, at one and at sixteen
  tokens for each submission.
- The calls then run one at a time. After each one, the rows that the kernel leaves are compared
  with those of the processor at the same stage. The first kernel out of bounds is named, with its
  token and its block.
- A value almost half way between two steps of 8 bits may be rounded on either side. The judge reads
  on the card which side it took, and refuses it when it was not that near.
- A text held in several pieces, then in larger contexts, gives the same as in one piece.
- A text takes its places while it goes on, then the same text finds them all there. The tokens are
  the same, and so is every bit of the scores. The memory of the card follows the first one (W109).
- A prompt read by batches leaves the bits of the same prompt read one token at a time, writes nothing
  past its end, and no token sees a later one (W76 to W78).
- One kernel alone is run on chosen values: equal scores, scores that are not finite, the
  rounding to 8 bits and a ternary table.
- The memory of the card is refused at each step, while a text takes its places too (W49). The
  model does not open, or the text goes on with fewer places or with its pieces apart, or it stops
  with the reason. On a card with room for a given number of places, it has every token that they
  allow.
- The card is lost at each demand, during a growth too (W50). The model does not open, or the
  request ends once with the reason.
- The processor of the web module answers requests on a small file, then a card answers them. The
  tokens, the text and the end are the same.

[card-browser.mjs](../web/tests/card-browser.mjs) runs them in Chrome, on the
[card of a browser](#the-card-of-a-browser), and says which card computed. It is run by hand, and no
hosted workflow starts it:

```sh
cargo build --release --locked --offline --target wasm32-unknown-unknown \
  -p tacosgpu-web --example card_proof
CHROME=/path/to/chrome node web/tests/card-browser.mjs \
  target/wasm32-unknown-unknown/release/examples/card_proof.wasm
```

`FAULT="a text => another"` plants a fault in the shaders: the run then succeeds only when every proof
that it runs sees the fault. `SOFTWARE=1` takes a card that the processor imitates, to settle a proof:
it proves nothing of a real one.

On 2027-01-01, in Chrome 159 on an NVIDIA RTX 5070 Ti Laptop, by Vulkan:

| Small model | Compared | Largest gap | Bound |
| --- | --- | --- | --- |
| the two hybrids, against their record | 6 choices, their scores, the memories | 2.6 × 10⁻⁷ | the record's |
| the two hybrids, call by call | 2,919 calls each, 2,545 and 2,513 rows | 5.8 × 10⁻⁶ | 10⁻⁴ |
| the family of the 1.7B, call by call, rounded and not, nine lengths of prompt | 22,080 calls, 24,306 rows | 2.8 × 10⁻⁶ | 10⁻⁵ |
| the three models, places taken on the way, then there from the start, in three pieces and in one | 445 tokens and the scores that chose them | none | the same bits |

A gap is a part of the largest value of its row. Each of the 14 faults planted in the first three
comparisons was seen by one proof at least. One, in the heads of the attention, changes nothing for
the second hybrid, and the first one sees it. A copy that is 16 bytes short was planted in the
fourth, and seen. The [record](../icm/runs/s7-hybrid-engine/03-validation.md#the-proofs-of-the-growth)
counts the refusals and the losses. These runs say nothing of a whole model, of a phone, or of a
speed.
