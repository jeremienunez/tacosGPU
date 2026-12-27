# TG-008 · One-response worker reuse ready for review

The parent [#39](https://github.com/jeremienunez/tacosGPU/pull/39)
landed on main at [6da3194](https://github.com/jeremienunez/tacosGPU/commit/6da3194df5973aada7996154ae89c6e80d92896e).
The merge tree matches the tested parent `55beed3`.
[PR #40](https://github.com/jeremienunez/tacosGPU/pull/40) publishes
`feature/tg-008-thread-reuse` against main. The
[adapter](../../../research/oneplus/reuse/README.md) and
[paired driver](../../../research/oneplus/reuse-run/README.md) remain
isolated from the production engine. The [PR checks](https://github.com/jeremienunez/tacosGPU/pull/40/checks)
cover the standard workflows. The lab tests were run separately.

[Validation](03-validation.md) covers the phone and fresh control,
initial disconnection, replayed pair and all five measured pairs.
The median four-thread decode rate rose from 1.629 to 2.641 tok/s.
This experiment retains the same prompt and Q1 panel implementation.
The measured gain includes copies, synchronization and device frequency
changes. It is not a shipping decision or a new weighted completion.

Next, repeat the matched comparison with a longer actual input and
test cancellation and cleanup across sessions before runtime integration.
