# Desktop validation · 2026-12-28

Verified `45ee0b1` on Linux x86-64 with Rust 1.100.1, Node 24.15.0,
Chrome 159.0.8154.112 and the local [pinned GGUF](../../../docs/MODEL.md)
(SHA-256 checked). These results belong to the feature branch.

- [Baseline commands](../../03_validation/CONTEXT.md) passed. 127 mapped
  BDD tests and 11 planned scenarios. The workspace passed 130 tests with
  23 opt-ins ignored, WASI core 110 with 11 ignored. Rust formatting,
  Clippy with warnings denied and the workflow path checks also passed.
- The first clock test run lacked the new module. After implementation,
  `scripts/build_web.sh`, `node web/tests/module.mjs`, `web/tests/limits.sh`
  and the [clean npm build and tests](../../../docs/WEB.md#build-the-offline-page)
  passed. Six standalone tests include the four clock and export cases.
  Rebuilding with `TACOSGPU_GIT_SHA` set to the full tested revision
  produced identical HTML, SHA-256
  `ca3b2d79af02d399dff4edb1e0519c1857abd62ad097af785d0959f7a54bf3c4`.
  It measured 553,808 bytes raw, 215,995 with Node gzip level 9 and
  135,920 with default Brotli. Hosted WebGPU measured 59,309 bytes
  gzip with `node scripts/web_size.mjs`. No model weights included.

## File URL and offline downloads

Ran `node web/tests/standalone-browser.mjs` with the [existing desktop
launch settings](../s5-standalone-html/03-validation.md#browser-verification).
Chrome started offline on NVIDIA Blackwell (RTX 5070 Ti Laptop), Intel
Xe-LPG and in a third CPU-only context. Both physical adapters passed
the native digest for 15 input and 128 output tokens, the 17 readbacks
and the 16 plotted rates. The chart fit a 375-pixel viewport.
Both JSON and CSV were downloaded and compared, including all callback
times. No network request, companion file or page error was observed.

A second input of 128 repetitions of a space followed by a lowercase
`a` exercised a longer prefill. Both adapters reported 256 of 512
positions including 128 output tokens. All output IDs were 25, matching
this independent native trace (limit stop, no newline in the input).

```sh
printf ' a%.0s' {1..128} | target/release/tacosgpu \
  --model "$TACOSGPU_BONSAI_GGUF" --context 512 --max-new-tokens 128 --trace-ids
```

This repetitive workload checks accounting, not language quality. Both
adapters closed their worker on abort, cleared the report and restarted
on WASM with the reduced GPU budget. CPU-only Chrome used WASM SIMD.
A one-token reply had no decode rate. Rejected requests had no export.
No claim about mobile browsers, sustained speed or memory peaks.
