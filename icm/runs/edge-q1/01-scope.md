# Edge inference experiments

Question for TG-008/009/010/015 at `9888a4b`. Which Q1_0 projection and
cache layout merit a prototype on small ARM devices and in browsers?

Inputs are [PO](../../../docs/PO.md) NFR-01/02/03/05/06,
[roadmap](../../../features/roadmap.feature) A02, W01/W03, K01,
[Q1Matrix](../../../crates/tacosgpu-core/src/q1.rs), the [format](../../../docs/FORMAT.md)
and peer-reviewed papers with public kernels. Keep the Rust library untouched.

- Compare the actual scalar projection with reordered F32 sums and activation
  lookup tables. Include table construction, storage, small and large shapes,
  numerical error and a reproducible warm timing protocol on CI CPU and WebAssembly.
- Model bytes and bandwidth sensitivity from the actual tensor dimensions.
  Simulate grouped attention with tail tiles, outliers, quantized K/V and
  explicit metadata overhead. Check against a dense reference.
- Try an independent check with checksum-pinned tensor slices if accessible.
  No model files in Git. Publish assumptions, raw data, limits and a falsifiable
  follow-up. Hosted CPUs do not establish phone speed, thermal behavior or energy.
- No changes to the engine, product test status or GGUF reader. No estimates
  presented as measured generation. Existing CI and experiment-specific checks apply.
