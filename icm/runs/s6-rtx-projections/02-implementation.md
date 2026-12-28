# Blackwell projection experiment

At `4c69951`, [the build switch](../../../research/prefill/build.mjs) accepts
`RTX_REDUCTION=fma` only with `SHARE_KV=architecture` and the automatic
profile. The [specialization](../../../research/prefill/rtx.mjs)
selects the alternate decode module at graph creation for hardware
reporting `nvidia`, `blackwell` and `isFallbackAdapter === false`.
Both the single-position projection and the output head use this
module. The prompt panels, KV policy, CPU path and standard worker
remain unchanged. Other and incomplete adapter labels retain the old
kernel. The worker reports `gpu.projectionReduction` in this build.

The [product kernel](../../../research/prefill/fma.wgsl) keeps 16
lanes per pair of rows. Each lane computes an INT8 binary dot for
each valid row and each tile. Store the dot independently of the
scale. Four lanes fold the contributions in order, at stride four,
using explicit WGSL `fma`. Keep both workgroup barriers and the final
sum across those four lanes. Invalid vocabulary rows supply zero,
participate in the barriers and write no output. Gate and up rows
remain separated by half the combined row count. The additional
storage is workgroup-local. One array of 192 four-float vectors uses
3,072 bytes total, compared with 512 bytes for the old partial sums.
The x and y components hold the scale pair and z and w hold the two
unscaled dot products. The first four lanes can reuse their own
entries after reading them. The second barrier makes the four partial
sums visible before the final reduction.
No new GPU buffers, dispatches or host readback are required.

[WGSL §17.5.32](https://www.w3.org/TR/WGSL/#fma) permits rounding the
multiply and addition separately, and §15.7.5 allows reassociation.
A replay on one driver therefore cannot establish bitwise equality
on every Blackwell device or compiler.

The [deterministic checks](../../../research/prefill/tests/rtx.mjs)
cover incompatible settings, adapter selection, original F32,
unchanged dispatches and grid shapes, vocabulary padding, reduction
offsets and cancellation in both projection widths. A baseline build
ignored the new flag, and the shader selection test failed before
implementation. The [core workflow](../../../.github/workflows/ci.yml)
runs these tests alongside prior variants. The local comparison of
worker trees for `0`, `1`, `auto`, `calibrate` and `architecture`
used the builder at `867caae` with the same base web artifacts.

```sh
scripts/build_web.sh
SHARE_KV=architecture RTX_REDUCTION=fma node research/prefill/build.mjs artifacts/rtx-fma
node --test research/prefill/tests/rtx.mjs
```

A first ordered variant stored a rounded product before the sum and
failed the full French trace in preliminary testing. Retain only the
version with explicit multiply-add and separate terms. The initial two-array FMA graph at `4c69951`
has SHA-256
`2716f9a3498bbd15056d5d45d921c7e881dc236974bcf7c0d6a201ea17e915c2`.

A follow-up screened workgroup sizes of 32 and 128 alongside an
interleaved layout. The latter keeps the same 64 invocations and the
same arithmetic. The updated layout assertions failed on the initial
shader and passed after the change. The final build matches the
interleaved timing bundle byte for byte. Its `gpu/graph.mjs` SHA-256
is `5d5b3ccc50597cc9ecf54dc3ce42f9c135c2185940c993e13cece3031e807eb8`.

The [hardware gate](../../03_validation/CONTEXT.md) owns the five
native traces, score replay and end-to-end throughput findings.
