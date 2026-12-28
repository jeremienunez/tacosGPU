# GPU variants · 2026-12-28

Initial review bases and successful core workflow runs before retargeting

- [#47](https://github.com/jeremienunez/tacosGPU/pull/47) into main,
  benchmark, [checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52253654706).
- [#48](https://github.com/jeremienunez/tacosGPU/pull/48) into #47,
  desktop lab, [checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52253657741).
- [#49](https://github.com/jeremienunez/tacosGPU/pull/49) into #48,
  Adreno profile, [checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52253663217).

Each also passed its push and roadmap checks. The [delivery record](04-delivery.md)
lists the final merge commits. The experiments at `c16bb15` require separate CI.

## Physical and numerical checks

[Lab commands](../../../research/prefill/DECODE.fr.md) at `c16bb15`.
Chrome 159.0.8154.112 on Linux x86-64, Vulkan under Xvfb with [the
same flags and drivers](../s5-resident-decode/03-validation.md) as
the original desktop comparison. Both physical adapters reported
non-fallback. On NVIDIA Blackwell (RTX 5070 Ti Laptop) and Intel
Xe-LPG, both attention implementations stayed within 1e-5 of the
F64 reference. Worst absolute errors were 4.40e-7 and 4.35e-7.
Poisoned tail checks covered 13 lengths including 512. The 14 packing
cases matched all 8,960 words per adapter against the separate passes
and passed 28,672 activation checks per adapter, untouched scratch and
out-of-range tests. Device loss, abort, offline use, replay after
restart, the 511 + 1 limit and budget fallback passed in the joint build.

The [stage baseline](../../03_validation/CONTEXT.md) passed with Rust
1.100.1, Node 24.15.0. Workspace tests passed 130 with 23 opt-ins
ignored, WASI core 110 with 11 ignored. The BDD registry, Python
oracle, format, Clippy, release build, WASM compile, layout, ICM,
workflow paths, roadmap, module, standalone and four plan tests passed.
The original PC and phone control builds were reproduced byte for byte.

## Paired performance

Use [the two numeric fixtures](../../../web/gpu/tests/workload.mjs)
and the [same external BitGPU revision](https://github.com/stfurkan/bitgpu/tree/fb2d6c00a9a6800a1d92722b87af03007c59ab10).
Pinned Bonsai 1.7B Q1_0, INT8 activations, F32 KV, 512 slots, greedy 128
output IDs, no prefix reuse. BitGPU receives verified IDs, TacosGPU
includes tokenization. Both workers keep the same model loaded.
Each series starts with an initial pair and three warm-ups. Five
measured pairs alternate order. The rate uses 127 first-to-last
delivery intervals. TTFT and duration use the page clock, excluding
model setup. Each TacosGPU request kept its 17 readbacks and
360,846,312 explicit GPU bytes. At 128 input tokens, packing reduced
dispatches from 50,064 to 46,480. At 15 it reduced 47,698 to 44,114.

Each pair of values below gives the **TacosGPU / BitGPU** medians for
that series. The delta compares those rates. Wins count faster TacosGPU
decode rates within the five pairs. Read across a row for comparison
with BitGPU. The two-worker sessions can run at different clocks and
temperatures. The [measured rows](../../../research/prefill/decode.csv)
separate the two-worker and rotating comparisons.

| GPU | Input | Variant | Decode tok/s | Delta | Wins | TTFT ms | Total ms |
|---|---:|---|---:|---:|---:|---:|---:|
| Adreno | 128 | Control | 120.30 / 93.86 | +28.2% | 5/5 | 394.6 / 1348.6 | 1449.7 / 2702.5 |
| Adreno | 128 | Packing | 121.50 / 94.88 | +28.1% | 5/5 | 395.4 / 1349.3 | 1441.1 / 2689.3 |
| Adreno | 128 | Shared KV | 119.88 / 106.92 | +12.1% | 5/5 | 396.6 / 1350.1 | 1456.1 / 2535.8 |
| Adreno | 128 | Both | 120.29 / 107.35 | +12.1% | 5/5 | 394.8 / 1347.5 | 1450.7 / 2530.9 |
| Adreno | 15 | Control | 127.32 / 100.36 | +26.9% | 5/5 | 59.1 / 194.4 | 1056.6 / 1460.8 |
| Adreno | 15 | Packing | 128.32 / 101.75 | +26.1% | 5/5 | 58.6 / 193.4 | 1049.2 / 1440.3 |
| Adreno | 15 | Shared KV | 125.74 / 102.63 | +22.5% | 5/5 | 59.2 / 194.8 | 1069.5 / 1432.8 |
| Adreno | 15 | Both | 126.56 / 114.80 | +10.2% | 5/5 | 58.6 / 193.2 | 1064.1 / 1299.0 |
| RTX | 128 | Control | 473.00 / 426.03 | +11.0% | 5/5 | 59.2 / 60.0 | 326.2 / 357.9 |
| RTX | 128 | Packing | 526.75 / 448.76 | +17.4% | 5/5 | 58.0 / 56.5 | 300.7 / 341.2 |
| RTX | 128 | Shared KV | 489.78 / 419.97 | +16.6% | 4/5 | 55.9 / 56.2 | 316.7 / 363.4 |
| RTX | 128 | Both | 521.35 / 447.34 | +16.5% | 5/5 | 56.4 / 59.6 | 300.0 / 343.1 |
| RTX | 15 | Control | 535.64 / 446.87 | +19.9% | 5/5 | 9.3 / 42.6 | 245.9 / 329.5 |
| RTX | 15 | Packing | 557.75 / 413.01 | +35.0% | 5/5 | 9.1 / 43.6 | 236.3 / 351.7 |
| RTX | 15 | Shared KV | 536.77 / 459.98 | +16.7% | 5/5 | 8.6 / 41.2 | 244.6 / 320.9 |
| RTX | 15 | Both | 555.07 / 449.72 | +23.4% | 5/5 | 9.2 / 40.8 | 238.1 / 324.0 |
| Intel | 128 | Control | 124.52 / 89.80 | +38.7% | 5/5 | 272.6 / 274.9 | 1294.6 / 1688.6 |
| Intel | 128 | Packing | 127.61 / 92.64 | +37.8% | 5/5 | 269.7 / 274.8 | 1263.3 / 1644.9 |
| Intel | 128 | Shared KV | 137.25 / 92.20 | +48.9% | 5/5 | 268.6 / 275.8 | 1193.9 / 1654.5 |
| Intel | 128 | Both | 136.82 / 88.15 | +55.2% | 5/5 | 266.7 / 274.5 | 1194.8 / 1716.0 |
| Intel | 15 | Control | 153.55 / 101.75 | +50.9% | 5/5 | 37.4 / 58.9 | 864.5 / 1307.8 |
| Intel | 15 | Packing | 155.89 / 101.51 | +53.6% | 5/5 | 37.2 / 58.8 | 851.8 / 1309.9 |
| Intel | 15 | Shared KV | 155.07 / 102.58 | +51.2% | 5/5 | 37.9 / 57.7 | 856.7 / 1297.6 |
| Intel | 15 | Both | 150.71 / 100.49 | +50.0% | 5/5 | 37.6 / 62.2 | 881.3 / 1324.8 |

## Direct rotation on PC

For each device, three fresh sessions with four workers each ran the long
input in rotating order. All 216 requests matched. Each column gives the
change in median decode throughput versus the control inside that session.
The final column is the median of those three changes. This test has four
models resident and different scheduling from the paired comparison.
Compare only within a campaign.

| GPU | Variant | Session 1 | Session 2 | Session 3 | Median |
|---|---|---:|---:|---:|---:|
| RTX | Packing | -1.90% | +9.45% | +0.04% | +0.04% |
| RTX | Shared KV | -2.65% | +5.50% | -0.41% | -0.41% |
| RTX | Both | +0.12% | +4.00% | -0.49% | +0.12% |
| Intel | Packing | -6.98% | -2.75% | -10.64% | -6.98% |
| Intel | Shared KV | -5.15% | +4.57% | -7.29% | -5.15% |
| Intel | Both | -7.62% | +7.53% | -6.42% | -6.42% |

## Thermal interruption and comparability

The OnePlus CPH2747 SM8850 reported Adreno840v2. The Chrome adapter was
Qualcomm adreno-8xx, hardware with JSPI. It was powered over USB, with
no device setting changes. The phone used the four-lane experiment.
The [loopback protocol](../s6-adreno/02-implementation.md) ran one
TacosGPU variant and one BitGPU worker at a time, with an explicit
screen wake lock. The page reported metrics over ADB after timing each
request. The default experiment, fused packing and shared KV short
case used the first campaign, with cooling between variants.

The first campaign stopped after request 103 when a GPU sensor read
101.5 °C. Android reported status zero at that sample. Battery was
33.3 °C and skin 37.1 °C. This is a joint peak, without attribution
to either engine. The incomplete shared-KV long series, including
13 requests, is kept separately in the local export and excluded
in full from all medians. No clock, power or throttling inference
follows from the temperature alone.

After cooling, the entire shared-KV long series and both combined
cases ran with pauses every three pairs. Resumption required the GPU
reading to be at most 50 °C, the skin reading below 34.5 °C and Android
thermal status zero. The second campaign used stricter stop conditions.
In particular, the reference ran faster in the cooled trials. The
contemporaneous BitGPU comparison is more informative than a ranking
across phone sessions. The thermal protocol is not a 30-minute test.

## Interpretation

- The fusion avoids global scratch transfers and removes launches, but
  128 invocations now synchronize for the combined operation. Paired
  heads cut duplicate logical reads, at the cost of fewer independent
  workgroups and two live accumulators. No GPU counters here establish
  the contribution of any single effect.
- On RTX, the median paired ratio against BitGPU and the raw ranking
  across sessions do not isolate kernel effects. In direct rotation
  both changes together differ from the TacosGPU control by only 0.12%
  at the median of three sessions. On Intel the combined change ranges
  from −7.62% to +7.53% with a median of −6.42%. There is no consistent
  joint speedup over the original experiment. Keep both options off
  until more evidence supports a per-adapter choice.
- Two numeric token traces and a synthetic attention check cannot
  establish corpus quality, energy per token or sustained performance.
  W03 and the release gate remain planned.

## Completion audit

All 432 requests in the 24 complete paired series matched the native
128-ID reference digest, as did the 216 direct PC requests. TacosGPU
won 119 of the 120 measured pairs on decode and 119 on total latency
across the four variants, including the control. This is separate from
the incremental effect of the experiments. On the OnePlus the long
combined median was 120.29 tok/s versus 120.30 in the original control
session. The corresponding BitGPU rates were 107.35 and 93.86 tok/s.

The phone logged 141 sensor samples in the first campaign and 375
in the second, including pauses. The maximum internal GPU reading
in the second campaign was 84.9 °C and battery reached 34.5 °C. All
observed thermal statuses were zero. The temporary reverse routes were
removed and the browser workers disposed. No model or raw prompts are
included in the research data.
