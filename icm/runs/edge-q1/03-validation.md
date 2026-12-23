# Evidence and limits

The [reproduction guide](../../../research/edge/README.md) maps commands and
data to individual revisions. The [report](../../../research/edge/RESULTS.fr.md)
states assumptions, comparisons and forward-error limits.

- [Core CI, 94ccf76](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689893)
  ran registry, oracle, ICM, offline workspace tests, release builds and smoke
  benchmarks on both native runners and a separate WASM compilation check.
- [61f8c05](https://github.com/jeremienunez/tacosGPU/actions/runs/51392661991)
  and [ab57d12](https://github.com/jeremienunez/tacosGPU/actions/runs/51393436233)
  measured 8 candidates on 6 shapes over 16 balanced rounds after 3 warm-ups
  on ARM64, x86-64 and Chrome x86-64. Maximum sampled normalized absolute
  error was below 2.87e-7 against F64 (lab limit 2e-6).
- [Model follow-up, 94ccf76](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689722)
  verified the pinned GGUF SHA, then evaluated 2 × 512 positions per split.
  The registered policy chose Q8 groups of 16. The second pair had 1009/1024
  top-1 matches and mean KL 0.000676. Rust replay compared 197 projections
  on one position per split, each below 1e-4 relative L2 against NumPy.
- Local Linux x86-64, Python 3.12, NumPy 2.3.5, OPENBLAS_NUM_THREADS=1.
  The research suite passed 10 tests. Attention simulation covered 24 seeds,
  3 distributions, 4 context lengths and 2 queries per KV head. Both tile sizes
  remained below the 2e-5 relative L2 cap against F64. The extreme-key test
  separately controls for F32 dot rounding. Analysis and policy enumeration
  reproduced the cache sizes, threshold selection and 32,768-policy search.

Limits: short forced sequences with custom segmentation, single-position Rust
replay, warm projections and modelled bytes. The browser test is a CPU
microbenchmark only. No official tokenizer or model-level Rust validation,
phone, WebGPU comparison, power, peak RSS or thermal run. A failed YAML parse
in an earlier research commit was corrected before the first model run.
