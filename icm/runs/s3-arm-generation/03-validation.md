# TG-008 · OnePlus full generation · 2026-12-27

## Parent and build

[#38](https://github.com/jeremienunez/tacosGPU/pull/38) merged at
[ebb137a](https://github.com/jeremienunez/tacosGPU/commit/ebb137a0d616a58401e2f69ee81bd75ec68b07a5).
Verified the head `2373b9a`, identical merge tree and 15 successful
applicable checks. The main-only publication job was skipped on the PR.
The separate review bot had no quota and submitted no review.
All ten post-merge jobs passed across [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52136827100),
[model](https://github.com/jeremienunez/tacosGPU/actions/runs/52136827187)
and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52136827104).

Local `feature/tg-008-arm-projections`, harness `8bdfb0e`, exported
kernel source `f60b74e`, [protocol](../../../research/oneplus/pairs/README.md).
Rust 1.93.1 release, NDK r29 API 28. Same Android executable in all trials,
SHA-256 `fb7d987a774802d1bd2612d594c5bd6e57f42d1c326d4ee64ccbcbbfc2e9bbda`
verified locally and by ADB. NDK llvm-objdump confirmed vector F32
multiplication and F64 addition in gemv_f32_panel4 in this build.
Pinned Bonsai 1.7B Q1_0 verified on each side and at load.

## Device and workload

OnePlus CPH2747 SM8850, Android 17, USB. One process at a time with
RLIMIT_AS 4,000,000,000 bytes. Observed four threads and affinity 4–7
on every complete pass. Both modes use the same per-projection scoped
workers. This includes scheduling and join overhead, without fixed clock
frequencies. Compare only within this campaign. Earlier short CPU trials
used a different CPU placement and length.

The even-numbers fixture supplied 15 input IDs. Each complete request
used 512 slots, greedy decoding, F32 activations/KV, 28 blocks, 28,028
block products and 128 full vocabulary projections. Quota stop after
128 emitted IDs. No GPU execution. All complete traces agreed with the
prior [independent replay](../s2-generation/03-validation.md), including
its omission of 58. The first pair's 128 SHA-256 fingerprints were
identical across all 151,669 scores per step (19,413,632 F32 values).
No fingerprints computed in timed samples.

## First attempt · interrupted USB connection

Started at 16:23:39 UTC. Three warm-up pairs then three complete measured
pairs. The fourth measured pair began with a complete panel pass at
1.62274 tok/s. ADB exited 255 after 60 matching IDs of its scalar partner
at about 16:55:43 UTC. The worker wrote no final packet. USB enumeration
and ADB no longer listed the phone. No cause inferred. Preserve the
incomplete pair and omit both members from the following statistics.
The fifth measured pair was not launched in this attempt.

| Pair | Order | Scalar decode tok/s | Panel decode tok/s | Scalar TTFT s | Panel TTFT s |
|---:|---|---:|---:|---:|---:|
| 4 | scalar first | 0.72640 | 1.90346 | 19.631 | 6.243 |
| 5 | panel first | 0.70157 | 1.62664 | 19.890 | 8.086 |
| 6 | scalar first | 0.69978 | 1.62107 | 19.786 | 7.992 |

Exploratory medians across the three complete pairs, excluding all
warm-ups. Decode uses 127 intervals, ending at the last ID. Request
throughput counts all 128 generated IDs. Load includes file validation
and allocation. Each reported rate uses the device monotonic clock.

| Metric | Scalar | Panel | Panel / scalar |
|---|---:|---:|---:|
| Decode tok/s | 0.70157 | 1.62664 | 2.319 |
| Prefill tok/s | 0.81577 | 2.02453 | 2.482 |
| Request tok/s after load | 0.63709 | 1.48559 | 2.332 |
| Including load, tok/s | 0.63219 | 1.45926 | 2.308 |
| Request seconds | 200.914 | 86.161 | 0.429 |
| TTFT seconds | 19.786 | 7.992 | 0.404 |
| Peak RSS bytes | 375447552 | 375463936 | 1.00004 |

All 13 complete passes had the same output, eight recorded reference
IDs and 128 previously replayed IDs. The 674 polls recorded maximum
CPU sensor 55.6 °C, battery range 28.9–30.7 °C, no observed process swap
and zero reported thermal severity. This cannot exclude frequency changes.
The three decode ratios ranged from 2.317 to 2.620. This partial
measurement does not certify sustained performance or A02.

## Checks

All of the following passed. Cargo used --locked --offline.
Workspace tests with Rust 1.93.1 and 1.81.0 (115 passed, 18 ignored each),
release workspace build, cargo fmt, Clippy on all targets with warnings
denied, GB07 on the pinned model, wasm32-unknown-unknown check and WASI
under Node 24.15.0 (105 passed, 11 ignored). In the exported tree,
the release test q1::four verified split rows, tails and 151,669 output
rows, and Clippy passed on the release worker. Python BDD, ICM, layout,
independent oracles, generation, profile summary, paired summary and
roadmap tests passed. The full-series verifier correctly refuses the
interrupted campaign. An independent partial check matched raw packets to
JSON, CSV, counters and streamed IDs and recomputed the three paired results.
