# TG-012 · Attention calibration on three adapters, 2026-12-28

The pilot at `4dbd561` used full stripes. The second version at
`1017d3f` adds finer probes in the final stripe. Both start from
`2a90035`. The [hardware test](../../../research/prefill/tests/switch.mjs)
at `a05a5f8` also checks positions around 497 and 505. All performance
runs use the uninstrumented graph. The original and fixed-threshold
worker trees are byte-identical to their counterparts at `2a90035`.

## Protocol

Linux x86-64, Rust 1.100.1, Node 24.15.0, Chrome 159.0.8154.112,
Playwright, Xvfb, [Vulkan settings](../s5-resident-decode/03-validation.md).
Intel Xe-LPG and NVIDIA Blackwell (RTX 5070 Ti Laptop). On Android 17,
OnePlus CPH2747, SM8850, Adreno 840v2, same Chrome version, battery saver
off. Hardware adapters only. Use the [build and run commands](../../../research/prefill/CALIBRAGE.fr.md)
and [USB protocol](../s6-adreno/02-implementation.md). The OnePlus uses
the four-lane projection profile. The PC uses the automatic lane profile.

Both engines ran the pinned [Bonsai 1.7B Q1_0](../../../docs/MODEL.md)
on the same GPU, with INT8 activations, F32 KV, context 512, greedy
sampling and no prefix reuse. The [BitGPU revision](https://github.com/stfurkan/bitgpu/commit/fb2d6c00a9a6800a1d92722b87af03007c59ab10)
was fixed. The compiled reference module SHA-256 was
`ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8`.
Verify the module, worker file hashes, input traces, generated ID digests,
order, token counts, calibration reuse and selected positions before
aggregation. Both cases in the [workload](../../../web/gpu/tests/workload.mjs)
reached the 128-token limit. The benchmark includes tokenization by
TacosGPU. BitGPU receives the precomputed IDs. No loading, calibration,
USB transfer, log transfer or cooldown is in a request timer.

For each input alternate engine order, starting with TacosGPU.
Discard the first pair and three warm-ups. Use the median of the
remaining five per engine. Decode uses the 127 intervals from token
one to token 128. TTFT is the elapsed time to the first token. Request
duration ends on completion. Start new browsers for each PC input and
session. Reverse input order in session two. Reuse a single worker per
engine across both Android inputs in each version. The phone stays
visible with a screen wake lock. One earlier attempt was cancelled
before any measurements. Both completed series released the USB route.

## Results and limitations

[Session data](../../../research/prefill/profile/calibration.csv)
includes medians, median absolute deviations, loading times, selected
positions, paired wins and per-session changes. The two mobile rows
per version describe one calibration. Each version has 13 independent
loads. Both sets of 252 generations matched the native traces including
cold runs and warm-ups. Only the second set is summarized below.
For each metric, take the median across session medians on PC and
the single session median on Android. Compute changes within each
session before taking their median. Each pair of values is TacosGPU
followed by BitGPU.

| GPU | Input | TTFT ms | Decode tok/s | Decode change | Request ms | Time change |
|---|---:|---:|---:|---:|---:|---:|
| Adreno | 128 | 399.1 / 1355.3 | 120.50 / 99.06 | +21.65% | 1453.5 / 2640.2 | -44.95% |
| Adreno | 384 | 1207.6 / 4203.3 | 106.34 / 86.64 | +22.73% | 2402.6 / 5671.4 | -57.64% |
| Intel | 128 | 267.6 / 276.2 | 131.59 / 91.05 | +43.80% | 1234.4 / 1669.6 | -25.84% |
| Intel | 384 | 901.5 / 903.7 | 107.12 / 83.09 | +28.13% | 2087.0 / 2429.0 | -13.75% |
| RTX | 128 | 55.9 / 58.3 | 500.39 / 413.41 | +21.04% | 309.3 / 367.4 | -15.81% |
| RTX | 384 | 185.7 / 180.1 | 454.87 / 373.42 | +23.60% | 464.9 / 518.7 | -11.30% |

TacosGPU won all 70 measured pairs for decode and request time.
RTX long-input TTFT favored BitGPU in 12 of 15 pairs. For short RTX
inputs the median per-session change in TTFT was +1.64% even though
the two medians above point in the opposite direction. These small
differences are sensitive to worker placement and clock variation.

No pilot request used the shared kernel. On Intel the pilot often
favored it only at 511. The refined rule selected 497, 481 and 497
on short Intel sessions and original, 497 and 505 on long ones.
This led to 0, 15 and 7 shared predictions on the long input.
The only positive RTX decision (497) occurred on a short session that
ended at 255. Adreno was inconclusive and retained the original.
Neither RTX nor Adreno used a shared step in the paired comparison.

Median calibration times including scratch setup and clearing were
177.9 ms on Adreno, 331.4 ms on Intel and 93.2 ms on RTX, all within
the model load. Separate median times for preparing the optional
pipeline were 17.4, 5.85 and 7.6 ms. These are elapsed intervals,
not a measured incremental end-to-end startup penalty against a control.
The explicit GPU buffer plan is unchanged at 360,846,312 bytes.
Driver and browser allocations, peak process memory and energy are
outside these measurements.

The phone paused between groups and resumed below 34.5 °C skin
temperature, with the GPU sensor at most 50 °C and Android status 0.
Across 286 final samples, the internal GPU, skin and battery peaks
were 86.1, 35.17 and 34.0 °C. Both status counters remained at 0.
The pilot GPU peak was 86.9 °C. These are short trials with cooling.
The two inputs do not establish endurance, general text quality,
W03 or release readiness. A comparison with BitGPU cannot isolate
the effect of this switch. No default setting changes.

## Correctness and build checks

The [stage baseline](../../03_validation/CONTEXT.md) passed, including
the BDD registry, Python oracles, layout, ICM, workspace tests
(130 passed, 23 ignored), release build, wasm32 target check and WASI
(110 passed, 11 ignored). Workflow path tests, roadmap tests, formatting,
both Clippy modes, the prompt score example, GPU and web modules and six
standalone tests passed. The 30 lab tests include the new tail cases
which initially failed with the stripe-only rule. Rerun with
`node --test research/prefill/tests/{adaptive,device,profile,plan,calibrate}.mjs`
in Bash after building the web worker.

Outside timing, `SHARE_KV=calibrate` with the switch replay checked 12
cases per desktop GPU. All 24 final score rows were byte-identical to
the original including the 511 + 1 case. The Intel worker chose 497.
Across those cases it recorded 31 shared predictions and 868 dispatches
of the 8 × 16 grid, as expected for 28 layers. The RTX worker kept the
original and recorded zero. The same worker reused its decision across
requests.

The standard offline HTML passed the headless WASM fallback. Two
builds of each calibrated demo at `a05a5f8` reproduced the same SHA-256
per profile. The PC file was
`df772a5254f9e8fa1d67c191c5a9ec5074fa23859964ba06cb93c347d8ceacc5`.
The four-lane file was
`f08ad28938e4099eec676edc23ff02db2db9463ca28054e315a222242347b946`.
The actual OnePlus measurements tested the worker over USB. Browser
file handling of the standalone page on Android remains unverified.

On both desktop GPUs the lab generation test with `PREFILL_LAB=1 LONG=1`
passed on `artifacts/tuned`, including offline generation, device loss,
budget fallback, abort, boundary inputs and independent restart.
With `SHARE_KV=calibrate ADAPTIVE_DEMO=1`, the standalone browser
test verified the PC HTML on both adapters and the four-lane HTML on
RTX. It checked the native full-context digest, JSON and CSV, abort,
offline restart and fallback. These independent launches used 31
shared steps for the Intel demo and zero for both RTX demos. The
local comparison report also passed offline checks at 400 and 1300
pixels, including both lengths, all three metrics and 14 session rows.
