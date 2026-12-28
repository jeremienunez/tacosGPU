# Architecture selection · multi-prompt hardware check

## Inputs and revisions

The [selector](../../../research/prefill/architecture.mjs) and its
[tests](../../../research/prefill/tests/architecture.mjs) are at
`520bf50`, with the optional UI at `17d4227`. Integrated review head
`7ac5614` locally at `b694065`. Rebuilding the two workers on that
revision reproduced the tested directories byte for byte. The original
builds with sharing off, on, automatic or calibrated are unchanged.

Use Bonsai 1.7B Q1_0 at the [pinned digest](../../../docs/MODEL.md)
and [BitGPU fb2d6c0](https://github.com/stfurkan/bitgpu/commit/fb2d6c00a9a6800a1d92722b87af03007c59ab10),
module SHA-256 `ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8`.
The [trace identities](../../../research/prefill/profile/architecture-traces.csv)
cover a new French narrative (38 input tokens), a Python completion
(82), structured JSON (223), English field notes (323) and the existing
128-token numeric control. Each is plain text. The local protocol
includes the text generator. Encode with the Rust tokenizer and
`Markers::AsText`. Generate greedy reference IDs with the release CLI
using `--context 512 --max-new-tokens 128 --threads 4 --trace-ids`.
Hash the decimal IDs joined by a single space without a trailing newline.

Chrome 159.0.8154.112, Node 24.15.0, Rust 1.100.1, Linux x86-64.
Three fresh browser launches per PC adapter with Playwright, Xvfb
and [Vulkan settings](../s5-resident-decode/03-validation.md).
One hardware Chrome session on the OnePlus CPH2747 SM8850,
Android 17, Adreno 840v2. USB transfer and sensor collection follow
the [Android protocol](../s6-permanent-kv/03-validation.md). A separate
preliminary RTX launch during native reference generation is excluded
from timing. It first exposed the French divergence.

## Paired design

INT8 activations and F32 KV. Each physical adapter is checked, with
no fallback, no reused prefix, 512 slots and a 128-token cap or EOS.
All requests reached the cap. Each TacosGPU worker reported 360,846,312
explicit buffer bytes. This excludes the driver, other workers and
peak application memory. The OnePlus uses four projection lanes
explicitly. Desktop lanes remain automatic.

1. Run each prompt once on the unmodified architecture build. Assert
   its reported mode and 128 shared predictions on Intel and Qualcomm
   or zero on NVIDIA. Dispose that worker.
2. In a separate test copy prepare both pipelines even on RTX. Use
   the actual predicate at setup and evaluate its choice or inverse
   on each scored position. Neither the override nor the additional
   input-ID readback is shipped. Alternate in the same resident worker.
   Check exact input IDs against the native tokenizer and assert all
   scheduled steps. Use a second dedicated worker for BitGPU.
3. Exclude an initial numerical warm-up per mode. Three measured rounds
   per prompt rotate mode order so each occupies every position once.
   Reverse the cycle direction by session and prompt. Three rounds
   balance position, not every possible ordered predecessor. Compare
   modes only within each session, prompt and round.
4. Calculate decode over the 127 intervals between 128 tokens. TTFT and
   duration start at submission. Generation includes callback overhead
   and TacosGPU tokenization. BitGPU receives the prepared IDs. Transfer,
   loading, cooling, digesting and result uploads are outside the timer.
   Take the median of the three per-round ratios, then the median over
   PC sessions. For the common set, take the median over four prompts
   with equal weight. The ratios need not match ratios of median speeds.

## Accuracy and timing

Seven launches produced 371 generations including 35 stock checks,
21 warm-ups and 315 measured requests. Of these, 350 matched the native
output digest. The 21 different outputs were all RTX TacosGPU responses
on the French text. All three stock replays and all 18 measured
TacosGPU generations disagreed at token 45. BitGPU matched the CPU.
For the same GPU and prompt, stock, policy and the opposite attention
kernel always returned the same IDs. The [session CSV](../../../research/prefill/profile/architecture-sessions.csv)
keeps the affected sessions visible for diagnosis. Exclude French from
the common comparison on all adapters. Do not claim equal output
throughput for the divergent run.

The table reports median decode tok/s and paired changes on Python,
JSON, English and the numeric control. Positive duration changes mean
slower requests. The rule beat BitGPU for both decode and duration in
all 84 paired rounds on this common set.

| GPU | Rule | BitGPU | Decode vs BitGPU | Duration vs BitGPU | Decode vs opposite | Duration vs opposite | Faster decode vs opposite |
|---|---:|---:|---:|---:|---:|---:|---:|
| Intel Xe-LPG | 129.13 | 88.62 | +44.21% | -24.35% | +4.99% | -3.72% | 36/36 |
| RTX 5070 Ti Laptop | 499.63 | 406.43 | +23.83% | -14.05% | -1.08% | +0.53% | 21/36 |
| OnePlus · Adreno 840 | 116.91 | 95.23 | +22.51% | -48.61% | -0.49% | +0.32% | 1/12 |

### Divergence at prediction 45

The [score check](../../../research/prefill/profile/architecture-scores.csv)
uses a test-only readback after 45 tokens and a separate 128-token
replay. Check input IDs, the common 44-token prefix and all 151,669
finite logits on both desktop GPUs. Changing KV sharing alone kept
the entire row byte-identical in each of four adapter/profile pairs.

The RTX automatic profile uses four lanes for prefill panels and 16
for decoding projections. At prediction 45 ID 1187 beat ID 822 by
0.0062256. With four projection lanes throughout, 822 beat 1187 by
0.0474205 and the whole response matched the CPU. Both profiles on
Intel chose 822. This isolates a projection configuration sensitivity
on this trace. It does not show general mathematical equivalence or
language quality. The original measurements remain in the main table.

In a separate [four-lane RTX campaign](../../../research/prefill/profile/architecture-rtx4.csv)
repeat all five prompts with the four-lane projection build, unchanged
KV policy and three fresh launches. All 159 responses matched every
native ID. The median over five prompt estimates was 408.89 tok/s for
TacosGPU and 394.53 for BitGPU, with a paired change of +5.94%.
For the four common cases, take the median across prompts of the ratio
of four-lane to initial RTX decode rates minus one. The result is
−17.05%. This last comparison uses separate launches, so it can also
reflect clock and placement variation. Keep the two campaigns separate.

On Intel, sharing won 36/36 timed comparisons with the opposite kernel
on the common set. On the phone it won only 1/12. Its paired decode
change was negative for each of the five phone prompts. On RTX the
relative performance varied by prompt. The proposed lookup table is
experimental. The measurements favor only the Intel entry consistently.

## Validation and limits

The [stage baseline](../../03_validation/CONTEXT.md) passed, including
BDD, Python oracles, ICM, layout, 130 Rust workspace tests (23 ignored),
110 WASI tests (11 ignored), release build and wasm32 check. Formatting,
Clippy, workflow paths, roadmap, module checks, the prior sharing replay,
44 lab tests and seven offline page tests passed. Browser checks of
the architecture worker on Intel and RTX exercised device loss, budget
fallback, abort, offline use, prompt boundaries and restart. Both
desktop adapters replayed the offline PC demo, with 128 and zero
shared positions respectively. The four-lane page also passed on RTX.
Actual phone execution used the USB-served worker. Android standalone
file handling is unverified. The interactive comparison was tested
offline at two widths with all 15 input and metric combinations.

OnePlus thermal sampling gave an internal GPU peak of 74.5 °C,
surface 34.15 °C and battery 33.4 °C. Both Android status fields
remained zero. All 53 pre-request checks passed with a minimum
four-second pause, GPU at most 50 °C, surface below 36 °C and battery
below 37 °C. USB forwarding was removed after the trials. These
short cooled measurements do not establish endurance. One example
per type and a single mobile device do not establish general model
quality or an optimal policy across adapter families. W03 and release
gates remain planned.
