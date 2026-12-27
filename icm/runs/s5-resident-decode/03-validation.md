# Resident decoder · PC validation, 2026-12-27

Engine `f0289c7` on `feature/tg-011-webgpu-generation`. The paired harness
at `9656d1d` has the same behavior as the run copy with shorter list and
log formatting. The [reproduction guide](../../../docs/WEBGPU_GENERATION.md)
uses [BitGPU 0.32.0](https://github.com/stfurkan/bitgpu/tree/fb2d6c00a9a6800a1d92722b87af03007c59ab10)
compiled externally. No engine code or model was fetched during inference.

Linux x86-64, Chrome 159.0.8154.112, Playwright, Xvfb, Vulkan. Both
adapters reported hardware execution. NVIDIA ran on the RTX 5070 Ti
Laptop (Blackwell) with PRIME and the NVIDIA ICD. Intel Xe-LPG used
the Intel ICD. The first Intel configuration failed to get a device.
These are explicit isolated test launch settings, not browser defaults.

- NVIDIA flags: `--enable-gpu --enable-features=Vulkan --use-angle=vulkan`.
- Intel flags: `--ozone-platform=x11 --disable-gpu-compositing --use-angle=gl --enable-gpu --enable-features=Vulkan --disable-vulkan-surface --ignore-gpu-blocklist`.
  WebGPU reported Intel Xe-LPG and isFallbackAdapter false. Page compositing
  and WebGPU compute use separate paths.

## Protocol

Both workers used the same local Bonsai 1.7B Q1_0 GGUF (SHA-256
`3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`).
The 15-token even-numbers fixture, greedy sampling, 512-position
context, F32 KV storage, 128 generated IDs and activation mode were
matched. Same browser and tab per pair. Models stayed loaded, context
went offline, no prefix reuse. BitGPU received the input IDs. TacosGPU
also tokenized the public fixture text. Startup and initial model upload
are excluded from the request timer. Page callbacks include worker message
delivery and token batching. Each engine went first on alternate pairs.

One initial pair and three warm-ups per mode preceded five measured
pairs. All 72 requests matched the full 128-ID digest
`d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4`.
The native reference also skips 58. Each rate uses the 127 intervals
between first and last callback. MAD is median absolute deviation.

| Hardware | Activations | TacosGPU tok/s ± MAD | BitGPU tok/s ± MAD | Median difference | Faster pairs |
|---|---|---:|---:|---:|---:|
| RTX | INT8 | 458.98 ± 0.33 | 437.33 ± 13.00 | +4.95% | 3/5 |
| RTX | F32 | 374.63 ± 0.22 | 183.63 ± 2.41 | +104.01% | 5/5 |
| Intel | INT8 | 114.83 ± 0.10 | 101.01 ± 0.34 | +13.68% | 5/5 |
| Intel | F32 | 55.09 ± 0.00 | 29.93 ± 0.06 | +84.05% | 5/5 |

| Hardware | Activations | TTFT ms, TacosGPU / BitGPU | Request ms, TacosGPU / BitGPU |
|---|---|---:|---:|
| RTX | INT8 | 31.6 / 45.6 | 308.4 / 337.1 |
| RTX | F32 | 38.9 / 40.5 | 377.9 / 730.2 |
| Intel | INT8 | 95.6 / 59.8 | 1,202.1 / 1,313.4 |
| Intel | F32 | 216.9 / 125.5 | 2,522.2 / 4,368.3 |

On Intel the reference returned its first ID sooner. This short desktop
fixture does not show general logit parity, corpus accuracy, mobile speed,
sustained speed or an overall NFR-06 win. W03 remains open.

## Verification

The [stage baseline](../../03_validation/CONTEXT.md) passed with Rust
1.100.1, Node 24.15.0. Both the current compiler and 1.81.0 passed 130
workspace tests with 23 opt-in tests ignored. WASI core passed 110 with
11 ignored. W06 and W08 passed under WASI. Clippy, formatting, TS types,
module limits and the pinned Rust worker test passed. The first ABI check
exposed changed callback order and a subsequent mock expected no undefined
fallback property. The assertions now check the sorted callback contract
and the worker omits an absent fallback hint. The focused Node suite passed.

On physical NVIDIA, the [GPU integration test](../../../web/gpu/tests/generation.mjs)
passed in both INT8 and F32 with LONG=1. It independently intercepted
17 maps, 19 submissions and 48,508 dispatches per list response. Invalid
budget, induced device loss, fresh startup, cancellation and offline
generation passed. The [old implementation](../s5-webgpu-generation/03-validation.md)
read back 28,156 intermediate rows for the same request and fed the final
ID back unnecessarily. The new path has no graphics test on ARM or AWS.
