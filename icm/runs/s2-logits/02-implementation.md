# TG-006 · Full logits and independent scalar computation

- `a9afec3` pins the [scope](01-scope.md) after the [README change](../s2-readme/04-delivery.md).
- `2a9599f` adds [S13 and S14](../../../features/generation.feature).
  The [test driver](../../../crates/tacosgpu-core/tests/model_logits.rs)
  opens one checked GGUF and retrieves the same IDs from the recorded
  tokens, added tokens and individual positions. It checks the engine's
  cache length and fills the score row with NaNs before each call.
- The [oracle](../../../crates/tacosgpu-core/tests/support/logits/oracle.rs)
  and [weight reader](../../../crates/tacosgpu-core/tests/support/logits/weights.rs)
  depend on std alone. The layer-by-layer calculation uses separate causal
  attention and direct frequencies. One decompressed row serves the whole
  batch. The runtime and CLI are unchanged.
- The [comparison](../../../crates/tacosgpu-core/tests/support/logits/comparison.rs)
  checks every finite score as well as the lead over the second choice.
  The [compact fixture](../../../fixtures/bonsai-1.7b/scalar_logits.tsv)
  holds the two leading IDs and five F32 scores per row from the separate
  oracle. Full llama.cpp rows are optional and checked against both digests.
- `f80f71f` runs S13 explicitly in [model CI](../../../.github/workflows/model.yml)
  on both native runners. The workflow includes every Rust test helper
  under `tests/support`. The path and command tests cover the new suite,
  helpers, record and serial invocations.

Run the [stage commands](../../03_validation/CONTEXT.md), then follow the
[reproduction guide](../../../docs/LOGITS.md#reproduce) to compare the
stored samples and the full x86-64 reference. Keep full rows outside Git.
