# TG-007 · Host profile ready for review

Local branch `feature/tg-007-profiling` starts at `690f9cb`. No push or
PR. [Commands](../../../docs/BENCHMARK.md#profile-block-zero-at-32-and-512-tokens)
and [evidence](03-validation.md) cover GB05–06. The branch adds a separate
native block-zero worker, not a change to the portable core.
Keep the weighted profiling task open until a matched candidate passes
at both lengths. The physical-device and sustained gates are independent.

Next, measure a candidate GEMV with the same affinities, prefixes and
quality checks. Confirm any observed change in full generation separately.
