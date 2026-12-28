# TG-012 · OnePlus Chrome WebGPU trial and literature review

Run the [experimental build](../../../research/prefill/README.md)
at `6a321d6` on the reconnected physical phone. Revisit
[W03](../../../features/roadmap.feature), [US-12](../../../docs/PO.md)
and [desktop evidence](../s6-prefill-lab/03-validation.md).
Use the same model, 512-position context, public 15 and 128 token
inputs, greedy 128-token cap, F32 KV and INT8 activations. Confirm
hardware acceleration or report refusal. Check native output digests
before comparisons. Attempt alternating pairs with the pinned BitGPU
build. Do not equate fallback, wrong IDs or hidden-tab runs to success.
Sample Android temperatures and memory availability. Stop for thermal
warnings or user cancellation. No sustained, release or ARM-wide claim.
Review arXiv and PubMed evidence for bounded next experiments. Never
infer actual device throughput from paper results.

## Follow-up from the literature and first trial

The Adreno takes the generic 16-lane decode path. Try four lanes on
both phases in an opt-in lab build. The standard prefill on this phone
already uses four. Require byte equivalence with the screened graph,
the original build by default, invalid shape rejection, exact dispatch
coverage and the same paired protocol on the device. Keep the primary
and confirmation results distinct. Package an offline candidate separately.
