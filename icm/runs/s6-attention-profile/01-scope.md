# TG-012 · Explain attention cost and check score fidelity

After [#50](https://github.com/jeremienunez/tacosGPU/pull/50) at
`4e6a6a6`, investigate [the inconclusive decode experiments](../s6-gpu-variants/03-validation.md).
Follow [S6, US-12, NFR-01/02](../../../docs/PO.md). The [W03](../../../features/roadmap.feature)
comparison and the release gate stay open.

- Profile the first attention pass with WebGPU timestamps on Intel Xe-LPG
  and a desktop NVIDIA control. Use fixed F32 data, several visible
  lengths, warm-ups and balanced, repeated measurements. Compare the
  original 16 groups per stripe, a single-head variant with one fewer
  barrier, two independent heads in a larger group and the shared-KV
  variant from #50. Verify against F64 at stripe boundaries with poisoned
  tails (absolute error below 1e-5). Reject fallback devices, unavailable
  timestamps, invalid samples and mismatched shapes. Count static resources
  and report sensitivity to geometry. Do not equate group counts or time
  with hardware occupancy. Host performance counters are restricted.
- Keep the new path opt-in, preserving the original graph and its
  360,846,312-byte GPU budget. Compare it with the original on the
  [public fixtures](../../../fixtures/bonsai-1.7b/prompts.json) using
  the [recorded plain token IDs](../../../fixtures/bonsai-1.7b/reference_outputs.tsv).
  Compare all 151,669 final logits on 13 prompts with ordered CPU F32,
  check finite values and report argmax, margins, mean KL and differences.
  Require no new winner changes versus the INT8 control. No broad quality
  claim. Keep raw scores local and outside the shipped SDK.
- Require the 128-output native digest for timed end-to-end trials,
  distinguish kernel timing from generation, run model-free negative
  tests and the [ICM baseline](../../03_validation/CONTEXT.md).
  No engine default, extra CPU dependency, phone run or release change.

## Follow-up from the Intel pilot

The first synthetic timing sweep suggested a crossover near the far
end of the 512-slot window. Extend the length sweep and check the same
non-chat even-number fixture family at 384 input + 128 output on the
physical adapters with an independent CPU digest. Treat any divergence
as a failed comparison for that path. Do not select a default threshold.
