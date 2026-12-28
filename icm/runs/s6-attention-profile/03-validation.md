# Attention diagnostics on two GPUs · 2026-12-28

The [#50 merge](https://github.com/jeremienunez/tacosGPU/pull/50)
at `4e6a6a6` passed [core CI](https://github.com/jeremienunez/tacosGPU/actions/runs/52257294366)
and [roadmap checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52257294320).
This experiment runs locally on top of it. Primary code `a2a16f1`,
additional boundary sweep `dc31166`. Linux x86-64, Rust 1.100.1, Node
24.15.0, Chrome 159.0.8154.112, Playwright, Xvfb. Both hardware adapters
used the [desktop launch configuration](../s5-resident-decode/03-validation.md)
and exposed `timestamp-query`. The host denied access to i915 performance
events. No security setting was changed. The profile measures elapsed
GPU time and varies the group geometry. There is no direct occupancy,
register pressure or physical bandwidth measurement.

## Scores before timing

Run the [native example and browser check](../../../research/prefill/profile/README.md)
with the pinned GGUF. The ordered CPU output had SHA-256
`29e85ffa0e6a4466cea1f3ac75402d4099b1e06c62ec13d75231234c6c16849a`.
The [public inputs](../../../fixtures/bonsai-1.7b/prompts.json) include
13 plain cases and 232 input IDs in all, including French, code, emoji
and literal markers. Special-token mode is excluded. Each worker matched
the exact CPU input IDs. Each of the 182 rows contained 151,669 finite
scores. Every first choice matched the native winner. The six INT8 paths
produced byte-identical rows within each adapter, including shared KV,
fusion and the combination from #50. No cross-adapter identity required.

| GPU | Path | Mean KL in nats | Worst absolute logit difference |
|---|---|---:|---:|
| Intel | GPU F32 | 2.09e-12 | 1.93e-5 |
| Intel | INT8 | 0.000215 | 0.19746 |
| RTX | GPU F32 | 1.23e-12 | 1.43e-5 |
| RTX | INT8 | 0.000355 | 0.18771 |

The closest top-two CPU margin was 0.03911 on the whitespace case.
The probe checks one prediction per fixture. It does not establish
NFR-02 on a broad corpus. The instrumentation only exists on the
temporary loopback server and was absent from the timing runs.

## Isolating the first pass

Use [the profiling procedure](../../../research/prefill/profile/README.md).
The full sweep used 14 lengths, five kernels, five warm-up rounds and 30
measured batches per cell in three fresh sessions per device (12,600
measured batches). The metric is elapsed pass time divided by repetitions
and includes dependencies on repeated writes to the same output. Use
the median of three session medians. A zero MAD can reflect coarse
timestamps. The cache and query are synthetic, fixed and warm. No
projection or second-pass time is included.

| GPU | Visible | Original µs | Scratch µs | Recycle µs | Twin µs | Shared µs |
|---|---:|---:|---:|---:|---:|---:|
| Intel | 15 | 4.736 | 4.736 | 4.736 | 4.992 | 9.600 |
| Intel | 128 | 11.520 | 11.392 | 11.392 | 12.160 | 17.152 |
| Intel | 256 | 21.760 | 21.760 | 21.760 | 23.552 | 23.040 |
| Intel | 384 | 30.976 | 30.976 | 30.720 | 33.280 | 35.328 |
| Intel | 480 | 39.424 | 39.424 | 39.424 | 41.984 | 40.448 |
| Intel | 511 | 69.632 | 70.144 | 70.656 | 66.560 | 55.808 |
| RTX | 15 | 3.920 | 3.776 | 3.776 | 4.240 | 4.544 |
| RTX | 128 | 4.224 | 4.224 | 4.224 | 4.608 | 4.864 |
| RTX | 256 | 4.416 | 4.416 | 4.416 | 4.864 | 4.992 |
| RTX | 384 | 5.056 | 5.056 | 5.056 | 5.504 | 5.376 |
| RTX | 480 | 5.696 | 5.632 | 5.568 | 5.568 | 5.440 |
| RTX | 511 | 6.080 | 6.048 | 6.016 | 5.760 | 5.824 |

Removing one barrier while keeping the same storage layout
(`recycle` versus `scratch`) changes the Intel median by at most
1% across these 14 lengths. Grouping two independent heads in one
256-thread workgroup (`twin`) costs 6.74% at 128 positions compared to
`recycle`. Going from 16 to 8 groups with two heads and common reads
(`shared` versus `original`) costs 48.89% at 128. Group geometry alone
does not reproduce the whole difference. The shared path also changes
the total lane count and work per lane. These measurements do not
isolate the contribution of memory traffic from register usage.

### Follow-up on the 16th stripe

The sharp change near the limit motivated a second sweep. Three
additional Intel sessions used 12 lengths (5,400 measured batches).
The same decision held in all three sessions at 480, 481 and 512.

| Positions | Stripes | Original µs | Shared µs | Change in first-pass time |
|---:|---:|---:|---:|---:|
| 479 | 15 | 39.936 | 39.936 | 0.00% |
| 480 | 15 | 39.424 | 40.448 | +2.60% |
| 481 | 16 | 47.616 | 42.496 | −10.75% |
| 496 | 16 | 52.736 | 45.568 | −13.59% |
| 511 | 16 | 69.632 | 56.064 | −19.49% |
| 512 | 16 | 70.144 | 55.808 | −20.44% |

The shared path is faster at 481, with a one-position final stripe,
and at 512, with a full final stripe. A partial tail alone cannot explain
this observation. It is an empirical transition for one adapter, driver
and synthetic workload. It is not a portable threshold. The 512-position
probe has no following token. The longest prefix in the real run is 511.

Before measurement, each shader was checked against the independent
F64 calculation, including poisoned invisible slots. All results were
below 1e-5 absolute error. Worst errors were 4.35e-7 on Intel and
4.40e-7 on NVIDIA. The primary sweep covered 21 numerical check lengths
on each GPU. The additional sweep extended Intel coverage to 29.
See [kernel medians](../../../research/prefill/profile/timings.csv).

## Matched full requests

One fresh browser session per adapter and input length. Four worker
instances used the same pinned Bonsai Q1_0 file, INT8 activations,
F32 KV cache and 512 slots. Engines rotated through all four slots.
Each worker ran one first call, three warm-ups and five timed calls.
All 144 requests reached the 128-token limit and reproduced the
[native digests](../../../web/gpu/tests/workload.mjs). No additional
file fetch was observed during offline generation. Decode uses 127
arrival intervals. MAD is median absolute deviation. The delta compares
the median rate to the original within the same session.

| GPU | Input | Path | TTFT ms | Decode tok/s ± MAD | Delta | Total ms |
|---|---:|---|---:|---:|---:|---:|
| Intel | 128 | control | 267.2 | 130.69 ± 0.05 | +0.00% | 1238.8 |
| Intel | 128 | scratch | 271.0 | 123.78 ± 0.22 | -5.28% | 1296.8 |
| Intel | 128 | recycle | 271.5 | 122.58 ± 0.09 | -6.21% | 1308.1 |
| Intel | 128 | shared | 271.0 | 128.40 ± 0.35 | -1.75% | 1259.4 |
| Intel | 384 | control | 898.9 | 106.45 ± 0.28 | +0.00% | 2091.3 |
| Intel | 384 | scratch | 914.2 | 100.71 ± 0.12 | -5.39% | 2178.3 |
| Intel | 384 | recycle | 919.1 | 101.64 ± 0.09 | -4.51% | 2168.6 |
| Intel | 384 | shared | 914.9 | 108.68 ± 0.05 | +2.10% | 2083.5 |
| RTX | 128 | control | 53.8 | 539.28 ± 3.23 | +0.00% | 291.7 |
| RTX | 128 | scratch | 52.9 | 539.51 ± 1.15 | +0.04% | 288.3 |
| RTX | 128 | recycle | 54.8 | 541.12 ± 1.62 | +0.34% | 289.8 |
| RTX | 128 | shared | 55.8 | 525.66 ± 9.53 | -2.52% | 293.9 |
| RTX | 384 | control | 175.6 | 517.31 ± 2.72 | +0.00% | 419.2 |
| RTX | 384 | scratch | 173.3 | 515.42 ± 4.86 | -0.37% | 424.0 |
| RTX | 384 | recycle | 174.4 | 509.02 ± 4.65 | -1.60% | 423.9 |
| RTX | 384 | shared | 175.0 | 515.63 ± 1.88 | -0.32% | 420.5 |

At 128 input tokens, removing a barrier compared with the unmodified
TacosGPU lab gave −6.21% decode on Intel and +0.34% on RTX. The
scratch-only control already lost 5.28% on Intel. The observed loss
there cannot be assigned to barrier removal alone. At 384 input
tokens the shared path won on Intel in all five calls by decode rate.
The median changed from 106.45 to 108.68 tok/s and the complete request
from 2091.3 to 2083.5 ms. On RTX the same change gave −0.32% decode.
These are short tests in one session per device and input, with
uncontrolled device clocks. The kernel result does not justify a default
switch. No model speed claim follows from the synthetic tests alone.

The 384-token input ends partway through a number. The pinned tokenizer
matched all 384 fixture IDs, SHA-256
`4bb61fd395a3a39d4dc31dbd33b706bfc3584120bcdbd78c077dd9d78abf80cb`
over decimal IDs separated by one space. Native greedy generation with
one thread and 512 slots reached the 128-token limit. The digest was
`783bd63e80a6058809cbc7015e85703efd92c9c297ae907decc825ab30b2b831`.
The native continuation skipped 198. Reproducing it checks equivalence
on this example, not numerical reasoning. See [the reproduction instructions](../../../research/prefill/profile/README.md#refaire-la-trace-longue-sur-cpu).

## Local regression checks

The [stage baseline](../../03_validation/CONTEXT.md) passed, including
130 Rust workspace tests (23 ignored) and 110 WASI tests (11 ignored).
The new example passed its explicit parser test. Clippy under the default
and tiny tables, formatting, workflow paths, the registry, independent
oracle, GPU and worker modules, layout, ICM, roadmap and offline package
tests passed. The sync option test initially found a missing rejection.
All ten plan and profile tests now pass. The original lab output matched
the prior control directory byte for byte. `PREFILL_LAB=1 LONG=1` with
`web/gpu/tests/generation.mjs artifacts/recycle` passed on both physical
GPUs, including real output replay, device loss, budget fallback, cancel
and restart. No ARM run, energy estimate or endurance result is included.

[Generation medians](../../../research/prefill/profile/generation.csv)
and [score metrics](../../../research/prefill/profile/quality.csv)
contain the compact evidence. The score table stores only F32 and the
original INT8 control because the other INT8 rows matched exactly.
The new tests were added to CI but only local results are claimed for
this branch. OnePlus and the standard inference path were not modified.
