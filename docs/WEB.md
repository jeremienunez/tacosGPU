# A dedicated CPU worker for Bonsai

The TG-010 worker runs a plain-text request on the CPU in a dedicated thread.
The default worker selects SIMD128 if supported and otherwise loads a scalar
module. Both binaries use the same Rust tokenizer, greedy sampler,
ordered products and streamed UTF-8 output. The browser chooses CPU
placement. No WebGPU, SharedArrayBuffer, multithreading or native CLI
is required. An explicit [WebGPU option](WEBGPU_GENERATION.md) loads a separate
binary that computes on the graphics card, for the 1.7B and for the hybrid files. The [mobile and GPU scenarios](../features/roadmap.feature)
are still open.

See the [device matrix](DEVICES.md) for desktop and
Android coverage. Use the pinned Bonsai 1.7B Q1_0 file with this worker.
The [PTQ1_0 desktop study](../research/scaling/README.md) used a different runtime.

[Chrome on a physical OnePlus](../icm/runs/s4-mobile-generation/03-validation.md)
reproduced the 128-token native capture. The single-worker result varied
over repeated requests. The comparison includes setup and scheduling
differences from the four-thread native engine.

## Open a single HTML file

Download the `TacosGPU-standalone` artifact from the `wasm-check` job in
Core correctness. Extract `TacosGPU.html` and open it directly in a desktop
browser. Select or drop the [pinned Bonsai GGUF](MODEL.md), choose the
token count and press **Générer**. The browser reads the file locally.
No server, Python installation or internet connection is needed to run it.

The page explicitly requests [WebGPU](WEBGPU_GENERATION.md) and displays
the selected backend. Without a usable card the processor stands in, and the
page says why. A budget that is too small, or anything that the card refuses,
is a refusal with its reason. On the card, cancelling a request keeps the model
open. On the processor it closes the worker, and the next generation loads a
new one. The GPU budget covers explicit device buffers only. No weights or
user prompts are included in the build.

The **Licence MIT et crédits** section contains the project license and
upstream notices. The hosted module build copies `LICENSE` and
`THIRD_PARTY_NOTICES` to `artifacts/web`. Keep both files with
the modules. See [licensing](LICENSING.md) for model and tokenizer terms.

### Build the offline page

From the repository root with the usual WASM target, Node and npm installed:

```sh
scripts/build_web.sh
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
npm run build --prefix web/standalone
npm test --prefix web/standalone
```

The [packager](../web/standalone/build.mjs) uses esbuild only at build time.
It writes `artifacts/TacosGPU.html` and keeps the hosted files in
`artifacts/web`. The [Node checks](../web/tests/standalone.mjs) verify
the embedded modules, shaders and offline policy. For local browser checks
with Playwright, point `TACOSGPU_BONSAI_GGUF` at the pinned file and `CHROME`
at the browser executable, then run `node web/tests/standalone-browser.mjs`.
The [desktop record](../icm/runs/s5-standalone-html/03-validation.md) covers
the optional hardware settings and tested configurations.

## Home page

[web/site](../web/site) is the project's home page. A visitor gets a model,
talks to it and reads the speed, the first token, the context and the memory
of each answer, three of them as rings around the console. [machine.mjs](../web/site/machine.mjs) looks at the device
and picks WebGPU, WASM SIMD or scalar WASM. The worker falls back by itself
only when there is no card for it. A card that refuses the model is a refusal.

The [model menu](../web/site/models.mjs) lists every file that the engine
admits, and closes what the page or the device cannot open, with the reason.

| Model | In the page |
| --- | --- |
| Bonsai 1.7B | Opens on every device, on a graphics card or on the processor |
| Bonsai 2 2B, 4B and 9B | Open on a graphics card, in a browser with WebGPU and JSPI, such as Chrome. Checked on a computer, not yet on a phone |
| Bonsai 2.5 27B | Opens on a computer with a graphics card, closed on a phone. Nobody has opened it in a browser yet. The [command line](CLI.md#hybrid-files) runs it, on the processor |

No browser tells how much memory of a card is free. So the menu says what the
card must have free, and the engine has the last word: it refuses by the name of
what is missing. Auto takes the 1.7B, the one that opens everywhere. A phone
follows the same limits for the three hybrids up to 9B, and the menu says there
that nobody has checked them on one yet. Their memory grows with the text: what a phone does
when it has no more room is not known.

Nobody types a figure of a model in the page.
[records.mjs](../web/site/records.mjs) reads the records of the repository,
written from the headers of the GGUF files, and the build writes them in one
file for the page: the address and the bytes of each model, the context that it
declares, whether it thinks, the KV cache of one token, its largest table, and
what its [plan](WEBGPU_GENERATION.md#device-graph-and-memory) takes on a card,
at the opening and with the whole context. The
[test](../web/tests/site-models.mjs) reads the same records another way, and
fails when a record has changed since the build.

The chat opens the [context](#context) that the file declares: 32,768 tokens for
the 1.7B, on a card or on the processor, and 262,144 for the four others, on a
card. The memory follows the text, so opening does not take the whole of it. On
the processor the address space of the module ends a text of the 1.7B near
9,359 tokens, and the page says so then. The page gives no quota and no budget of bytes. Only
[engine.mjs](../web/site/chat/engine.mjs) writes how a card computes, with 8-bit
activations. A card keeps the cache of a hybrid [in 4 bits](WEBGPU.md#keys-and-values-in-pages), `h4`, and
the one of the 1.7B in 32-bit floats, as the processor does:
[records.mjs](../web/site/records.mjs) says so for each file. An answer [ends](#how-a-generation-ends)
with its text, with the context or with the memory. The line under it says what
cut it, and after how many tokens.

[The conversation](../web/site/chat/dialogue.mjs) makes the room before it asks.
It keeps what each exchange takes, as the engine counted it. The oldest one leaves
when the room would cut an answer as long as those of the conversation. The last
one stays as long as the question fits beside it, unless the context cut its
answer and has no room for another as long. The line under the answer says
whether the oldest messages were dropped or all of them.

The engine counts a question only once it has it. Until then the page expects the
middle one of what the questions before it would take with its bytes, at the
density of the answers. A question with far more tokens for its bytes than the
conversation, such as a long row of digits, can still get a shorter answer.

```sh
scripts/build_web.sh
npm ci --prefix web/site --ignore-scripts --no-audit --no-fund
npm run build --prefix web/site
npm test --prefix web/site
```

Serve `artifacts/site` over HTTPS or from localhost, or [put it online](#put-it-online).
The file comes from its Hugging Face address after a click, or from the
disk. The browser keeps a download in its Cache storage until the visitor
removes it. The page sends nothing that the visitor writes.
The page only calls the public API. Its [scenarios](../features/site.feature)
name what a visitor can expect, and both test files use their identifiers.
The console stands in front of [the README in signs](../web/site/pictures/wall.mjs),
with the mark around it. It waits low until the first answer. While the model
arrives, [128 signs](../web/site/chat/loader.mjs) light with the bytes
received, and the mark lights with them. Nothing gives a percentage while the
worker reads the file and checks it, since it reports none. Titles are in Gabarito
and text in Figtree, both served by the page.
The [box](../web/site/chat/box.css) holds what a visitor sets before asking: the
message, the model, the reasoning, then Ask. A question is an arch on the right
and its answer the text of the sheet, with its last bytes
[woven under it](../web/site/chat/weaves.mjs) and one line of figures. Lists and
bold are [read from Markdown](../web/site/chat/markdown.mjs) into nodes. All the
rest stays text. The question goes to the top and nothing scrolls by itself.

Writing opens the chat [over the whole screen](../web/site/chat/full.mjs). Its
button, Escape and the back button of a phone return to the site, where the last
exchange stays. A download or an answer goes on across both views. The
[two menus](../web/site/chat/menus.mjs) are native radio buttons. The model menu
also picks the path, Auto, WebGPU or CPU, and holds the local file and the
saved model.

[Step by step and One sentence](../web/site/chat/reasoning.mjs) are system
messages, sent with each question and kept out of the conversation. Think first
is open for the 2B, the 4B and the 9B, and the model then thinks before each
answer until the visitor takes it off. The [thought](../web/site/chat/turn.mjs)
is written apart in a closed drawer, with the count of its tokens. Opened, the drawer
shows the last words, in a third of the screen at most, and closes when the answer begins.
Two signs of the README, [n and u](../web/site/chat/pals.mjs), move while the model works.
Nothing shortens a thought but Stop: more than 3,000 tokens were seen. Copy takes the
last answer as the model wrote it. After a stop, Try again sends the same
question in a new exchange. A finished answer does not offer it: the sampler is
greedy, and [gave the same words](../icm/runs/s4-home-page-acts/03-validation.md).

### What an engine can announce

The page goes by what the [public API](#build-and-use) says of the module that is
open. [engine.mjs](../web/site/chat/engine.mjs) reads it.

| Announced | The page then |
| --- | --- |
| `context` | Counts the conversation up to it |
| `thinks` | Opens Think first, and passes `think` with each question |
| `part: "thinking"` on a token | Writes it apart, then folds it at the first token of the answer |
| `account.card` or `account.memory` after an answer | Shows the bytes that the engine holds |

Before a model is loaded, the page goes by the records of its file.

Its look comes from [design tokens](../web/site/tokens/theme.css): values, then
theme and layout, then components. A test refuses a value written elsewhere.
The [Home page workflow](../.github/workflows/site.yml) builds the page and
tests it under Node when it changes.
[Home page with the real model](../.github/workflows/site-model.yml) uses the
built page in Chrome with the real model and keeps pictures of it. It starts
[by hand](DEVELOPMENT.md#what-the-hosted-checks-run).

### Put it online

The [Pages workflow](../.github/workflows/pages.yml) sends `artifacts/site` to
GitHub Pages. We host the page alone, about 800 KB. The weights go from Hugging
Face to the device, and a [test](../web/tests/site-pages.mjs) refuses a model
in the folder.

1. In Settings, Pages, set Source to GitHub Actions.
2. Run it once: `gh workflow run pages.yml --ref main`.

Each push to `main` that changes the page then deploys it. A pull request that
changes the workflow builds and tests it only. While Pages is off, the run
stays green, [names the setting](../scripts/pages_ready.sh) and sends nothing.
The paths of the page are relative and its policy is in the HTML, so it needs
neither a domain nor HTTP headers of its own.

## Build and use

With the `wasm32-unknown-unknown` Rust target installed, run from
the repository root.

```sh
scripts/build_web.sh
node web/tests/module.mjs
node scripts/web_size.mjs
```

Serve the contents of `artifacts/web` from the same origin as the
application. Keep the CPU WASM files next to `worker.mjs`. Set the
JavaScript MIME type for `.mjs`. The module needs permission to
load a same-origin worker and to compile WebAssembly.
Select the [pinned Bonsai GGUF](MODEL.md) from a local file input.
The file does not belong in the served directory.

```js
import { loadBonsai } from "./index.mjs";

async function answer(file, prompt, output, signal) {
  const model = await loadBonsai(file, {
    backend: "auto", settings: { "kv-format": "f32" }, context: 1024, signal,
  });
  try {
    console.log(model.backend);
    const result = await model.generate(prompt, {
      signal,
      maxNewTokens: 32,
      onToken({ text }) {
        output.append(document.createTextNode(text));
      },
    });
    output.textContent = result.text;
    return result.stop;
  } finally {
    model.dispose();
  }
}
```

To hold a conversation, pass its messages instead of a text. The worker
lays them out with the [chat template](TEXT.md) of the model file. Markers
typed in a message stay ordinary text.

```js
await model.generate([
  { role: "system", text: "You answer in one word." },
  { role: "user", text: "What colour is the sky on a clear day?" },
], { maxNewTokens: 32 });
```

The hybrid models can think before they answer, and `model.thinks` says so.
`think: true` asks for it and `think: false` refuses it. Without `think` the
[chat template](TEXT.md) of the file decides, and these models do think, before each
answer of the conversation. Their thinking comes apart from the answer, also when the quota
cuts it. A tag such as `<think>` that a model writes in its answer is text:

```js
const { text, thinking } = await model.generate(turns, {
  think: true,
  onToken({ text, part }) {
    (part === "thinking" ? thoughts : output).append(text);
  },
});
turns.push({ role: "assistant", text, thinking }, { role: "user", text: "Why?" });
```

Give the `thinking` back with its answer: the template keeps it or leaves it
out, as its model was trained. The 1.7B does not think: it refuses
`think: true` with `error.setting` `"think"`, and leaves out what another model thought.

The last message must not come from the assistant. The engine keeps no
state between calls, so send the earlier turns again each time. They share
the [context](#context) of the module with the answer. `InvalidPrompt` says that
they pass it alone; an answer that [stops with `context`](#how-a-generation-ends)
says that it is full.

The [declarations](../web/index.d.mts) describe the public API. A request is a
text, a conversation or the numbers of its tokens, in a `Uint32Array`.
`backend` says how to compute, and no file says it: the caller always gives it.
So does `kv-format`, in `settings`: how the keys and values of the context are
[kept](KV_CACHE.md). The processor of the module takes `f32` alone, and refuses
by its name another format, or a setting that only a card reads.
`"auto"` and `"scalar"` run on the processor, which serves the 1.7B alone.
`"webgpu"` runs on the [graphics card](WEBGPU_GENERATION.md), which serves
every published file. Use `"scalar"` for a controlled fallback. In automatic
mode, a small validation probe selects one module. A missing or corrupt build
fails explicitly. Only a positive SIMD probe enables the vector path.
[Four rows](../crates/tacosgpu-core/src/q1_panel.rs) share an input. Every
column contributes an F32 product per row to a pair of F64 vectors, in order.
A scalar tail handles uneven row counts.

## Context

The context is the number of tokens that a module holds: a prompt and what is
added to it share it. It is given once, when the module is created.

```js
const model = await loadBonsai(file, {
  backend: "auto", settings: { "kv-format": "f32" }, context: 4096,
});
console.log(model.context); // 4096
```

Any length from 1 to the one that the model file declares is taken: 32,768
for the pinned file. Nothing of ours bounds it: no constant in the module, no
ceiling on its memory, no count of bytes or of messages in a request.

The module writes no value of its own. As on the [command
line](CLI.md#settings), the model file answers for what nobody gives: without
`context`, it is the length that the file declares, and without `maxNewTokens` a
generation goes to the end of the text or of that context. What no file says,
the caller gives: `backend`, `kv-format` among the `settings`, and on a graphics
card the rest of its plan there.
The budget of the card, `gpu-budget-bytes`, is optional.

The card or its budget may not hold what that length needs at the opening. The
creation is then refused: give the context that the page needs. The keys and
values follow the text, on a [graphics
card](WEBGPU.md#the-keys-and-values-that-follow-a-text) and on a processor: a
machine that has no room for them later ends the answer, and `stop` says
[`memory`](#how-a-generation-ends).

A refusal names its setting in `error.setting`, when one is the cause, and gives
its reason in `error.says`. No smaller context is taken instead.

| `error.code` | When |
| --- | --- |
| `BackendUnavailable` | no way to compute is given, or the modules cannot start, or the browser gives no card for a file that the processor does not serve |
| `NoJSPI`, `SoftwareCard` | no usable card, for a file that the processor does not serve |
| `InvalidSetting` | a setting that is missing, unknown, given twice or of a value that is not taken |
| `InvalidContext` | the context is outside 1 to the length that the file declares |
| `InsufficientMemory` | the machine, the card or the budget has no room |
| `DeviceLimits` | the card offers less than the model asks of it |
| `DeviceLost`, `GPUError` | the card is lost, or it failed |
| `InvalidModel` | not a published file that the module takes: its length or its digest is not the published one |
| `ModelCut` | the file ended, changed or could not be read any more |
| `ModelTooLarge` | a tensor, or a file that the processor would hold whole, passes what the machine addresses |
| `InvalidPrompt` | the request cannot be read, or the context cannot hold it |
| `GenerationFailed` | the computation failed, for one with a score that is infinite or no number |
| `Cancelled` | the caller aborted |
| `Busy`, `Disposed`, `ConsumerError` | one request at a time, a closed model, a callback that threw |

The keys and values on the processor are F32: 229,376 bytes for each token
with the 1.7B file. None is taken at the opening. A text takes places for its
prompt and for as many tokens again, then twice as many each time that they are
full: what it holds is copied to the longer row. A machine that has no room for
twice as many is asked for less, down to one token, before the answer ends. The
places stay for the next request, and `account.memory` gives the bytes that the
module holds. That path runs in 32-bit WebAssembly, where one row holds less
than 2 GiB: 9,359 tokens of this file at most, and the 32,768 that it declares
would take 7.5 GB. That limit is the one of the address space, not a number
written here. A text may stop before it, where the old row and the longer one
have no room together.
On the [graphics card](WEBGPU_GENERATION.md), the same 32,768 tokens take
7,778,276,328 bytes of buffers: an NVIDIA RTX 5070 Ti Laptop opened them.

## How a generation ends

`stop` says which end came first:

| `stop` | The generation ended because |
| --- | --- |
| `eos` | the model ended its text |
| `limit` | the quota of `maxNewTokens` is given whole |
| `memory` | the card, or the module on a processor, has no memory for the keys and values of one token more |
| `context` | the model chose another token, and the context has no place for it |

A quota larger than the room that the prompt leaves is no fault: the text goes to
its end or to that of the context, with the tokens of the command line at the
same context. Only a prompt longer than the context is refused, with
`InvalidPrompt`. One that fills it exactly gets no token: `stop` says `context`,
or `eos` when the model ends there.

## Lifecycle

- `loadBonsai` reads a Blob or File. Worker JavaScript and one WASM
  binary must be available on load. The length is checked before
  anything is read. Rust counts the SHA-256 while the file comes: there
  is no model before the last byte, nor with another digest.
- A file has refusals of its own, which name no setting. `InvalidModel`:
  its length or its digest is not the published one. `ModelCut`: it
  ended, changed or could not be read any more before its last byte.
  `ModelTooLarge`: a part of it that the module must hold passes what the
  machine addresses.
- Generation needs no network access. Rust reads the vocabulary once for
  each module. The worker keeps the verified model, the rows of its context,
  the row of a request and its WASM high-water memory until disposal. On a
  graphics card the weights stay on the card, not in the module. Reuse an idle
  model for independent requests.
- `onPrefill` receives the prompt count after validation and allocation,
  just before evaluation. `onToken` receives each generated ID and
  newly complete characters. The final string includes a replacement
  character for any incomplete UTF-8 tail. EOS is excluded.
- Concurrent requests reject with `Busy`. An invalid input rejects
  with `InvalidPrompt` and leaves the worker usable. A signal already
  aborted before generation rejects with `Cancelled` without starting.
  Use synchronous callbacks. A callback that throws terminates the
  worker with `ConsumerError`.
- Aborting an active load calls `Worker.terminate()` on the page and
  rejects with `Cancelled`. So does aborting a request on the processor. On a
  graphics card an aborted request rejects with `Cancelled`, gives no more
  tokens, and leaves the model open. A closed model returns `Disposed` on
  further calls. `dispose()` closes it explicitly.
  Fatal worker errors also require a fresh load. Restart can require
  network access to reload the runtime. No offline cache is installed.

## Budgets

A request is bounded by the [context](#context) of its module and by nothing
else. The encoded prompt must fit the context; its quota need not. The bytes of a
request follow from it, as on the [command line](CLI.md#memory-and-reproducibility):
for each token of the context, the longest token of the vocabulary, which the
module finds in the file, and the 5 bytes of a message header. The longest token
of the pinned file has 128 bytes. That is 68,096 bytes
at 512 tokens and 1,089,536 at 8,192. No text that fits the context is longer;
a longer one is refused with `InvalidPrompt` before it is read. The worker gives
that count to the page when the module is ready. The page refuses a request that
cannot fit before it copies or sends anything, and encodes the others in one
buffer that never passes the count.

Rust asks the worker for the bytes of the local file in order, in pieces of at
most 1 MiB. On the processor it keeps them in one buffer, 248,302,272 bytes for
the 1.7B. On a graphics card it keeps the directory, and each piece goes to the
card as it comes. A File can be backed by disk. Browser internals, garbage collection and the storage backing a
user-created Blob are outside this count. The input is transferred once
to the worker and copied into the Rust request row. On the processor the F32 KV
cache is the largest row, and it [grows with the text](#context): 112 MiB for
512 tokens.

The build writes no ceiling on linear memory: a module grows to what its
context asks. To cap a build, give `TACOSGPU_WEB_MEMORY_BYTES` a positive
decimal byte count aligned to a 65,536-byte page, up to the wasm32 address
space. The linker also checks its minimum image size. A prompt whose places
pass the cap is then refused with `InsufficientMemory`, and an answer that
reaches it ends with `memory`.

```sh
TACOSGPU_WEB_MEMORY_BYTES=402653184 scripts/build_web.sh artifacts/web-384
web/tests/limits.sh
```

A cap applies to each instance separately. It does not reserve
the maximum up front, constrain total browser RSS or promise that
a given host can allocate it. A model or row allocation failure
reports `InsufficientMemory`. Instantiation or startup failures can
report `BackendUnavailable`.

## Reproduce the checks

- [Request tests](../web/tests/request.mjs), run with the ABI tests, hold what
  the page allocates and sends for a request that its context cannot hold.
- [ABI and chunk tests](../web/tests/module.mjs) use Node's built-in
  test runner. Real modules exercise unopened state and the memory that
  the binary declares. A tiny stand-in tests automatic fallback and copy
  scheduling. They run the [context tests](../web/tests/context.mjs) too:
  what the page checks, what the worker asks of the engine, what each
  refusal says, and a worker that never enters the module of the device
  while it serves. The [tests of what the file
  answers](../web/tests/file-answers.mjs) hold the settings that nobody gives
  and the three ends of a generation.
- [Browser test](../web/tests/browser.mjs) uses local Playwright and
  Chromium, optional development tools only. Set
  `TACOSGPU_BONSAI_GGUF` to an absolute path and optionally `CHROME`
  to the local Chrome executable. Run
  `node web/tests/browser.mjs artifacts/web` with `playwright`
  resolvable by Node. The temporary server binds only to loopback.
  The test maps `worker.test` to that server for an origin where the
  browser does not expose WebGPU. It checks both the page and worker.
- [Context in Chrome](../web/tests/context-browser.mjs) runs by hand on
  the pinned file, never in a hosted workflow. Add `TACOSGPU_CLI`, the
  command line built from the same tree, and run
  `node web/tests/context-browser.mjs artifacts/web`. It asks for a module
  without a way to compute and without a context, creates the module
  at 32, 512, 2,048, 4,096 and 8,192 tokens, at the length of the
  file and past it. Its browser has no card: asked for one, the processor
  stands in and says why. At 32
  tokens it goes to the end of the context, without a quota and with one past
  the room. It asks a module of 1,024 for 136 tokens. With `LONG=1`, it also
  sends it a request of 65,664 bytes and 513 tokens. It compares the tokens of
  each with the command line. About two minutes on the processor, and three more
  with `LONG=1`.
- [WebGPU by name without JSPI](../web/tests/without-jspi-browser.mjs) runs
  by hand on the pinned file too:
  `node web/tests/without-jspi-browser.mjs artifacts/web`. No switch of
  Chrome 159 takes JSPI away, so the test serves the worker of the build with
  one line in front, which removes the two entries of JSPI from the runtime
  of that worker. At 1,024 tokens the processor then stands in, says `NoJSPI`
  and gives the recorded answer. Without a context, the creation is refused by
  the name of the setting.
- The trials of a [graphics card](WEBGPU_GENERATION.md#desktop-checks-and-reproduction)
  and of [its proofs](WEBGPU.md#the-proofs-on-a-card) run by hand too.
- [ci/web-types/check.sh](../ci/web-types/check.sh) installs the TypeScript compiler and checks
  the types that the modules declare, by the examples that use them:
  [the web module](../web/tests/api.mts) and [the projection on a card](../web/gpu/tests/api.mts).
  The job `wasm-check` runs it, so the hosted checks cover every pull request.
  The SDK needs no JS package at runtime.

## Local performance report

In the [standalone page](#open-a-single-html-file), expand **Mesures de
la génération** after a request. **JSON** and **CSV** download one local
record. The page keeps only the last completed request. A new run or
engine reset clears it. Cancellation and errors leave no export. Neither
format contains the prompt, continuation, token IDs or local filename.
There is no telemetry or persistent history. Lengths and timing data
can still reveal usage patterns. Review files before sharing them.

| Field | Meaning |
|---|---|
| `model_load_ms` | File verification and worker startup including device preparation. Empty on worker reuse. Disk cache state is unknown. |
| `request_ms`, `ttft_ms` | From calling generation to completion and to the first non-EOS token, respectively. Both exclude model loading. |
| `prefill_ms`, `prefill_tps` | Page estimate from the prefill notification to the first token, after tokenization. Includes first selection and message delivery. |
| `decode_tps` | Output count minus one divided by elapsed seconds from first to last token. |
| `token_offsets_ms` | Up to 128 arrival times relative to the request start. CSV stores the JSON array in one cell. |
| `context_used` | Encoded input plus emitted output, excluding EOS and unused quota. |
| `gpu_reserved_bytes` | What the buffers on the device hold when the answer ends: the weights, the computation, and the keys and values that the text has taken so far. Browser RSS and device peaks are unknown. |
| `model_sha`, `runtime_sha`, `git_sha` | SHA-256 of pinned weights and embedded worker, plus the optional checkout revision from `TACOSGPU_GIT_SHA` or `GITHUB_SHA` at build time. |

The chart uses cumulative rates at the end of each group after the first
token, including a partial final group. GPU callbacks within a group
can arrive together. Do not treat their spacing as per-token compute
time. CPU delivery uses groups of one. A rate with no positive interval
is unavailable. Immediate EOS has no first-token time. Missing values
appear as a dash, JSON `null` or an empty CSV field.

The [tests](../web/tests/measurements.mjs) cover the calculations.
For comparisons record the hardware, browser, power mode and public
fixture separately and follow the [benchmark protocol](PO.md).
