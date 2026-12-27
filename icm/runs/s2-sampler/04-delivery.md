# TG-005 · Greedy generation ready for review, 2026-12-27

[#31](https://github.com/jeremienunez/tacosGPU/pull/31) proposes `feature/tg-005-sampler`
against `main` at `9feb411`. The [implementation](02-implementation.md)
adds deterministic decoding with private state and cache per stream.
The [API guide](../../../docs/GENERATION.md) gives the memory budget,
stop order and commands to reproduce the five [scenarios](../../../features/generation.feature).

[#32](https://github.com/jeremienunez/tacosGPU/pull/32) proposes `correction/tg-005-sampler/pr-31`
against [2d11072](https://github.com/jeremienunez/tacosGPU/commit/2d1107251d50aa88bc25a63aed4c02c35ac6372b).
The command test exposed three parallel examples before
[09e09d4](https://github.com/jeremienunez/tacosGPU/commit/09e09d4cc7d83e34e943ccd5962e46a270f457b6)
aligned them with CI. [41fa9f3](https://github.com/jeremienunez/tacosGPU/commit/41fa9f314e47cd52645e53c1cf9e1de1efe61a1e)
also checks that the joint command runs both tests.

The [validation record](03-validation.md) links native ARM64, x86-64,
WASI and pinned-model results. The [BDD matrix](../../../docs/BDD.md)
and [backlog](../../../TODO.md) record the scope. Check the latest head of
each PR before merging. This handoff records the changes submitted for
review and makes no claim of a release.

## Next task

For TG-006, run the two S12 prompts through a CLI that streams the decoded
text and reports the stop reason. Compare the token IDs and stop reasons
to S12. Define separate logit tolerances against an independent scalar F32
oracle. A01 still requires a real 4 GB ARM64 device at context 512, up to
128 generated tokens or EOS, with quality, memory and throughput recorded.
