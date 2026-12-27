# TG-007 · Host profile ready for review

The profiler was developed from `690f9cb` on `feature/tg-007-profiling`.
The initial handoff was local. [Commands](../../../docs/BENCHMARK.md#profile-block-zero-at-32-and-512-tokens)
and [evidence](03-validation.md) cover GB05–06. The branch adds a separate
native block-zero worker, not a change to the portable core.
Keep the weighted profiling task open until a matched candidate passes
at both lengths. The physical-device and sustained gates are independent.

Next, measure a candidate GEMV with the same affinities, prefixes and
quality checks. Confirm any observed change in full generation separately.

## Publication order

Verified the [profiling branch](https://github.com/jeremienunez/tacosGPU/tree/feature/tg-007-profiling)
on GitHub at `9d70373` after [synchronization](03-validation.md#branch-synchronization--2026-12-27).
The parent [#37](https://github.com/jeremienunez/tacosGPU/pull/37) targets
main. The [profiling review](https://github.com/jeremienunez/tacosGPU/pulls?q=is%3Apr+head%3Afeature%2Ftg-007-profiling)
targets `feature/tg-007-generation` for the incremental diff. Keep it
in draft until the parent lands. Then retarget to main, recheck scope and
CI, and only then retire the parent branch. Review fixes follow the
[correction cycle](../../../CONTRIBUTING.md#correction-cycle).
