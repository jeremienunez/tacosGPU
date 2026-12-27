# TG-008 · One-response worker reuse ready for review

The parent [#39](https://github.com/jeremienunez/tacosGPU/pull/39)
is open against main at `ebb137a`. Its head is `55beed3`.
The separate local branch `feature/tg-008-thread-reuse` starts there.
The [adapter](../../../research/oneplus/reuse/README.md) and
[paired driver](../../../research/oneplus/reuse-run/README.md) are
isolated from the production engine. No push or PR for worker reuse.

[Validation](03-validation.md) covers the phone and fresh control,
initial disconnection, replayed pair and all five measured pairs.
The median four-thread decode rate rose from 1.629 to 2.641 tok/s.
This experiment retains the same prompt and Q1 panel implementation.
The measured gain includes copies, synchronization and device frequency
changes. It is not a shipping decision or a new weighted completion.

Next, repeat the matched comparison with a longer actual input and
test cancellation and cleanup across sessions before runtime integration.
