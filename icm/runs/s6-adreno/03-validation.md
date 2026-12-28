# Adreno 840 · 2026-12-28 · Chrome Android

OnePlus CPH2747, SM8850, Android 17 and Chrome 159.0.8154.112.
ADB reported Adreno840v2. The browser reported Qualcomm adreno-8xx,
non-fallback, with JSPI. Both workers used the same local Bonsai
Q1_0 weights. USB power, Android battery saver off, no power policy,
frequency or affinity changes. All 80 requests kept the tab visible,
held the wake lock, ended at the limit and matched the 128 native IDs
using the [two fixture hashes](../../../web/gpu/tests/workload.mjs).
The reverse tunnels were removed after each series.

- Pinned model SHA-256 `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
- [BitGPU fb2d6c0](https://github.com/stfurkan/bitgpu/tree/fb2d6c00a9a6800a1d92722b87af03007c59ab10)
  module SHA-256 `ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8`.
- [Base lab](../s6-prefill-lab/03-validation.md) graph SHA-256
  `a62385782ad9aad8ea80648f2abcae4a6101d92d23929125ac6f39d08ece6cd9`.
  [Four-lane graph](../../../research/prefill/ADRENO.fr.md) at `a261019`,
  SHA-256 `ba02cbba660df15debca509eb974a3a45ea6b11beba7e8a15d271a44bc5981c3`.
  An initial comparison looked for the unserved TypeScript declaration.
  All eleven runtime assets matched their corresponding build. Only the
  graph differs between the two worker trees.

## Campaigns

[Trial data](../../../research/prefill/oneplus.csv) from the
[local USB harness](02-implementation.md). Use rows with phase
`measured` for the two paired campaigns. Medians use five samples,
MAD is the median absolute deviation. The first 64 and last 63
intervals use page offsets at output indices 0, 64 and 127.
Arrival times include worker transport and GPU batching.

1. Generic INT8 lab against BitGPU, 36 calls. TacosGPU decoded 78.79
   versus 99.58 tok/s with 15 input IDs, and 76.12 versus 92.99 tok/s
   with 128. TTFT on the longer input was 400.1 versus 1,334.6 ms.
   The generic lab lost on short end-to-end duration, won on long.
2. Four-lane pilot, eight independent TacosGPU calls. After excluding
   the first call per input, the three remaining calls per length gave
   127.15 and 120.20 tok/s. Excluded from the paired results.
3. Fresh four-lane vs BitGPU, 36 calls. The reference received verified
   input IDs, TacosGPU tokenized the fixture. Both used greedy
   selection, F32 KV storage, 512 slots, matching INT8 activations and
   no prefix reuse. Alternating order within each input. A 35-second
   pause preceded each follow-up series. In the final campaign USB
   transfer took 6.628 s and TacosGPU setup 3.901 s before the timer.
   Pauses and initialization are outside generation times.

| Input | Engine | Decode tok/s ± MAD | TTFT ms ± MAD | Request ms ± MAD | First 64 / last 63 tok/s |
|---:|---|---:|---:|---:|---:|
| 15 | TacosGPU | 127.24 ± 0.10 | 59.1 ± 0.6 | 1057.2 ± 0.7 | 126.23 / 128.28 |
| 15 | BitGPU | 98.34 ± 0.19 | 191.6 ± 1.5 | 1484.7 ± 1.5 | 95.05 / 101.79 |
| 128 | TacosGPU | 120.16 ± 0.01 | 393.7 ± 0.7 | 1449.9 ± 0.9 | 119.92 / 120.69 |
| 128 | BitGPU | 92.00 ± 0.25 | 1334.2 ± 0.5 | 2714.1 ± 3.2 | 88.06 / 96.30 |

The candidate won all 10 measured pairs on TTFT, decode and request
time. Versus BitGPU, median decode improved by 29.39% and 30.62%,
and elapsed times fell by 28.79% and 46.58%. These are short trials
on one device. The two profile campaigns ran sequentially, without
clock control. Comparing each against its contemporary baseline has
stronger controls. Reordering sums can change logits despite agreement
on the two traces.

## Thermal and memory observations

137 ADB samples span the three series including setup and pauses. The
maximum sampled GPU sensor reached 91.5 °C in the initial comparison,
83.4 °C in the pilot and 96.5 °C in the final comparison. Peak sampled
battery temperature during that comparison was 31.3 °C and skin was
35.6 °C. All sampled Android thermal statuses were zero. There is no
per-engine temperature attribution, clock trace or sustained claim.
The lowest observed system MemAvailable was 2,820,091,904 bytes.
Explicit TacosGPU buffers remained 360,846,312 bytes. Neither quantity
is process RSS, actual GPU peak allocation or energy per token.

## Verification

The [stage baseline](../../03_validation/CONTEXT.md) passed including
130 Rust workspace tests (23 ignored) and 110 WASI core tests (11
ignored), the BDD registry, oracle, release build and WASM check.
Formatting, Clippy, layout, workflow paths and roadmap tests passed.
GPU module, browser module, standalone and lab plan tests passed.
The new option test initially failed with a missing exception before
implementation. The four-lane HTML passed the offline desktop Chrome
test on NVIDIA with both 128-ID replays, export, cancellation and CPU
restart. Android used the byte-verified hosted worker over USB. The
downloaded HTML file itself was not tested on Android. W03, mobile
offline, sustained testing, full corpus and release gates stay open.
