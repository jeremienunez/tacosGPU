# TG-012 · Calibration impact on one Intel worker, 2026-12-28

The worker and decision rule come from `523128b`. Use the
[trial at ec95fb3](../../../research/prefill/profile/impact-trial.mjs)
and the [reporter at 02e32c7](../../../research/prefill/profile/report-impact.mjs).
The unmodified lab build on disk matched `artifacts/tuned` from the
[prior comparison](../s6-device-calibration/03-validation.md) byte for
byte. Only the graph served from memory gained a threshold override.
The calibration ran once when loading each worker. All four policies
used the same two pipelines and the same conditional dispatch code.

Linux x86-64, Intel Xe-LPG hardware, Chrome 159.0.8154.112, Playwright
under Xvfb, Node 24.15.0, Rust 1.100.1. Use the
[reproduction commands](../../../research/prefill/IMPACT.fr.md)
and [Vulkan settings](../s5-resident-decode/03-validation.md).
The pinned local Bonsai 1.7B Q1_0 uses INT8 activation, F32 KV,
greedy sampling and 512 slots. Browser networking was disabled after
load. Explicit GPU buffers remained 360,846,312 bytes. Process memory,
driver overhead and energy were outside the experiment.

## Experimental design

Run three consecutive launches. In each, each of ten rounds contains
four policies, beginning with a first run and a warm-up round. Discard
those two rounds. The next eight rounds form two balanced blocks. Each
policy occurs twice in every slot and each ordered pair of neighbors
occurs twice within rounds. All requests use 384 input tokens and
128 predictions at positions 384 through 511. Each complete request
includes prompt tokenization and prefill. Decode uses the 127 intervals
between the first and last token. The policy override and output checks
run outside the request timer.

Within each session take the median over eight measured rounds per
policy. For changes, pair policies within a round before computing
medians. Across launches take the median of the three session estimates
for each metric. The absolute medians need not reproduce the median
paired changes. Positive saved time means the candidate was faster.
Per-session MAD is the median absolute deviation of paired savings
around their median.

## Full-context measurements

| Session | Threshold | Shared steps | Load ms | Probe ms | Pipeline ms | Saved ms | MAD ms | Wins | Estimated requests |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 497 | 15 | 1720.9 | 325.2 | 5.0 | 20.20 | 5.65 | 8/8 | 17 |
| 2 | 505 | 7 | 1725.7 | 330.5 | 5.5 | 1.15 | 27.25 | 5/8 | 293 |
| 3 | 497 | 15 | 1671.0 | 316.4 | 5.3 | 10.65 | 6.60 | 7/8 | 31 |

| Policy | TTFT ms | Decode tok/s | Request ms | Paired decode change | Paired duration change | Faster rounds |
|---|---:|---:|---:|---:|---:|---:|
| original | 902.20 | 107.38 | 2083.50 | — | — | — |
| calibrated | 897.90 | 108.63 | 2069.25 | +0.97% | -0.51% | 20/24 |
| shared | 902.20 | 116.17 | 1998.05 | +8.49% | -4.37% | 24/24 |
| fixed481 | 901.65 | 109.64 | 2059.65 | +2.36% | -1.20% | 21/24 |

All changes in those two tables compare against the original. The next
table compares the measured policy against each reference directly.
Savings are the median of the three per-session paired medians.
A negative value indicates that calibration was slower.

| Reference | Saved request ms | Saved first token ms | Saved decode ms | Faster calibrated rounds |
|---|---:|---:|---:|---:|
| original | 10.65 | -1.65 | 11.30 | 20/24 |
| fixed481 | -9.50 | 1.10 | -13.05 | 5/24 |
| shared | -74.70 | -1.95 | -79.60 | 0/24 |

The [request rows](../../../research/prefill/profile/impact-requests.csv),
[session summaries](../../../research/prefill/profile/impact-sessions.csv) and
[paired savings](../../../research/prefill/profile/impact-pairs.csv)
retain slow runs and dispersion. End-to-end and component medians
are computed separately and need not add up.

## Interpretation and limits

The estimate rounds up (probe time + optional pipeline time) divided
by positive median savings over the original control. A matching path
has no attributable savings or payback estimate. Both intervals are
included in loading time. This is a projection for repeated identical
requests. The actual change to a fresh load would need separately
timed uncalibrated starts. In session two, paired savings of 1.15 ms
are small relative to 27.25 ms MAD, so 293 requests is particularly
uncertain. Only three independent calibrations were measured.

The calibrated policy retains the original dispatch for 113 or 121
of 128 predictions. Full sharing won all timed rounds against both
the original and the calibrated policy on this workload. The fixed
481 rule beat calibration in 19 of 24 rounds. The kernel probe does
not choose the fastest full-request strategy on this input. The
384-token case appeared in earlier work. No held-out workload,
different adapter, mobile or endurance conclusion follows. W03 and
release gates remain planned.

## Replays and local checks

All 120 generations matched the 128-token native digest including
24 first and warm-up requests. Each reported 55,472 dispatches,
17 readbacks and the expected number of shared predictions.
The three sessions used identical hashes for the nine served assets.
The pinned GGUF SHA-256 was
`3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.

At `02e32c7` the [baseline commands](../../03_validation/CONTEXT.md)
passed in this worktree after the GPU runs. This includes 130 workspace
tests (23 ignored), 110 WASI tests (11 ignored), Python oracles, BDD,
ICM, layout, release and wasm32 builds. Workflow path tests, formatting,
Clippy, GPU and web modules, standalone build and tests and roadmap
checks passed too. Running
`node --test research/prefill/tests/{adaptive,device,profile,plan,calibrate,impact}.mjs`
in Bash passed all 36 tests. An independent Python check recomputed
the paired timings, threshold counts, payback estimates and session
summaries against the raw local data.
