# TG-010 · Measurement setup

Use the existing [typed client](../../../web/index.d.mts) and the modules
built from the [web guide](../../../docs/WEB.md). The web source, worker,
Rust and build flags are unchanged. The local harness runs outside the
repository. No personal input, model weights, binary or raw log belongs
in this branch.

## Reproduction on a physical phone

1. Build with `scripts/build_web.sh`. Confirm that the files served match
   the build. Use a temporary loopback HTTP server, a private random URL
   and `adb -d reverse tcp:0 tcp:HOST_PORT`. Serve the module files and the
   verified GGUF to the phone over USB. Open that URL on 127.0.0.1 in
   `com.android.chrome` and keep the tab visible with a screen wake lock.
2. Transfer the [pinned model](../../../docs/MODEL.md) to a Blob, then
   call `loadBonsai(blob)` once. Record transfer and load separately.
   Confirm that the requested module is `simd.wasm` and that the client
   reports `simd`. Use the exact public fixture string with no suffix.
3. Reuse the loaded worker for independent requests. Run the initial
   request, three warm-ups and five timed generations. A fresh request
   reconstructs the tokenizer and session. Stream the count and update
   displayed text every four tokens. Post timings to the host only after
   the request ends. Sample Android thermal service and battery roughly
   every three seconds. Stop if the page hides or the user cancels.
4. Save the raw offsets locally. Dispose of the worker, release the
   screen wake lock, stop the server and remove the temporary reverse
   tunnel. No device-wide clock, CPU affinity or memory setting is needed.

## Timing

This extract shows the clock boundaries inside the benchmark page.

```js
const offsets = [], ids = [];
let promptTokens, setup;
const start = performance.now();
const answer = await engine.generate(prompt, {
  maxNewTokens: 128,
  onPrefill(n) {
    setup = performance.now() - start;
    promptTokens = n;
  },
  onToken({id}) {
    offsets.push(performance.now() - start);
    ids.push(id);
  },
});
const requestMs = performance.now() - start;
const ttftMs = offsets[0];
const decodeTps = 127000 / (offsets[127] - ttftMs);
```

The [native clock](../../../crates/tacosgpu-bench/src/timing.rs) uses
the same interval count. Page callbacks include Worker message delivery.
The prefill notification marks the beginning of prompt evaluation. The
first ID follows both the prompt and the first output step. A separate
prefill rate cannot be reconstructed from these events.

## Integrity checks

Require a visible page, active wake lock, advancing UI timer, SIMD backend,
15 prompt tokens, limit stop, 128 monotonically timed IDs, exact text and
the [ARM64 replay](../../../crates/tacosgpu-cli/src/engine/pinned.rs) ID
digest. Recompute the native median from the five measured runs. Keep
the extraction separate from the generation page. Verify the analysis
with deliberately changed records and retain every failed attempt.
