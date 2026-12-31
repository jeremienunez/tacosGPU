# A dedicated CPU worker for Bonsai

The TG-010 worker runs a plain-text request on the CPU in a dedicated thread.
The default worker selects SIMD128 if supported and otherwise loads a scalar
module. Both binaries use the same Rust tokenizer, greedy sampler,
ordered products and streamed UTF-8 output. The browser chooses CPU
placement. No WebGPU, SharedArrayBuffer, multithreading or native CLI
is required. An explicit [WebGPU option](WEBGPU_GENERATION.md) loads a separate
binary for a device-resident decoder. The [mobile and GPU scenarios](../features/roadmap.feature)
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
the selected backend. A rejected budget or unavailable device can select
WASM. Cancelling an active request closes the worker. The next generation
loads a new worker from the same page. Its GPU budget covers explicit
device buffers only. No weights or user prompts are included in the build.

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

[web/site](../web/site) is the project's home page. A visitor gets the model,
talks to it and reads the speed, the first token, the context and the memory
of each answer, three of them as rings around the console. [machine.mjs](../web/site/machine.mjs) looks at the device
and picks WebGPU, WASM SIMD or scalar WASM. The worker still falls back by
itself if the graphics card refuses. Only Bonsai 1.7B runs.

The [model menu](../web/site/models.mjs) lists it with the 4B, 9B and 27B of
the [scaling study](../research/scaling/README.md). Auto picks the largest
model that surely fits: its largest table under the limits of the adapter,
its weights and state within a quarter of the memory that the browser
reports. A phone, a data saver or an unknown memory keeps the smallest. The
visitor can choose another. The menu closes what the device or the engine
cannot open, with the reason. That is still the case of the three larger
models: their hybrid graph is open in [TG-013](../TODO.md#mobile-beta-and-production).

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
worker checks the SHA-256, since it reports none. Titles are in Gabarito and
text in Figtree, both served by the page.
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
is closed: the chat template shuts the thought before the answer. Copy takes the
last answer as the model wrote it. After a stop, Try again sends the same
question in a new exchange. A finished answer does not offer it: the sampler is
greedy, and [gave the same words](../icm/runs/s4-home-page-acts/03-validation.md).

### What an engine can announce

The page takes today's limits when the loaded model says nothing. A model that
does more carries `can`, and [engine.mjs](../web/site/chat/engine.mjs) reads it.
None of it is in the public API yet.

| Announced | The page then |
| --- | --- |
| `can.context`, `can.maxNewTokens` | Counts and asks up to these numbers |
| `can.think: { budget: [least, most] }` | Opens Think first and passes `think: { budget }` to `generate` |
| `onToken({ id, text, part: "thought" })` | Writes it apart, then folds it at the first token without this part |
| Error code `Unsupported` | Gives the question back and keeps the worker open |

Before a model is loaded, the menu goes by its row in
[models.mjs](../web/site/models.mjs): `engine` opens it, `can` says the same as above.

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
  const model = await loadBonsai(file, { signal });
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
]);
```

The last message must not come from the assistant. The engine keeps no
state between calls, so send the earlier turns again each time. They share
the 512 slots with the answer, and `InvalidPrompt` says that they don't fit.

The [declarations](../web/index.d.mts) describe the public API.
Use `backend: "scalar"` for a controlled fallback. In automatic
mode, a small validation probe selects one module. A missing or
corrupt build fails explicitly. Only a positive SIMD probe enables
the vector path. [Four rows](../crates/tacosgpu-core/src/q1_panel.rs)
share an input. Every column contributes an F32 product per row
to a pair of F64 vectors, in order. A scalar tail handles uneven
row counts.

## Lifecycle

- `loadBonsai` reads a Blob or File. Worker JavaScript and one WASM
  binary must be available on load. The size is checked before the
  model allocation and Rust verifies SHA-256 before parsing.
- Generation uses the loaded bytes without network access. Rust
  rebuilds its borrowed GGUF views and tokenizer for each call and
  releases all request buffers on return. The worker keeps the
  verified model, a bounded prompt buffer and its WASM high-water
  memory until disposal. Reuse an idle model for independent requests.
- `onPrefill` receives the prompt count after validation and allocation,
  just before evaluation. `onToken` receives each generated ID and
  newly complete characters. The final string includes a replacement
  character for any incomplete UTF-8 tail. EOS is excluded.
- Concurrent requests reject with `Busy`. An invalid input rejects
  with `InvalidPrompt` and leaves the worker usable. A signal already
  aborted before generation rejects with `Cancelled` without starting.
  Use synchronous callbacks. A callback that throws terminates the
  worker with `ConsumerError`.
- Aborting an active load or request calls `Worker.terminate()` on
  the page and rejects with `Cancelled`. The closed model returns
  `Disposed` on further calls. `dispose()` closes it explicitly.
  Fatal worker errors also require a fresh load. Restart can require
  network access to reload the runtime. No offline cache is installed.

## Budgets

This initial Bonsai profile admits one prompt of 1–65,536 UTF-8 bytes
and 1–128 new tokens. The encoded prompt plus quota must fit 512 slots.
The worker copies the 248,302,272-byte local file in sequential slices
of at most 1 MiB into one Rust-owned buffer. A File can be backed by
disk. Browser internals, garbage collection and the storage backing a
user-created Blob are outside this bound. The input is transferred once
to the worker and copied into the Rust prompt row. The largest raw
activation allocation is the 112 MiB F32 KV cache at 512 slots.

Linear memory defaults to a maximum of 512 MiB for this profile. Choose
a positive decimal byte count aligned to a 65,536-byte page up to the
wasm32 address space. The linker also checks its minimum image size.

```sh
TACOSGPU_WEB_MEMORY_BYTES=402653184 scripts/build_web.sh artifacts/web-384
web/tests/limits.sh
```

This bound applies to each instance separately. It does not reserve
the maximum up front, constrain total browser RSS or promise that
a given host can allocate it. A model or work row allocation failure
reports `InsufficientMemory`. Instantiation or startup failures can
report `BackendUnavailable`.

## Reproduce the checks

- [ABI and chunk tests](../web/tests/module.mjs) use Node's built-in
  test runner. Real modules exercise unopened state and memory limits.
  A tiny stand-in tests automatic fallback and copy scheduling.
- [Browser test](../web/tests/browser.mjs) uses local Playwright and
  Chromium, optional development tools only. Set
  `TACOSGPU_BONSAI_GGUF` to an absolute path and optionally `CHROME`
  to the local Chrome executable. Run
  `node web/tests/browser.mjs artifacts/web` with `playwright`
  resolvable by Node. The temporary server binds only to loopback.
  The test maps `worker.test` to that server for an origin where the
  browser does not expose WebGPU. It checks both the page and worker.
- Use `tsc --strict --noEmit --target es2022 --module nodenext web/tests/api.mts`
  to check the declaration example. The SDK needs no JS package at runtime.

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
| `gpu_reserved_bytes` | Explicit [device buffer plan](WEBGPU_GENERATION.md#device-graph-and-memory). Browser RSS and device peaks are unknown. |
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
