# TG-005 / S2 · Greedy generation

Baseline [9feb411](https://github.com/jeremienunez/tacosGPU/commit/9feb411ed85eaf1aad4e3d0741239e00bf276d33)
includes #30 through #29. Proposed branch `feature/tg-005-sampler` into `main`.
See [PO](../../../docs/PO.md) US-05, US-07 and the isolation part of US-18,
[BDD](../../../docs/BDD.md), [S01](../../../features/generation.feature),
[cache](../../../docs/SESSION.md) and [text](../../../docs/TEXT.md).

- Start with one validated ModelWeights view, a nonempty prompt of IDs and
  one EOS ID from the same vocabulary. Prefill in order. The prompt may
  contain EOS, including at the end. Reject a bad ID, a prompt past context
  or wrong lengths before advancing the first token.
- Select the first maximum of finite F32 scores in one scan. Reject an empty
  row, NaN and either infinity. An equal score keeps the smaller ID.
- Per session the caller lends one cache at a fixed context and one state.
  Sequential sessions reuse one scratch row for that context and one row
  of scores. Use the existing checked lengths. No heap, new dependency,
  hidden copy of weights, sliding window or unbounded output buffer.
- One call returns one ID or a stop. A zero remaining quota wins immediately.
  Then EOS wins even at full context. Otherwise a full cache stops without
  emitting. A non-EOS token goes through every block exactly once before it
  is returned. A terminal stop is stable. Short rows can be retried.
  An arithmetic failure during decode ends this session with the same error.
- S01 compares alternating sessions to isolated replay, including every
  visible key and value in both blocks and all score words at each decision.
  Use the small model of scripts/model_session.py, histories [4,0,2] and
  [1], EOS 1, three emissions at most. Verify choices independently.
- S09–S11 cover choice, boundaries, failures and allocation. S12 uses
  fixtures/bonsai-1.7b/reference_outputs.tsv and the pinned GGUF for a
  multi-token continuation and a conversation that ends with EOS. No guess
  of a top-1 across near ties. Compare the chosen sequences explicitly.
- Run the [validation contract](../../03_validation/CONTEXT.md), both
  character tables, format, lint and pinned-model tests. Keep native ARM64
  pending until a native runner executes this change. A01 needs real
  hardware, quality thresholds and a CLI in TG-006. Random sampling,
  scheduling, cancellation, device timing and browser support are out.
