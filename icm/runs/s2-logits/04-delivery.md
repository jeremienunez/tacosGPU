# TG-006 · Full S12 logits, 2026-12-27

[PR #35](https://github.com/jeremienunez/tacosGPU/pull/35) proposes
`feature/tg-006-logits` against `main` at `ac5414a`, after [#34](https://github.com/jeremienunez/tacosGPU/pull/34).
The [implementation](02-implementation.md) adds two tests, an independent
scalar F32 calculation and a 57-row fixture. The engine, CLI, dependencies
and README artwork are unchanged.

All 14 jobs passed at `83a947c`. The [validation record](03-validation.md#native-linux-checks)
links both native Linux runs. The [reproduction guide](../../../docs/LOGITS.md)
explains the numerical limits and how to measure the full differences
from llama.cpp on x86-64. This final documentation update records the
results. Check the latest [PR checks](https://github.com/jeremienunez/tacosGPU/pull/35/checks)
before merging.

## Next task

Run [A01](../../../features/roadmap.feature) on a physical 4 GB ARM64
device at context 512. Stream up to 128 tokens or EOS. Record the model
and build revisions, device, output IDs, stop reason, quality, peak RSS
and throughput as specified in the [backlog](../../../TODO.md#current-work).
The hosted checks establish numerical agreement on the two S12 cases only.
