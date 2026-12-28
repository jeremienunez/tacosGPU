# Adaptive attention · desktop verification, 2026-12-28

The worker at `c2bb12b` starts from `90ec084`. The unmodified control
and always-shared builds match their previous worker trees byte for
byte. [Boundary tests](../../../research/prefill/tests/switch.mjs) at
`3d810da` are outside timing. [Statistical checks and one-worker
control](../../../research/prefill/profile/selection.mjs) at `461c521`
and the optional demo at `f26a6d6` complete the experiment.

Linux x86-64, Rust 1.100.1, Node 24.15.0, Chrome 159.0.8154.112,
Playwright, Xvfb, [Vulkan settings](../s5-resident-decode/03-validation.md)
on Intel Xe-LPG and NVIDIA Blackwell (RTX 5070 Ti Laptop). The
[commands](../../../research/prefill/ADAPTIVE.fr.md) require the
[verified local model](../../../docs/MODEL.md). No clocks were locked.
No phone measurements, endurance or release claim.

## Selection and fidelity

- 384 input IDs and 128 requested outputs score visible lengths 384
  through 511 inclusive. The Intel build counted 31 paired steps. The
  separate encoder probe observed 868 dispatches of the 8 × 16 grid
  (31 × 28). The case ending at 480 saw none, the one ending at 481 saw
  28. With input length 478 and quota nine, six steps changed pipeline
  inside the eight-ID batch, producing 168 paired dispatches. A short
  request after the 511 + 1 case returned to zero.
- NVIDIA retained the original graph without an extra pipeline, with
  zero paired steps. The full final row of 151,669 logits matched the
  control byte for byte in all ten boundary and restart cases per GPU.
  The two 128-output cases also matched native SHA-256 digests.
- The [existing 13-case score audit](../s6-attention-profile/03-validation.md)
  produced unchanged JSON on both adapters with the extracted test hook.
  This confirms the hook change on previous paths. The actual switch
  is checked by the separate boundary test above.
- The first model-free test correctly rejected the then unknown
  `SHARE_KV=auto` flag. The final plan tests check unknown and software
  adapters, F32, invalid combinations, budgets and an optional pipeline
  rejection. The injected rejection is synthetic.

## Three resident workers

Each row aggregates three fresh browser launches with rotating model
load order and turn order. Each worker executed one initial call, three
warm-ups and five measured calls in each launch. Each request started
at position zero with a fresh prefix, INT8 activations, F32 KV, 512
slots, greedy quota 128. All 324 requests matched the [native output
digests](../../../web/gpu/tests/workload.mjs) and the limit stop,
17 readbacks and the unchanged 360,846,312-byte GPU buffer plan per
worker. The graph submitted 50,064 dispatches for 128 inputs and
55,472 for 384, independent of policy. The tab was offline during
generation. Loading and preparation are outside the request timer.

Latency and throughput are medians of session medians. Each percentage
is computed within a session relative to its own original control,
then aggregated by the median of those percentages. A negative time
delta is faster. Decode uses the 127 first-to-last arrival intervals.
See [individual session statistics](../../../research/prefill/profile/selection.csv)
for order, setup and dispersion.

| GPU | Input | Path | TTFT ms | Decode tok/s | Request ms | Time delta | Faster sessions |
|---|---:|---|---:|---:|---:|---:|---:|
| intel | 128 | control | 272.3 | 122.66 | 1307.9 | — | — |
| intel | 128 | shared | 271.7 | 130.04 | 1248.9 | -3.13% | 2/3 |
| intel | 128 | adaptive | 270.9 | 125.74 | 1282.2 | -2.00% | 2/3 |
| intel | 384 | control | 912.0 | 101.60 | 2162.3 | — | — |
| intel | 384 | shared | 914.3 | 109.72 | 2075.1 | -4.42% | 2/3 |
| intel | 384 | adaptive | 910.9 | 104.22 | 2129.5 | -1.52% | 2/3 |
| nvidia | 128 | control | 54.7 | 528.29 | 294.9 | — | — |
| nvidia | 128 | shared | 54.7 | 530.49 | 293.4 | -0.51% | 2/3 |
| nvidia | 128 | adaptive | 54.1 | 532.72 | 294.3 | -0.67% | 2/3 |
| nvidia | 384 | control | 174.2 | 519.85 | 418.8 | — | — |
| nvidia | 384 | shared | 173.7 | 512.30 | 421.5 | +0.64% | 1/3 |
| nvidia | 384 | adaptive | 175.8 | 509.22 | 426.2 | +0.61% | 0/3 |

For 384 input tokens on Intel, the adaptive time deltas were +4.28%,
−1.52% and −5.77%. The additional module and pipeline took 4.8–5.9 ms
across all six Intel launches (median 5.35 ms). That interval is
already inside model loading. It measures worker wall time and
can include driver caching. The explicit buffer plan excludes driver
and pipeline memory. On RTX at both lengths and on Intel at 128 inputs, the adaptive
worker uses original attention throughout, yet times vary between workers.
Treat the observed differences as sensitive to placement and clocks.

## Single-resident control

The [test-only override](../../../research/prefill/profile/same-worker.mjs)
rotated the three policies in one worker on Intel, with 384 input
tokens in three new sessions. It used the same buffers and pipeline
objects for all strategies. All 81 outputs matched the native
digest. The override itself is outside the clock. Each execution
still evaluates a policy branch in the graph recorder. Compare
within this experiment only. [Session data](../../../research/prefill/profile/one-worker.csv).

| Path | Decode tok/s | Request ms | Time change by session | Median time change |
|---|---:|---:|---|---:|
| control | 101.84 | 2163.9 | — | — |
| shared | 110.15 | 2069.4 | -3.73%, -4.23%, -4.37% | -4.23% |
| adaptive | 103.88 | 2145.6 | -0.81%, -0.91%, -0.71% | -0.81% |

The single-resident run was added after observing variation between
workers for short prompts that never needed shared KV. In that control
the 481-position switch beat the original by 0.71% to 0.91% in each
long-input session. Always sharing was faster in all three sessions,
saving 3.73% to 4.37%. The synthetic kernel crossover does not give
the best switch point for this full request. These measurements do
not determine where switching becomes beneficial for shorter inputs.

## Local verification and limitations

The [stage baseline](../../03_validation/CONTEXT.md) passed, including
130 Rust workspace tests (23 ignored), 110 WASI tests (11 ignored),
the oracle and release/target checks. Formatting, both Clippy modes,
workflow paths, roadmap, module, example and standalone tests passed.
Sixteen model-free plan, profile, selector and analysis tests passed,
including a synthetic optional pipeline failure and rejection of
incomplete rotations. The existing lab browser test
on the adaptive build passed on both devices, including device loss,
abort, budget fallback, offline generation and restart.

The offline demo at `f26a6d6` reproduced the 384 + 128 digest and
exported 31 paired steps on Intel and zero on RTX. JSON/CSV, abort
and restart passed on both. The standard file passed the headless
WASM test. The additional preset is excluded from a regular build,
whose worker is unchanged. The minifier renamed private page symbols,
so the standard HTML file itself is not byte-identical. Two builds of
the demo using the same inputs and revision produced the same SHA-256
`97f9595954ae64cb04a51c91d9078370f42d57769e109d66d35911ee25062810`.

These are local results with two numeric traces. There is no new W03
or release claim. A native trace can itself contain an error, such as
the previously observed omission of 198. No threshold is enabled in
the standard worker or default lab. The selection only targets the
measured adapter family when explicitly requested.
