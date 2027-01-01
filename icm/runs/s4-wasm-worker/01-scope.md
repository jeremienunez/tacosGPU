# TG-010 · A local CPU worker

Base `54329cd`, the [#41 merge](https://github.com/jeremienunez/tacosGPU/pull/41).
The [native scheduler](../../../docs/NATIVE.md) and [WASI runner](../../../scripts/wasi_runner.mjs)
do not exercise a browser. Prepare the single-worker part of
[US-08, US-10 and US-11](../../../docs/PO.md) in parallel with TG-009.
The mobile matrix and full [W01, W04 and W05](../../../features/roadmap.feature)
acceptance stay open.

- Use [Q1 panels](../../../crates/tacosgpu-core/src/q1_panel.rs) with
  wasm32 SIMD128 and test [Q15 and Q16](../../../crates/tacosgpu-core/tests/q1_panel.rs)
  against scalar words. Supply a separate scalar binary for unsupported hosts.
- Load only the [pinned file](../../../docs/MODEL.md) from a local Blob,
  in chunks, in one dedicated worker. Cap linear memory at 512 MiB.
  Reject wrong size before allocation and wrong hash before any parsing.
  Preserve the CLI plain-text semantics of ordinary markers.
- Drive [Greedy](../../../crates/tacosgpu-core/src/session/greedy/mod.rs)
  with one request at a time, 512 slots, up to 128 new tokens, at most
  65,536 UTF-8 prompt bytes. Refuse an empty input or a context overflow.
  Stream IDs and text through a typed module API. Abort terminates this
  worker. Reopening must start without any tokens from the cancelled run.
- Check browser responsiveness, local generation without network after load,
  cancellation, repeat and restart on available Chromium. Compare public
  [prompts](../../../fixtures/bonsai-1.7b/prompts.json) with
  [reference IDs](../../../fixtures/bonsai-1.7b/reference_outputs.tsv).
  Report exactly the checked prefix and whether fallback was forced.
  Cover error paths with small model-free tests. Measure bundle sizes.

No native dispatch or TG-009 changes, WebGPU, chat templates, persistent
storage, mobile claims, throughput claim or UI work. No weights or built
WASM in Git. The existing no_std core stays safe and dependency-free.
