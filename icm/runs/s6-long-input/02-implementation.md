# Two public lengths in the paired harness

The [workload selector](../../../web/gpu/tests/workload.mjs) accepts only
`INPUT_TOKENS=15` (default) or `128`. The latter generates the public
even-number sequence with one tokenizer ID per character for this exact
text. The [paired runner](../../../web/gpu/tests/comparison.mjs) checks
the actual prompt length and uses a separate output suffix. It still
refuses a mismatch against the native output digest. No generated model
text is written to the comparison files.

The [fixture test](../../../web/gpu/tests/module.mjs) checks text and ID
hashes, the old replay, distinct result names and unsupported lengths.
Run `scripts/build_gpu.sh`, `node web/gpu/tests/module.mjs`, then build
the [browser modules and external reference](../../../docs/WEBGPU_GENERATION.md#desktop-checks-and-reproduction).
Pass each vendor and precision to the paired runner. No changes to
generation, scheduling, default precision, device budget or SDK.
