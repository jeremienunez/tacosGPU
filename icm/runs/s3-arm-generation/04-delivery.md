# TG-008 · Four-thread full generation measured locally

Local branch `feature/tg-008-arm-projections`, synchronized with the
[#38 merge](https://github.com/jeremienunez/tacosGPU/pull/38) at `ebb137a`.
The [isolated harness](../../../research/oneplus/pairs/README.md) is in
`8bdfb0e` with the full-series verifier in `3b854a2`. No TG-008 push,
publication or default inference change. The interrupted trial is preserved
and the [completed campaign](03-validation.md#completed-five-pairs-after-reconnect)
covers five measured pairs. Four-row decode was 2.32 times the scalar
median on this workload. The gain includes thread scheduling and the
vocabulary head. Output IDs and the score audit agree. Keep the known
arithmetic task error separate from kernel correctness.

Next, measure a longer actual input with the same matched setup and
a compatible llama.cpp configuration for A02. Do not select automatic
dispatch from one device and one prompt.
