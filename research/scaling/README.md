# Larger Bonsai models on desktop and the mobile test plan

**Status on 29 December 2026.** A separate prototype imported three
PTQ1_0 files on an RTX 5070 Ti Laptop. BitGPU performed the hybrid
inference in both WebGPU runs. The TacosGPU contribution was a streaming
Rust/WASM weight importer. The prototype is outside this distribution.
The [standard CLI](../../docs/CLI.md) and [browser worker](../../docs/WEB.md)
generate with Bonsai 1.7B Q1_0. There are no phone measurements here.

## Files and memory

| Model and pinned GGUF revision | File bytes | Planned weights + state, MiB | Largest single binding, bytes | Peak tracked GPU buffers, MiB |
| --- | ---: | ---: | ---: | ---: |
| [Bonsai 2 4B](https://huggingface.co/prism-ml/Ternary-Bonsai-2-4B-gguf/tree/50ebba61be85e5be07e8083db468ace0fc1bac43) | 949,549,920 | 1,165.14 | 158,924,800 | 1,395.44 |
| [Bonsai 2 9B](https://huggingface.co/prism-ml/Ternary-Bonsai-2-9B-gguf/tree/82265ccc78ddaac4700286a35e9badcc32376dd9) | 1,997,486,976 | 2,376.67 | 254,279,680 | 2,623.04 |
| [Bonsai 2.5 27B](https://huggingface.co/prism-ml/Ternary-Bonsai-2.5-27B-GGUF/tree/28a7093cc25bc151cc2b284c5570f12ce343fdcf) | 5,993,834,848 | 7,120.47 | 317,849,600 | 7,592.82 |

Compare the file with the [SHA-256 list](models.sha256) before loading.
At 512 slots the plan includes expanded weights, F32 attention cache and
recurrent state. The peak tracks explicit WebGPU buffers in the importer
run, including temporary buffers. Driver, browser, CPU and OS memory are
outside this counter. For 27B, even the tracked allocations alone reach
7.41 GiB. The file size cannot establish whether a phone can run it.

## Desktop controls

Linux x86-64, Chrome 159.0.8154.112, NVIDIA Blackwell. The two WebGPU
paths use [BitGPU fb2d6c0](https://github.com/stfurkan/bitgpu/tree/fb2d6c00a9a6800a1d92722b87af03007c59ab10),
INT8 activations and F32 KV. The native control uses the
[PrismML llama.cpp CUDA build](https://github.com/PrismML-Eng/llama.cpp/releases/tag/prism-b12397-30256a2).
The numerical input has 128 prepared IDs. All runs produced the same
128 IDs for a given model. Each engine ran three warm-ups and five timed
requests with the model loaded, context 512. Decode covers the 127
intervals between the first and last tokens.

| Model | BitGPU with experimental importer, TTFT ms | Same path, tok/s | Stock BitGPU, tok/s | Prism CUDA, tok/s |
| --- | ---: | ---: | ---: | ---: |
| 4B | 137.60 | 227.84 | 199.40 | 356.33 |
| 9B | 251.20 | 114.96 | 126.87 | 224.32 |
| 27B | 884.60 | 43.73 | 41.64 | 70.34 |

To reproduce the table from [timings.csv](timings.csv), keep `phase=timed`,
group by `size` and `backend`, then take the median of each column.
`TacosGPU-load+BitGPU` identifies the experimental importer. The two
loaders ran in separate sessions. Import happens before timing, so the
rate differences cannot be attributed to the loader. The 9B run was
slower with the experimental import path. Native server streaming and
browser callbacks also have different timing boundaries.

## Conversation and task checks

Per model, the two loaders agreed on all output IDs and stop reasons for
56 requests. Those include eight repeats of the speed case, eight dialogue
requests and 40 scored cases. Comparing WebGPU with CUDA instead, the
outputs differed on 4, 3 and 2 requests for 4B, 9B and 27B respectively.

Each of four [OpenAssistant validation conversations](https://huggingface.co/datasets/OpenAssistant/oasst1/tree/fdf72ae0827c1cda404aff25b6603abec9e3399b)
supplied a first turn and a follow-up with the recorded history replayed.
The replies reached the 128-token cap in 6/8, 7/8 and 6/8 requests
respectively. This measures completion behavior. Dialogue quality and
reuse of live session state remain unscored.

| WebGPU model | [ARC-Challenge](https://huggingface.co/datasets/allenai/ai2_arc/tree/210d026faf9955653af8916fad021475a3f00453) | Ordering | Recall | Direct arithmetic |
| --- | ---: | ---: | ---: | ---: |
| 4B | 15/16 | 5/8 | 8/8 | 0/8 |
| 9B | 15/16 | 7/8 | 8/8 | 0/8 |
| 27B | 15/16 | 6/8 | 8/8 | 0/8 |

The first 16 ARC validation questions with choices A–D and one of
those four labels as the answer used a 12-token
limit. Three sets of eight short French tasks used 24 tokens each.
Inputs were prepared offline with the model's chat template and tokenizer.
The WebGPU worker had 512 slots. The CUDA server for this separate
quality replay had 1,024 slots, with every input and quota fitting in
512. The dedicated timing runs above used 512 on both sides.

Truncation and invalid format count as failures. A follow-up used the same
eight arithmetic cases with a 384-token allowance. Direct answers still
scored 0/8 on each model. Asking for intermediate operations and a single
final `RESULTAT=` line yielded 8/8 on each. This follow-up was designed
after inspecting the failures. Keep it separate from the initial scores
and repeat on unseen cases before drawing quality conclusions.

## Mobile sequence

1. **4B, then 9B.** On the OnePlus, check free shared memory, browser
   binding and buffer limits, the tokenizer and the chat template.
   Admit one model at a time. Include upload copies, workspace and a
   reserve for Android. Record refusal before allocation if the plan
   exceeds the available budget. Start at 512 slots and 128 tokens or EOS.
2. **27B.** Check the largest binding independently of total memory.
   If a resident run fits, verify the first token, a full answer and a
   follow-up. Evaluate layer offloading separately, including transfer
   time, peak shared memory and inter-token latency.
3. **MoE after V1.** Choose an actual routed model. Record active and
   total parameters, expert choices and top-k. Compare resident experts
   with CPU/GPU placement and a bounded storage-backed expert cache.
   Report hit rate, bytes moved, stalls, p95 latency and routing fidelity.

The [mobile backlog](../../TODO.md#mobile-scaling-experiments) also
defines the held-out conversation and reasoning evaluation. The 2B
H01 gate requires independent attention, convolution and recurrent-state
checks in TacosGPU. It remains open. See the [study protocol](../../icm/runs/s6-roadmap-update/02-implementation.md)
for provenance and limits of the archived evidence.
