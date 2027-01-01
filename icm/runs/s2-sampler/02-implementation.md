# TG-005 · One greedy decision per call

The [scope](01-scope.md) covers a scalar baseline. The draft against
`9feb411` became [#31](https://github.com/jeremienunez/tacosGPU/pull/31)
at [2d11072](https://github.com/jeremienunez/tacosGPU/commit/2d1107251d50aa88bc25a63aed4c02c35ac6372b).

- [Greedy](../../../crates/tacosgpu-core/src/session/greedy/mod.rs) borrows
  the validated weights, a private state and a private cache. One working
  row and score row suffice for sequential calls across sessions.
  All IDs are checked before the prompt touches the cache.
- [S01, S09 and S10](../../../crates/tacosgpu-core/tests/generation.rs)
  use the small GGUF and explicit replay. [S11](../../../crates/tacosgpu-core/tests/session_allocation.rs)
  uses the existing counter. [S12](../../../crates/tacosgpu-core/tests/model_text.rs)
  uses the pinned tokenizer, file digest and two outputs from llama.cpp.
- The [independent calculation](../../../scripts/generation_scores.py)
  reuses the Python mirror and exact checks. It asserts the feedback
  path and rebuilds the decision record. The core workflow checks the
  record. The model workflow checks missing inputs separately, then
  serializes X10 and S12 to avoid two concurrent copies of the GGUF.
- [Gherkin](../../../features/generation.feature) keeps the S01 tag
  from the roadmap. S09–S12 are new. [Generation](../../../docs/GENERATION.md)
  documents the API, deterministic ordering, memory and reproduction.
- The EOS ID is supplied by the caller so synthetic model tests do not
  need a tokenizer. End markers inside a prompt do not end generation.

Checks before validation: `python3 scripts/check_bdd.py`,
`python3 scripts/check_layout.py`, `python3 scripts/check_icm.py`,
`python3 scripts/tests/test_workflow_paths.py` and `git diff --check`.
For execution use the [validation contract](../../03_validation/CONTEXT.md)
and [generation commands](../../../docs/GENERATION.md).

## Follow-up to #31

[#32](https://github.com/jeremienunez/tacosGPU/pull/32) targets the sampler
branch. The [command check](../../../scripts/tests/test_model_text_commands.py)
checks four examples and the model workflow. Each joint invocation runs
both ignored tests on one thread. The two missing-file probes still run
separately. This correction leaves Rust behavior and fixtures unchanged.
