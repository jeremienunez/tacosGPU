# GPU-resident execution

The [graph and resident plan](../../../docs/WEBGPU_GENERATION.md) at
`f0289c7` move prompt evaluation, all 28 blocks, KV and token selection
into WebGPU. The client API still reports an explicit fallback. The
decoder enters WASM once, with bounded request and ID batch views. The
embedding table is shared with the output head. W08 now counts the full
device working set, including both readbacks. No third-party runtime
dependency or change to the portable core.

The [comparison harness](../../../web/gpu/tests/comparison.mjs) at
`9656d1d` loads the same local file into two workers, alternates requests
and requires the recorded 128-ID digest from each. The caller supplies
the external BitGPU build from a pinned Git checkout. Run both precision
modes. Compare timing and ID evidence separately. The [GPU test](../../../web/gpu/tests/generation.mjs)
intercepts submissions, workgroups and maps to check the reported counts.
