# Fixed KV sharing in a three-engine comparison

## Builds and controls

The lab and the standard workers match the sources on `main` at
`28586c9`. The two experimental builds differ in the first attention
pass of decode. See the [variant source](../../../research/prefill/variants.mjs)
and [shared kernel](../../../research/prefill/shared.wgsl). The control
schedules 16 single-head workgroups per stripe. The shared build uses
eight groups with two heads each. Keep span 16, split attention, no
fused packing and no calibration. On Android both builds pin four
projection lanes. Desktop uses automatic lanes.

- Chrome 159.0.8154.112, Playwright and Xvfb on Linux x86-64.
  NVIDIA Blackwell, RTX 5070 Ti Laptop using the [Vulkan settings](../s5-resident-decode/03-validation.md).
  Three independent launches. Reverse order of the inputs and loading
  of the two TacosGPU workers in session two. Offline after model load.
- OnePlus CPH2747 SM8850, Android 17, Chrome 159.0.8154.112,
  hardware Qualcomm Adreno 840v2, battery saver off. Chrome loads
  [local assets over USB](../s6-adreno/02-implementation.md).
  Measurements are uploaded to loopback after the request timer stops.
- Same local [Bonsai 1.7B Q1_0](../../../docs/MODEL.md) on every
  worker. [BitGPU](https://github.com/stfurkan/bitgpu/commit/fb2d6c00a9a6800a1d92722b87af03007c59ab10),
  local module SHA-256
  `ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8`.
  INT8 activations, F32 KV, context 512, greedy, no prefix reuse.
  Verify both native digests from the [public inputs](../../../web/gpu/tests/workload.mjs).
  BitGPU receives input IDs. TacosGPU tokenizes during the request.

## Timing

Three workers hold the model simultaneously and run serially.
For each input use nine rounds. Exclude one first round and two
warm-up rounds. With S for shared, C for control and B for BitGPU,
the six measured orders are SCB, CBS, BSC, SBC, BCS and CSB.
Pair only within a round. Each engine occupies each position twice.
No engine gets a dedicated GPU placement. The builds are in different
workers, unlike the [single-worker Intel trial](../s6-calibration-impact/03-validation.md).

TTFT runs from request submission through the first token. Decode
is 127 intervals divided by elapsed time from token one to token 128.
The full duration ends when the request resolves. Model transfer,
loading, cooling and digest checks are outside that duration.
For each metric take the median over six samples per session. For
relative changes, compute 100 × (shared / reference − 1) within each
round, then take the median of those six changes. On desktop report
the median of three session estimates. Report the total paired wins
across sessions. Ratios of the displayed medians can differ.

## Hardware results

| GPU | Input | Mode | TTFT ms | Decode tok/s | Elapsed ms |
|---|---:|---|---:|---:|---:|
| RTX 5070 Ti Laptop | 128 | shared | 53.00 | 543.78 | 285.75 |
| RTX 5070 Ti Laptop | 128 | control | 52.60 | 552.17 | 282.65 |
| RTX 5070 Ti Laptop | 128 | BitGPU | 55.75 | 425.03 | 354.30 |
| RTX 5070 Ti Laptop | 384 | shared | 170.55 | 524.04 | 414.20 |
| RTX 5070 Ti Laptop | 384 | control | 168.60 | 527.74 | 409.80 |
| RTX 5070 Ti Laptop | 384 | BitGPU | 165.25 | 396.57 | 485.90 |
| Adreno 840 | 128 | shared | 407.80 | 118.72 | 1478.05 |
| Adreno 840 | 128 | control | 411.70 | 118.04 | 1487.35 |
| Adreno 840 | 128 | BitGPU | 1343.20 | 93.41 | 2703.80 |
| Adreno 840 | 384 | shared | 1217.00 | 105.60 | 2419.45 |
| Adreno 840 | 384 | control | 1212.75 | 103.93 | 2436.10 |
| Adreno 840 | 384 | BitGPU | 4129.80 | 81.93 | 5683.10 |

Positive duration changes mean sharing was slower. A win is a strictly
shorter request in the same round.

| GPU | Input | Reference | Decode change | TTFT change | Duration change | Time wins |
|---|---:|---|---:|---:|---:|---:|
| RTX 5070 Ti Laptop | 128 | control | -1.52% | -0.29% | +1.10% | 1/18 |
| RTX 5070 Ti Laptop | 128 | BitGPU | +27.49% | -5.58% | -19.18% | 18/18 |
| RTX 5070 Ti Laptop | 384 | control | -0.70% | +0.56% | +0.88% | 5/18 |
| RTX 5070 Ti Laptop | 384 | BitGPU | +32.17% | +2.88% | -14.98% | 18/18 |
| Adreno 840 | 128 | control | +0.61% | -0.81% | -0.74% | 6/6 |
| Adreno 840 | 128 | BitGPU | +27.17% | -69.58% | -45.43% | 6/6 |
| Adreno 840 | 384 | control | +1.56% | +0.12% | -0.70% | 6/6 |
| Adreno 840 | 384 | BitGPU | +28.67% | -70.53% | -57.35% | 6/6 |

The [per-request CSV](../../../research/prefill/profile/sharing-requests.csv)
keeps first runs, warm-up, order and native digests. The [reducer](../../../research/prefill/profile/sharing.mjs)
checks both lengths and all eight session/length blocks. Compare with
the [session data](../../../research/prefill/profile/sharing-sessions.csv).
Numeric fields in these files are rounded to five decimal places.

## Thermal protocol and exclusions

One mobile attempt went into the background at transfer and timed out
with zero requests. The first active trial reached a GPU sensor peak
of 98.8 °C and was stopped after six warm-up generations. Android
thermal status was zero and battery temperature was 32.5 °C at that
sample. No timings from that trial contribute to the comparison.
Another attempt timed out before its first request while waiting
for the surface to drop below 34.5 °C. An unrelated application using
over three CPU cores in the background was stopped before the retest.
Its process restarted during the run, with zero CPU use in two spot
checks. Continuous absence of background work was not established.
The new trial ran with different thermal conditions. These results
cannot isolate the cause of the earlier spike.

Before the final series, keep the GPU start limit at 50 °C, allow
skin readings below 36 °C, require battery below 37 °C and Android
thermal and sensor status zero. Wait at least four seconds before
each generation. Stop at a reported warning, GPU at least 92 °C,
skin at least 37 °C or battery at least 39 °C. These are experimental
controls. No system protections or device-wide power settings changed.

All 54 pre-request checks passed. Maximum starting GPU temperature
was 49.8 °C, peak starting skin temperature 35.99 °C.
Across 601 readings in the successful phone session, the internal GPU,
surface and battery peaks were 81.1, 36.18 and 35.6 °C.
Both Android status fields remained zero. The RTX peaked at 77 °C
across 76 one-second samples. Each TacosGPU worker reported
360,846,312 explicit GPU buffer bytes. This does not cover driver
allocations, peak application memory or the other two workers.

## Local verification and limitations

All 216 completed requests in the retained launches matched the native
128-ID digests, including 72 initial or warm-up calls. All runs used
the same input fixtures and pinned GGUF. The hashes match the local
worker files and external module. Check the original and shared grids
before reporting. Two independent reductions matched. Run
`node research/prefill/profile/sharing.mjs` to reproduce the summary.

The [stage baseline](../../03_validation/CONTEXT.md) passed including
130 Rust workspace tests (23 ignored), 110 WASI tests (11 ignored),
release build, wasm32 target, BDD, oracles, layout and ICM. Formatting,
Clippy, workflow paths, roadmap, GPU and web modules, standalone and
39 lab tests passed. The local interactive report passed offline
browser checks at two widths with all six metric and input selections.

The comparison covers two public numeric inputs. One phone launch and
three RTX launches cannot establish sustained speed, general quality,
a cross-device default, energy efficiency or release readiness.
Placement, cooling and clock changes can dominate small deltas.
