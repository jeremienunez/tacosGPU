# Desktop INT8 experiments · 2026-12-28

The candidate uses `3886ac3` on top of dispatch fix `f4724f4`. Linux
x86-64, Chrome 159.0.8154.112, Node 24.15.0, Rust 1.100.1, Xvfb,
Vulkan. NVIDIA Blackwell (RTX 5070 Ti Laptop, driver 595.112.07)
and Intel Xe-LPG are the two physical adapters on the same laptop.
Use the [lab commands](../../../research/prefill/README.md) with the
[existing driver and Chrome settings](../s5-resident-decode/03-validation.md).
The [individual trials](../../../research/prefill/measurements.csv)
include startup and warm-up records. Both campaigns matched all 128
native IDs in each of 144 requests. These are two public numeric inputs
on one PC, not an accuracy corpus.

## Which changes explain the gap?

[Rotating four workers](../../../research/prefill/compare.mjs) in one
offline page keeps the four models loaded. Every round executes the
four variants once, moving the first one to the end next round.
Medians below exclude the initial round and three warm-ups. Each uses
five calls on the [128-input case](../s6-long-input/03-validation.md).
All four variants use corrected projection geometry.

| Variant | Dispatches | RTX TTFT ms | RTX tok/s | Intel TTFT ms | Intel tok/s |
|---|---:|---:|---:|---:|---:|
| Control | 86,702 | 270.1 | 374.30 | 989.9 | 86.20 |
| Prompt panels only | 46,480 | 59.3 | 373.64 | 275.5 | 85.22 |
| Attention stripes only | 93,842 | 231.4 | 506.99 | 812.1 | 124.77 |
| Combined | 50,064 | 58.6 | 506.18 | 270.3 | 123.06 |

The old queue batched submissions while the shader graph still ran all
28 blocks separately for each known input position. The panel path now
processes 127 positions in eight passes through the layers. That change
accounts for most of the first-token gain. The reduction in elapsed
time cannot be attributed to weight traffic alone, as this path also
changes arithmetic scheduling, vectorization and dispatch overhead.

The original decoder assigns a whole attention head to one workgroup.
At 129 visible positions, the score loop needs a second iteration and
the serial accumulation of V continues to grow. Splitting each head
into independent groups of 32 keys speeds decode even though combining
their partial results adds 28 dispatches per scored token. Panels alone
do not increase decode throughput. In this experiment, stripes alone
are slightly faster than the combination during decode. Combining the
two cuts median total duration from 611.6 to 307.8 ms on RTX and from
2,465.6 to 1,301.9 ms on Intel.

## Paired check against BitGPU

[BitGPU at fb2d6c0](https://github.com/stfurkan/bitgpu/tree/fb2d6c00a9a6800a1d92722b87af03007c59ab10)
used the same external module as the [previous run](../s6-long-input/03-validation.md).
The two-worker harness uses the same pinned Bonsai Q1_0 file, greedy
sampling, INT8 activations, F32 KV, 512 slots and 128 generated tokens.
BitGPU gets pre-tokenized IDs. TacosGPU tokenizes the text. No prefix
reuse, no network during inference and no loading in the request timer.
Decode measures 127 intervals from first to last arrival. Each row
reports medians over five order-alternating pairs after one initial
pair and three warm-ups. MAD is median absolute deviation.

| GPU | Input | TacosGPU tok/s ± MAD | BitGPU tok/s ± MAD | Decode delta | Total ms, TacosGPU / BitGPU |
|---|---:|---:|---:|---:|---:|
| RTX | 128 | 554.59 ± 1.46 | 449.56 ± 2.40 | +23.36% | 282.4 / 335.1 |
| RTX | 15 | 568.74 ± 0.51 | 475.30 ± 2.30 | +19.66% | 232.1 / 313.6 |
| Intel | 128 | 128.00 ± 0.19 | 88.87 ± 0.11 | +44.03% | 1,262.9 / 1,703.1 |
| Intel | 15 | 143.86 ± 0.51 | 97.74 ± 0.16 | +47.18% | 921.0 / 1,360.9 |

The candidate won on decode and total latency in all 20 measured pairs.
The longer case gave 53.4 / 54.3 ms TTFT on RTX (3/5 faster), and
270.2 / 274.7 ms on Intel (4/5 faster). Treat first-token times there
as close. The shorter case gave 8.8 / 45.0 ms and 38.3 / 60.7 ms,
respectively. The four-worker and two-worker campaigns have different
device loads. Compare configurations within each campaign only.

## Failures, checks and limits

- Early exploratory variants included an invalid reserved WGSL name
  (`active`, CPU fallback), a missing local variant directory (HTTP 404)
  and the wrong grid size for the 384-workgroup gate. The dispatch test
  reproduced 8,192 versus 6,144 row pairs on the original Xe-LPG path.
  An extra pair could address activation data outside the valid row.
  No corruption was established. The exact-grid fix and validation were
  applied before collecting the tables. Screening probes, including a
  diagnostic with attention removed, are excluded from both campaigns.
- [F64 replay](../../../research/prefill/tests/attention.mjs) computed
  all 2,048 outputs at 13 cache lengths from 1 to 512 with poisoned
  invisible slots. Worst absolute errors were 4.40e-7 (RTX) and
  4.35e-7 (Intel) against a 1e-5 bound. This tests attention only.
  [Context checks](../../../research/prefill/tests/context.mjs) covered
  11 different prefix lengths, 511 + 1, rejection of 512 + 1 and replay
  after reuse. Hardware checks also covered device loss, abort, offline
  use and WASM fallback one byte below the GPU budget.
- Each worker still reserves 360,846,312 explicit GPU bytes. The browser,
  driver, verification buffers and entire system use additional memory.
  No total peak or energy comparison. GPU clocks varied during screening.
  The paired runs used the same browser and adapter for both engines,
  without locking clocks or controlling ambient temperature.
  No 30-minute test or ARM graphics trial. W03 and NFR-06 remain open.

## Local verification

The [stage baseline](../../03_validation/CONTEXT.md) passed, including
130 workspace tests (23 opt-in ignored) and 110 WASI tests (11 ignored).
The BDD registry retains 127 mapped and 11 planned scenarios. Formatting,
Clippy with warnings denied, workflow path checks and the six roadmap
tests passed. The two plan tests, eight GPU module tests, seven worker
module tests and six standalone tests passed.

The standard worker also passed `web/gpu/tests/generation.mjs` with
`LONG=1` on both GPUs in INT8 and F32. The experimental HTML was built
with `TACOSGPU_GIT_SHA` set to the full tested revision. Running
`node web/tests/standalone-browser.mjs /path/to/TacosGPU-RD.html`
on both GPUs passed offline replay, local export, abort, CPU restart and
invalid request handling. The file is 577,939 bytes, SHA-256
`95596bc746de9f0aa1dc0bec083e348183a32d15d4bd16a8c0508aff8ce3c050`.
