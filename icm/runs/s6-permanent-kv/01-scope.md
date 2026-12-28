# TG-012 · Unconditional sharing on two other adapters

Follow the [Intel result](../s6-calibration-impact/03-validation.md)
on top of [#54](https://github.com/jeremienunez/tacosGPU/pull/54)
at `e6af753`. The unmodified worker sources match the [#53 merge](https://github.com/jeremienunez/tacosGPU/pull/53)
on main at `28586c9`. This is a separate measurement under
[US-12](../../../docs/PO.md). W03 remains planned.

- Test permanent first-pass KV sharing against the original lab and
  the pinned BitGPU implementation on RTX 5070 Ti Laptop and OnePlus
  CPH2747 hardware. Keep 512 slots, INT8 activations, F32 KV, 128 or
  384 input tokens and 128 greedy outputs. No change to default behavior.
- Use three RTX launches and one mobile session. Keep all three workers
  resident. Run one request at a time. Exclude three initial rounds
  before the six measured permutations. Report time to first token,
  decode rate and completion time, including slowdowns. Compare with
  both controls within each round and summarize sessions separately.
- Require identical input fixtures, model and worker hashes, native
  output digests and complete rotations. Monitor temperature with
  cooling on Android. A hidden or interrupted page cannot count. No
  endurance, broad quality, memory peak or release claim.
