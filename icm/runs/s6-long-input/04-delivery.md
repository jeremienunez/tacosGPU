# TG-012 · Desktop handoff

The local branch `feature/tg-012-web-benchmark` contains the
[standalone report](../s4-web-benchmark/04-delivery.md) and
[paired test](../../../docs/WEBGPU_GENERATION.md#longer-paired-input)
at `e269011`. [The results](03-validation.md) include all four
hardware and activation combinations. No release, new PR or change
to the hosted inference path is included. W03 remains planned.

Next, measure a bounded two- or four-position projection for prompt
processing, keeping the scalar-position fallback. Count scratch against
the GPU budget and preserve causal KV order. Test the 15- and 128-token
inputs on both GPUs for native ID agreement, TTFT and total latency
before deciding whether to enable it. Validate ARM graphics separately.
