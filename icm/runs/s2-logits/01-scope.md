# TG-006 · Full score rows for the two S12 cases

Start `feature/tg-006-logits` from [ac5414a](https://github.com/jeremienunez/tacosGPU/commit/ac5414a2e5587674227d247672daa6d9b6a79a84)
after [#34](https://github.com/jeremienunez/tacosGPU/pull/34). This follows
the [handoff](../s2-readme/04-delivery.md), [backlog](../../../TODO.md#current-work)
and [PO](../../../docs/PO.md) NFR-01, US-04, ADR-005 and S2.

## Comparisons

- [S13](../../../features/generation.feature) replays the input and continuation
  IDs of S12 from [the record](../../../fixtures/bonsai-1.7b/reference_outputs.tsv).
  Compare the entire vocabulary after **each** ID. For `even-numbers`, use
  positions 0–22 (15 + 8), including the score row after the last choice.
  For `chat-with-system`, use positions 0–33 (33 + 1), including the EOS
  decision. Never feed that final EOS. Reset position and history between cases.
- Compare all 57 × 151,669 finite scores with an independent test-only
  scalar F32 computation on the same size- and SHA-256-checked Bonsai GGUF.
  Use the [independent directory](../../../fixtures/bonsai-1.7b/reference_directory.tsv)
  for offsets, decode Q1_0 and compute every block independently. Run the
  production path with a 34-slot cache. Reuse one file and release each
  case before the next. Keep only the current layer and bounded score rows.
- Record absolute error, relative error with a stated rule at zero, top
  choices and close leads. Choose the numerical limits from measurements.
  Check all ten actual decisions including EOS. S12 still checks free
  generation. Freeze compact expectations to detect common drift.
- Quantify the differences from the recorded llama.cpp logits separately.
  Its CPU path rounds activations to Q8. Its own cross-platform tolerances
  cannot set the F32 limits. For full rows, check the per-case digests of
  a recreated x86-64 reference run before using them. Retain no model,
  binary dumps or raw prompts in Git.
- [S14](../../../features/generation.feature) runs offline. Reject a wrong
  length, non-finite score on either side, out-of-bounds error anywhere
  in the vocabulary or wrong clear winner. Test zeros and near ties.

## Validation

Run the [stage checks](../../03_validation/CONTEXT.md) and the regression
with and without the pinned file. Require both native Linux runners in
model CI for platform confirmation. WASM runs the offline checks only.
Keep engine code, dependencies, the CLI and the new README assets intact.
A01, benchmarks and accelerated paths have their own acceptance criteria.
