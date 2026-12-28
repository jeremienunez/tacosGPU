# Two desktop GPUs · 128 input and 128 output tokens

Tested `e269011` on 2026-12-28 on Linux x86-64, Chrome 159.0.8154.112,
Playwright, Node 24.15.0 and Rust 1.100.1. The [comparison procedure](../../../docs/WEBGPU_GENERATION.md#longer-paired-input)
used the local Bonsai 1.7B Q1_0 [pin](../../../docs/MODEL.md)
and [BitGPU](https://github.com/stfurkan/bitgpu/tree/fb2d6c00a9a6800a1d92722b87af03007c59ab10)
from an external clean checkout. The reference module SHA-256 was
`ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8`.

## Reference and commands

The native tokenizer read from this GGUF with `Markers::AsText` gave 128
IDs for the new sequence. Each position matched the fixed digit, comma
or space mapping in [workload.mjs](../../../web/gpu/tests/workload.mjs).
SHA-256 of space-separated decimal IDs, without a trailing newline:

- Input `7f4f92712037f2dc7d3ed5e3db0cfbf2143ac8031bfde9f345e2009d4e8e3400`.
- Native CPU greedy output `6479eba993626ad96bab60f4d2217808a30d34fa4fc00af5c47309296c72bbde`,
  128 IDs with a limit stop at context 512. The continuation followed
  the sequence through 124.

Use [the adapter-specific Vulkan drivers and browser flags](../s5-resident-decode/03-validation.md)
on an isolated Xvfb display. Run one configuration at a time after the
[external build and environment steps](../../../docs/WEBGPU_GENERATION.md#desktop-checks-and-reproduction).
For each of `nvidia` (RTX 5070 Ti Laptop, Blackwell) and `intel` (Xe-LPG)
set `VENDOR` and the matching `FLAGS` before the loop.

```sh
scripts/build_web.sh
for precision in int8 f32; do
  INPUT_TOKENS=128 PRECISION="$precision" xvfb-run -a \
    node web/gpu/tests/comparison.mjs artifacts/web artifacts
done
```

The two loaded workers ran in the same page with matching reported GPU
vendor and architecture, F32 KV, 512 slots and greedy sampling. BitGPU
received the pinned IDs, TacosGPU included text tokenization. Both
timers include worker transport and exclude initial loading. Prefix reuse
was disabled. One initial pair and three warm-ups preceded five measured
pairs, alternating order. Decode uses the 127 first-to-last arrival
intervals. MAD denotes median absolute deviation. The timings are from
the paired worker harness, separate from the page's rendering checks.

## Results

All 72 requests matched the full 128-ID native digest. The hardware
adapter, no-reuse and offline checks passed. Each TacosGPU request
reported 86,702 dispatches, 33 submissions and 17 readbacks.

| Adapter | Activations | TacosGPU tok/s ± MAD | BitGPU tok/s ± MAD | Median difference | Faster TacosGPU pairs |
|---|---|---:|---:|---:|---:|
| RTX | INT8 | 409.02 ± 0.13 | 434.78 ± 1.49 | −5.93% | 0/5 |
| RTX | F32 | 331.94 ± 0.35 | 194.25 ± 0.12 | +70.88% | 5/5 |
| Intel | INT8 | 84.49 ± 0.12 | 93.30 ± 0.13 | −9.45% | 0/5 |
| Intel | F32 | 47.50 ± 0.03 | 28.65 ± 0.11 | +65.80% | 5/5 |

| Adapter | Activations | Median TTFT ms, TacosGPU / BitGPU | Median request ms, TacosGPU / BitGPU |
|---|---|---:|---:|
| RTX | INT8 | 252.6 / 55.5 | 563.2 / 347.3 |
| RTX | F32 | 313.4 / 141.4 | 696.7 / 795.7 |
| Intel | INT8 | 1,013.1 / 274.9 | 2,517.7 / 1,635.6 |
| Intel | F32 | 2,030.3 / 1,597.3 | 4,702.4 / 6,030.8 |

BitGPU delivered the first token sooner in every configuration. Its
INT8 path also won on decode and total latency. TacosGPU's F32 decode
advantage outweighed its slower startup on both devices. These short
trials do not establish thermal stability, general numerical parity or a
portable ranking. Power state and ambient temperature were uncontrolled.
Memory peaks and energy were unavailable. W03 and NFR-06 remain open.

[Submission batching](../../../web/gpu/generation.mjs) still records
[the full layer loop](../../../web/gpu/graph.mjs) per position. Before
the first output, 127 positions use 338 dispatches each, then the
scored position uses 342. A useful next experiment is to share
projection weight reads across multiple prompt positions while
retaining causal attention. This is a hypothesis, not a measured cause.

## Regression checks

The [ICM baseline](../../03_validation/CONTEXT.md) passed, including
130 workspace tests (23 opt-in ignored) and 110 WASI core tests (11
ignored). Formatting, Clippy, workflow paths and six roadmap tests
passed. `scripts/build_gpu.sh`, `node web/gpu/tests/module.mjs`,
`scripts/build_web.sh`, `node web/tests/module.mjs` and
`npm test --prefix web/standalone` passed. The new selector test
initially reported a missing module before the implementation landed.
