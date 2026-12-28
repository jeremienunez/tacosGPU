# Attention diagnostics and bounded replay

The [profile entry point](../../../research/prefill/profile/README.md)
connects three checks. It adds no runtime dependencies and changes no
default backend.

1. [kernels.mjs](../../../research/prefill/profile/kernels.mjs) derives
   three controls from the existing stripe shader. Writing softmax
   weights into the now-idle dot-product row permits a barrier removal.
   A separate control assigns two independent 128-thread cohorts to
   one group. It still issues separate K/V reads. That 256-thread path
   stays in the synthetic harness. Cross-group physical traffic and
   occupancy are outside the observations. The same F64 test covers
   the five sources at 21 lengths with poisoned tails.
2. [time.mjs](../../../research/prefill/profile/time.mjs) records pairs
   of GPU timestamps for entire batches. The order rotates across five
   variants. [summary.mjs](../../../research/prefill/profile/summary.mjs)
   verifies coverage and emits median and MAD. Short durations, wrong
   adapters and invalid clocks fail. The kernel test retains a synthetic
   4 MiB cache, 786,432-byte state and two 80-byte query buffers.
3. [prompt_scores.rs](../../../crates/tacosgpu-bench/examples/prompt_scores.rs)
   uses the pinned CLI loader and ordinary ordered scalar calls with
   independent caches. [quality.mjs](../../../research/prefill/profile/quality.mjs)
   compares CPU and GPU rows outside timing. Only the test origin adds
   a readback. Input ID agreement, returned winner, finite scores,
   KL, margin and error calculations are separate from the generation
   replay. The maximum row copy is 608,720 bytes.

[Model-free tests](../../../research/prefill/tests/profile.mjs) cover
kernel shape, barriers, timing, file alignment, near-zero probabilities,
winners and nonfinite scores. The [plan tests](../../../research/prefill/tests/plan.mjs)
reject unsupported settings. The existing CI runs those alongside the
Rust example fixture test. The [four-worker test](../../../research/prefill/compare.mjs)
keeps prompt panels fixed and selects the two scalar-head controls,
original and shared. The 384-token input is a deterministic truncation
of the same public numeric fixture family. Native output identity is
required before reporting performance.

Use the [profile commands](../../../research/prefill/profile/README.md)
and [stage checks](../../03_validation/CONTEXT.md).
