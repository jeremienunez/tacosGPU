# Desktop implementation ready for review

Local branch `feature/tg-011-webgpu-generation`. The resident decoder,
the optional [paired comparison](../../../web/gpu/tests/comparison.mjs)
and [desktop results](03-validation.md) are separate from the single
projection PR #45. This work has not been published.

The [usage guide](../../../docs/WEBGPU_GENERATION.md) covers the higher
device budget, numerical modes and streamed output. The original CPU
worker remains the default. The project still needs ARM graphics testing,
broader quality checks and sustained runs. Next compare the same worker
on a mobile adapter, including fallback and cancellation.
