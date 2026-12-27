# TG-008 · Thread reuse validation on the OnePlus

## Publication and branch scope

The parent [#39](https://github.com/jeremienunez/tacosGPU/pull/39)
targets main at `ebb137a` with head `55beed3`. Its 15 applicable
[checks](https://github.com/jeremienunez/tacosGPU/pull/39/checks)
passed, including [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52143382546),
[real model](https://github.com/jeremienunez/tacosGPU/actions/runs/52143382456)
and [roadmap verification](https://github.com/jeremienunez/tacosGPU/actions/runs/52143382508).
The publication job is main-only. These checks cover the parent.
Thread reuse stays local on `feature/tg-008-thread-reuse`.

## Test setup

2026-12-27. [Lab source](../../../research/oneplus/reuse/README.md)
at `3e73f1d`, [driver](../../../research/oneplus/reuse-run/README.md)
at `1fbf430`. The builds and device trial used the [same underlying
worker](../s3-arm-generation/03-validation.md) and four-row kernel with
two schedules in one executable. Verified local and remote release binary
SHA-256 `762f2aa70a5849ded6ee3181acd3c11d2c04e980f7f9556d27efc0061f039c1f`.
NDK r29 API 28, Rust 1.93.1. USB OnePlus CPH2747 SM8850 Android 17.
Pinned Bonsai 1.7B Q1_0 SHA-256
`3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
One fresh process and one response at a time. CPU affinity 4–7, four
threads including the caller. Process address-space limit 4,000,000,000
bytes. OS-managed frequencies. No GPU dispatch or power estimate.

Use 512 slots, greedy decoding, F32 activations/KV, 15 even-numbers input
IDs and 128 generated IDs. Scope covers the 28 blocks and vocabulary
head. Pool creation and scratch setup are part of load. Disconnect and
joining the pool are part of request time. The old and new schedules
each include the cost of synchronizing the four stripes. The candidate
also includes the extra copies into and out of its reusable rows.

## Local checks

On Ubuntu x86-64 at the code revision above, the required Cargo
checks used --locked --offline. Rust 1.93.1 and 1.81.0 workspace tests
passed (115 passed, 18 ignored each). Release build, format, Clippy on
all targets with warnings denied, pinned GB07, wasm32-unknown-unknown
check and WASI tests passed (105 passed, 11 ignored). The exported
lab's two release tests passed on both Rust versions, covering uneven
rows, exact values, the 151,669-row vocabulary tail, errors and teardown.
Clippy passed on the isolated release worker. The short host check is
recorded in [stage two](02-implementation.check.md).

Python BDD, oracles, ICM, layout, generation, profile summary, roadmap,
workflow paths, paired generation and thread-reuse tests passed. The
original four-row comparison summary was regenerated from its previous
raw packets and matched byte for byte after parameterizing the runner.

## Device results · 2026-12-27

The campaign manifest identifies `a33d9f2` (documentation on top of
the identical compiled source at `3e73f1d`). Each process selected
`TG_KERNEL=panel4` or `TG_KERNEL=pool` in the same release executable.
Three warm-up pairs then five measured pairs. The candidate led the
first warm-up. The control led three measured pairs. The first pair
alone hashed all 151,669 F32 scores per decision. Its two logs matched
each other and the previous 128 score fingerprints. Subsequent timings
exclude these checks. All 16 retained traces matched all 128 output
IDs of the [independently replayed list](../s2-generation/03-validation.md).
The known omission of 58 remains. The ordinary eight-ID reference
does not by itself validate a 128-ID continuation.

Each process logged 28,028 block and 128 vocabulary projections.
Each control created and joined 84,468 helpers. Each pool created and
joined three. Peak live threads observed per run was four including
the caller, independent of the cumulative launch count.

| Measured pair | Order | Control tok/s | Pool tok/s |
|---:|---|---:|---:|
| 1 | control first | 1.62875 | 2.60710 |
| 2 | pool first | 1.62470 | 2.59251 |
| 3 | control first | 1.64433 | 2.67059 |
| 4 | pool first | 1.61501 | 2.71682 |
| 5 repeated | control first | 1.63334 | 2.64123 |

Medians ± median absolute deviation across those five pairs. Decode
counts 127 intervals. Request throughput counts all 128 generated IDs.

| Metric | Recreate helpers | Reuse helpers |
|---|---:|---:|
| Decode tok/s | 1.62875 ± 0.00459 | 2.64123 ± 0.03412 |
| Prefill tok/s | 1.99819 ± 0.00792 | 4.05407 ± 0.03535 |
| TTFT after load, seconds | 8.078 ± 0.026 | 4.073 ± 0.055 |
| Request seconds | 86.112 ± 0.622 | 52.211 ± 0.583 |
| Request tok/s | 1.48644 | 2.45160 |
| Including load, tok/s | 1.46038 | 2.37842 |
| Load seconds | 1.546 | 1.558 |
| Peak RSS bytes | 375656448 | 375828480 |

The ratio of median decode rates was 1.62162 (+62.2%), a gain of
1.01247 tok/s. Individual ratios were 1.596–1.682, median 1.617.
The pool exceeded the prior 1.627318 tok/s by 1.01391 tok/s (+62.3%).
The matched control differed from that historical number by only 0.09%.
A single request took 33.90 s less at the median, with a 168 KiB increase
in the median process peak.

## Disconnect and limitations

During the last control the USB device disappeared at 17:34:30 UTC.
ADB exited 255 with 36 matching IDs and no final packet. Saved that
attempt separately. After reconnect, verified the device, executable
and model SHA-256, then reran the last pair from its first token at
17:34:58 UTC with the same driver trial and unchanged settings. The
full verifier accepted all 16 retained passages. A second calculation
checked the raw packets against JSON/CSV, the recorded IDs, worker
counts, hashes, medians, deviations and ratios. Device staging was
removed and the worker had exited.

Across 401 process samples the maximum CPU sensor was 60.2 °C and
battery readings were 28.4–30.2 °C. All reported thermal states were
zero. Only the repeated control showed worker swap, up to 90.3 MiB.
Excluding the entire final pair gives 1.62220 for the decode ratio.
Spot frequency readings were available on the first seven pairs only.
CPU 6 and 7 sampled frequencies were generally higher with reused
workers. This result includes OS scheduling, dynamic clocks and queue
costs. It cannot isolate the cost of spawning a thread. No inference
about energy, sustained speed or other workloads follows from this test.
