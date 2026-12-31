# What has run on real devices

Evidence reviewed on 30 December 2026. The supported model for generation
in the [CLI](CLI.md) and [browser](WEB.md) is the pinned
[Bonsai 1.7B Q1_0](MODEL.md). The [larger models](../research/scaling/README.md)
have a separate desktop experiment. A working run on one device does
not certify a hardware family.

## OnePlus 15

The test phone was a OnePlus CPH2747, SM8850, Android 17, with
11,683,991,552 bytes of reported RAM. Chrome 159.0.8154.112 used the
Qualcomm Adreno 840v2 for hardware WebGPU. The native process could
run under a 4,000,000,000-byte address-space limit. Android, Chrome and
the GPU still had access to a larger physical device.

### Shared control

The [S0 reference](../research/baseline/README.md) combines the native
and WASM runs below with the earlier 15-ID Adreno campaigns. All paths
returned the same 128 IDs at context 512. The 128- and 384-input KV
study below is a separate experiment. Differences in activation
precision and scheduling rule out a controlled CPU/GPU speedup claim.

### CPU generation

The public number list uses 15 input tokens, 512 slots and a limit of
128 new tokens. Both paths reproduced the reference IDs. The model
skipped 58 in the list. Exact replay alone cannot establish answer quality.

| Path | Median first token | Median decode | What the sample covers |
| --- | ---: | ---: | --- |
| [Native ARM64](../icm/runs/s3-arm-default/03-validation.md) | 4,040.42 ms | 2.656 tok/s | Five timed processes, NEON panel projections, four threads on cores 4–7 |
| [Chrome WASM SIMD](../icm/runs/s4-mobile-generation/03-validation.md) | 7,422.70 ms | 1.317 tok/s | Five timed calls in one loaded worker, browser scheduling |

The native peak RSS median was 375,832,576 bytes. The linear memory of the
browser module, capped at 512 MiB in that build, is a different quantity. Startup, thread count and
worker messaging differ. These figures cannot isolate the cost of WASM.
[Buffer admission](../icm/runs/s3-session-memory/03-validation.md)
also covered 512 and 2,048 slots, cancellation and repeated sessions.

### WebGPU generation

With 15 input IDs, the [paired Adreno trials](../icm/runs/s6-adreno/03-validation.md)
measured 78.79 versus 99.58 tok/s for the generic profile and BitGPU.
In the four-lane campaign the medians were 127.24 versus 98.34 tok/s.

The [fixed KV sharing trial](../icm/runs/s6-permanent-kv/03-validation.md)
used three workers in alternating order. Each processed the same input
sequence and generated 128 matching IDs with greedy decoding, INT8
activations, F32 KV and 512 slots. BitGPU received prepared IDs.
TacosGPU included tokenization. These inputs differ from the CPU list.

| Input tokens | Control, tok/s | Shared KV, tok/s | BitGPU, tok/s | First token, shared / BitGPU |
| ---: | ---: | ---: | ---: | ---: |
| 128 | 118.04 | 118.72 | 93.41 | 407.8 / 1,343.2 ms |
| 384 | 103.93 | 105.60 | 81.93 | 1,217.0 / 4,129.8 ms |

Each cell is a median of six timed rounds in one session. Both TacosGPU lab
workers used four projection lanes. The [request log](../research/prefill/profile/sharing-requests.csv)
includes warm-ups. A later [multi-prompt trial](../icm/runs/s6-architecture-policy/03-validation.md)
did not reproduce a consistent benefit from sharing on this phone.
The four-lane build and fixed sharing are experimental.

A prior trial stopped after a GPU sensor reading of 98.8 °C. In the
completed session, peaks were 81.1 °C on that sensor, 36.18 °C at the
surface and 35.6 °C for the battery. The workers ran in the same session.
These readings cannot be assigned to one engine. The 360,846,312 explicit
GPU buffer bytes per TacosGPU worker exclude driver allocations.
[Protocol and exclusions](../icm/runs/s6-permanent-kv/03-validation.md#thermal-protocol-and-exclusions)

### Hybrid lab, external inference

The [hybrid lab](../research/hybrid/ONEPLUS.md) loads Ternary Bonsai 2
files with the TacosGPU importer. **BitGPU computes the tokens.** With
128 prepared input IDs, 128 generated IDs and 512 slots, every call
returned the desktop reference IDs.

| Model | Median decode | Median first token | Peak GPU sensor |
| --- | ---: | ---: | ---: |
| 4B | 39.10 tok/s | 6,507.4 ms | 105.0 °C |
| 9B | 17.66 tok/s | 11,913.8 ms | 102.7 °C |

Each cell is a median of five timed calls in one session on 30
December 2026, phone charging above 80%. The harness waited for the
phone to cool before each call and did not stop on a temperature.
Android reported thermal status 0 throughout. A 4B session the day
before, at 4% battery, gave 30.69 tok/s. These figures say nothing
about a TacosGPU hybrid engine, conversation quality or endurance.

## Desktop browsers

- **Linux x86-64, Chrome 159, NVIDIA RTX 5070 Ti Laptop and Intel Xe-LPG.**
  The [resident worker](../icm/runs/s5-resident-decode/03-validation.md)
  ran full requests on hardware. [Offline HTML](../icm/runs/s5-standalone-html/03-validation.md)
  covered local opening, cancellation and CPU restart on desktop.
- **Architecture experiment.** On Intel the [family rule](../icm/runs/s6-architecture-policy/03-validation.md)
  improved paired decode by 4.99% over the opposite KV setting on four
  matching traces. The same comparison on Adreno gave −0.49%. On RTX
  the original French response diverged at token 45.
- **Ordered RTX projections.** The [opt-in fix](../research/prefill/RTX.fr.md)
  matched the native response in 210/210 replays of five prompts.
  Median paired decode changed by +20.36% against BitGPU across five
  prompts and +0.17% against the previous build across four matching
  outputs in separate workers. First-token latency regressed against
  BitGPU on JSON. Repeat on unseen inputs and other drivers before
  considering a default change. [Measurements](../icm/runs/s6-rtx-projections/03-validation.md)

## Remaining evidence

| Question | What would settle it |
| --- | --- |
| Physical ARM memory and quality (A01) | Run the pinned CLI on a real 4 GB ARM64 device. Keep IDs, stop, answer quality, memory and timings at 512 slots and up to 128 tokens or EOS. |
| CPU comparison (A02) | Repeat scalar, NEON and compatible llama.cpp on one device at 1, 2 and 4 threads. Match prompts, precision and quality. |
| Browser coverage (W01–W05) | Exercise the offline file, cancellation and restart on Android. Include a constrained adapter, loss and recovery, then compare sustained runs against BitGPU. |
| Endurance (G4) | Complete separate 30-minute ARM and browser runs. The [interrupted native trial](../icm/runs/s2-endurance/03-validation.md) stopped after 391 seconds. |
| Device coverage | Collect the remaining [target metadata](PO.md#8-protocole-de-benchmarks), including a modest Android device, a 4 GB ARM board or equivalent, and Safari on a real iPhone when available. |

The [backlog](../TODO.md) keeps these checks open. No energy-per-token
measurement follows from clock rates, thread counts or temperatures.
