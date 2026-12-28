# TG-012 · Local profiling branch

`feature/tg-012-intel-attention` starts at the [#50](https://github.com/jeremienunez/tacosGPU/pull/50)
merge `4e6a6a6`. The [lab](../../../research/prefill/profile/README.md)
includes a CPU score exporter, a GPU row comparator, first-pass timing
controls and a context-boundary replay. [Evidence](03-validation.md)
covers the measured desktop hardware. The runtime default and README
automation are unchanged. Raw rows stay local. No push, pull request or
release is claimed for this branch.

Next, test an opt-in switch at the start of the 16th stripe on Intel,
against always-original and always-shared within at least three new
rotating sessions. Check the incremental pipeline setup cost and the
128-output digest. Require improvements in actual request latency before
considering any integration. A broad multi-step quality gate remains open.
