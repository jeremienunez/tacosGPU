# TG-011 · A bounded WebGPU projection

Base `6377911`, [#42](https://github.com/jeremienunez/tacosGPU/pull/42).
[US-09, NFR-10/11 and ADR-002](../../../docs/PO.md) call for a portable
WGSL path with explicitly bounded transfers. The native and WASM
[Q1_0 reference](../../../crates/tacosgpu-core/src/q1.rs) accepts a
validated GGML type 41 table and one F32 input. Keep that contract
for a single matrix supplied by a caller as a local Blob.

- W07. Use Rust to plan whole-row chunks. Count the input, padded weights,
  output and readback against a byte budget, the device buffer and binding
  limits and workgroup count. Bound indices, reject invalid sizes and a
  one-byte shortfall, handle the last tile without touching stale bytes.
- Dispatch one workgroup per row without subgroups or shader-f16. Exercise
  both byte alignments in [18-byte blocks](../../../docs/FORMAT.md),
  columns 0, 7, 8 and 127 and multiple blocks. Require exact small dyadic
  results. Compare every row of the pinned
  [blk.0.attn_q.weight](../../../fixtures/bonsai-1.7b/reference_directory.tsv)
  using a deterministic input against the Rust scalar path. Require error
  at most 0.0002 + 0.00002 times the absolute reference value per row.
- Verify malformed data, insufficient room, missing GPU and destroyed
  device. A failed GPU attempt must discard its results and either
  recompute the entire projection through WASM or fail explicitly.
  Keep all device allocations local to one request.

No production dependency, model-wide dispatch, throughput claim, change
to the core or TG-010 integration. The [roadmap scenarios](../../../features/roadmap.feature)
W02 and W05 remain open for full inference. Distinguish a software WebGPU
implementation from physical hardware. Cargo, Node and local Chrome with
Playwright are available. The model stays outside source control.
