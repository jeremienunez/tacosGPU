# TG-010 · Implementation

Rust changes `5261a44`, `25e4cf6`, `2700863` and `718409e` prepared the browser path.

- [Q1 panels](../../../crates/tacosgpu-core/src/q1_panel.rs) use safe
  SIMD128 intrinsics when compiled for that WASM feature. Four independent
  products feed two pairs of ordered F64 sums. The scalar module calls
  the original single-row GEMV. Other targets keep their existing loop.
- The [web crate](../../../crates/tacosgpu-web/src/lib.rs) owns a single
  verified model, reparses the metadata and rebuilds all borrowed views
  for each request. This avoids self-references and lifetime extensions.
  The [ABI](https://github.com/jeremienunez/tacosGPU/blob/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5/crates/tacosgpu-web/src/worker.rs) exports bounded
  offsets and calls two synchronous imports for prefill and text.
  Neither import stores a pointer. No third-party Rust or JS runtime.
- The [client](../../../web/index.mjs) owns cancellation, busy checks
  and a dedicated [worker](../../../web/worker.mjs). Only the worker
  fetches a WASM binary. The local Blob is read one MiB at a time.
  A cancellation closes that instance. Reloading creates a new worker.
- `083b1a2` makes the initial scope's 512 MiB ceiling the default.
  `TACOSGPU_WEB_MEMORY_BYTES` can select another whole-page limit at
  build time. This covers linear memory only.

[W06](../../../features/worker.feature) binds request bounds and
invalid model size to [Rust tests](../../../crates/tacosgpu-web/tests/worker.rs).
[Q15 and Q16](../../../crates/tacosgpu-core/tests/q1_panel.rs) cover arithmetic.
[Small tests](../../../web/tests/module.mjs) and [limit tests](../../../web/tests/limits.sh)
run on the compiled binaries. The fallback and chunk scheduling unit test
substitutes a tiny host. The [Chromium test](../../../web/tests/browser.mjs)
requires local Playwright, a browser and the pinned model.

Run `scripts/build_web.sh`, `node web/tests/module.mjs`,
`web/tests/limits.sh`, `node scripts/web_size.mjs`,
`node web/tests/browser.mjs` and the standard ICM validation commands.
W01, W04 and W05 remain planned. No GPU or mobile-browser acceptance.
