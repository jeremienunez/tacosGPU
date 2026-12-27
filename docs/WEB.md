# A dedicated CPU worker for Bonsai

TG-010 preparation runs a plain-text request in one browser worker.
The default worker selects SIMD128 if supported and otherwise loads a scalar
module. Both binaries use the same Rust tokenizer, greedy sampler,
ordered products and streamed UTF-8 output. The browser chooses CPU
placement. No WebGPU, SharedArrayBuffer, multithreading or native CLI
is required. An explicit [WebGPU option](WEBGPU_GENERATION.md) loads a separate
binary for a device-resident decoder. The [mobile and GPU scenarios](../features/roadmap.feature)
are still open.

[Chrome on a physical OnePlus](../icm/runs/s4-mobile-generation/03-validation.md)
reproduced the 128-token native capture. The single-worker result varied
over repeated requests. The comparison includes setup and scheduling
differences from the four-thread native engine.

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
