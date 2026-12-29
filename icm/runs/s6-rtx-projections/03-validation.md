# Fixed-order projection replay on the RTX 5070 Ti Laptop

## Setup and controls

The prior [five input traces](../../../research/prefill/profile/architecture-traces.csv)
and the [French discrepancy](../s6-architecture-policy/03-validation.md)
are the reference. The prompts contain 38, 82, 223, 323 and 128 IDs
respectively. Reuse the pinned Bonsai 1.7B Q1_0 model and native
128-ID sequences from the Rust tokenizer and four-thread CLI.
Compare every complete list of IDs, including warm-ups. Do not select
an output based on the input, position, token ID, label or score.
Use [BitGPU fb2d6c0](https://github.com/stfurkan/bitgpu/commit/fb2d6c00a9a6800a1d92722b87af03007c59ab10),
module SHA-256 `ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8`.
No external model or text is sent outside this machine.

Linux x86-64, Chrome 159.0.8154.112, Playwright, Xvfb, NVIDIA
Blackwell hardware, [Vulkan settings](../s5-resident-decode/03-validation.md).
The RTX model is the laptop variant. All builds use greedy generation,
INT8 activations, F32 KV, 512 slots and 128 outputs with no prefix
reuse. Each TacosGPU worker reports the same 360,846,312 explicit
GPU buffer bytes and 17 readbacks. BitGPU uses the prepared input
IDs. TacosGPU includes tokenization. Start after loading and time
through completion. Decode uses the 127 intervals between tokens.
TTFT includes prefill and the first token. Never time the score readback
with the performance runs.

## Regression and screening

On the French case assert a shared 44-ID prefix. Stop at position 45
and read the 151,669 finite scores with the [diagnostic hook](../../../research/prefill/profile/readback.mjs).
Check the input IDs, returned winner and a separate 128-token replay.
The [score records](../../../research/prefill/profile/rtx-scores.csv)
show the original returning 1187 instead of 822. Simply summing
rounded products from left to right corrected position 45 but diverged
at 102. Both explicit multiply-add layouts reproduced the complete
four-lane score row at 45 and the entire native response. That does
not prove every score matches after each prediction or across drivers.

Preliminary trials screened mixed lane counts, separate and packed
coefficient storage, group dimensions and interleaving. The main
correction keeps the same two barriers, 16 lanes and 64-thread workgroup.
One geometry pilot stopped at startup because its runner lacked an
expected-mode parameter. Rerunning with `EXPECT=fma` verified the
active kernel. No pilot measurements enter the confirmation statistics.

## Two independent comparisons per layout

1. Three new Chrome sessions each load the previous architecture
   worker, the correction and BitGPU. Rotate load order. For each
   input, exclude one initial call per engine and time all six possible
   orders. There are 315 generations, 270 timed, 18 comparisons per
   prompt against each control. Check asset hashes and make Chrome
   offline before requesting any tokens.
2. In three more launches, use a test-only copy of one worker
   with the same model, buffers and prompt graph. Compile both decode
   pipelines. Switch outside the timer and invert order each round.
   There are 210 generations, 180 timed. The override is absent from
   both unmodified builds. This controls for buffer placement.
3. Compute each percentage as 100 × (candidate / baseline − 1) within
   a matched round. Take the median of the six ratios, the median
   between the three sessions, then the median over inputs. A negative
   duration change favors the candidate. Keep French visible but use
   only the four equal-output cases to compare speed with the prior
   engine. All five qualify against BitGPU.

The two-array correction at `4c69951` was tested first. A follow-up compared
interleaved storage under the same protocol after promising screening
results. Retain the interleaved layout only if it matches or beats the
first layout's four-input paired decode change in both comparisons.
The [two campaigns](../../../research/prefill/profile/rtx-layouts.csv)
are reported separately. Each uses its own baseline. Model selection
on this same small set limits the strength of the conclusion.

## Retained build and results

The selected interleaved implementation at `311fefe` runs on top of
the architecture review head at `c8ce806`. The verified worker graph
SHA-256 is
`5d5b3ccc50597cc9ecf54dc3ce42f9c135c2185940c993e13cece3031e807eb8`.

| Prompt | Input | Old tok/s | Fixed tok/s | BitGPU tok/s | First token fixed / BitGPU ms | Duration fixed / BitGPU ms | Paired decode vs BitGPU | Paired decode vs old | Same worker vs old |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fr | 38 | 543.43 | 544.60 | 459.31 | 20.30 / 47.20 | 253.20 / 321.95 | +18.98% | Different output | Different output |
| python | 82 | 537.00 | 538.14 | 451.96 | 37.35 / 46.30 | 273.90 / 325.60 | +18.86% | +0.04% | +0.09% |
| json | 223 | 529.96 | 531.27 | 433.89 | 99.95 / 91.05 | 339.45 / 384.15 | +22.75% | -0.08% | +0.50% |
| en | 323 | 522.85 | 523.50 | 426.68 | 149.65 / 150.20 | 392.05 / 447.30 | +23.10% | +0.49% | +0.04% |
| numbers | 128 | 535.98 | 536.32 | 447.50 | 55.85 / 57.65 | 292.40 / 341.50 | +20.36% | +0.30% | +0.31% |

All 105 corrected and 105 BitGPU sequences matched the native traces
in the [three-engine trial](../../../research/prefill/profile/rtx-sessions.csv).
All 105 corrected outputs in the [same-worker control](../../../research/prefill/profile/rtx-control.csv)
also matched. The initial version diverged only on French, at position
45 in each of 42 replays. The candidate won 90/90 measured decode and
90/90 duration comparisons against BitGPU. Across all five inputs
the median paired decode change was +20.36% and time changed by
-14.54%. Against the previous version, four matching outputs
give +0.17% decode in separate workers and +0.20% with shared
buffers. There are small per-input slowdowns. These measurements do
not establish zero loss for every input or GPU.

The observed GPU sensor peaks were 85 °C during the three-engine
run and 87 °C during the resident control. Clocks
and placement can shift between launches. Keep the two campaigns
separate. No assertion about energy or sustained rates. The local
report includes the individual timing CSVs, hashes, per-session
aggregates, controls, test drivers and the optional offline lab page.

## Reproduction

Build after `scripts/build_web.sh` as in the
[implementation](02-implementation.md). With NVIDIA and Playwright
configured, the local archive provides the native case generator,
`screen.mjs`, `run.mjs`, `resident.mjs`, reducers and exact commands
in its French guide. The stock and corrected worker trees used in the
retained test were compared to fresh builds. Replay the score check
with the four-lane witness outside the measured loops.

## Local checks and limits

The [stage baseline](../../03_validation/CONTEXT.md) passed, including
BDD, Python oracles, layout, ICM, Rust workspace tests (130 passed,
23 ignored), WASI tests (110 passed, 11 ignored), release build and
wasm32 check. Formatting, Clippy, workflow paths, roadmap, module
checks, 49 lab tests and seven offline page tests passed. Browser
replays exercised both adapters including loss, abort, offline use
and restart. Rebuilt bundles matched their timed counterparts. A
second reduction verified every recorded ID and the per-prompt
medians, paired changes and win counts. The optional report passed
offline checks at 400 and 1300 pixels for all 15 selections.

Verification is limited to these five prompts and one RTX model.
The GPU checks cover the tested Chrome and driver combination only.
W03 and broader quality and release gates remain open.
