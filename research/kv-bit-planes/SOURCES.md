# Sources

Read on 1 January 2027. The eight papers were fetched from arXiv and summarised by DeepSeek V4.1
Flash; the figures below were then looked up again in the text of each paper. Nobody here ran their code.

| Paper | What we use from it |
|---|---|
| [TaSQ, 2610.03027](https://arxiv.org/abs/2610.03027) | Weighting the channels of a key by the queries; 1.266 / 1.250 bits per channel for keys / values, scale included, where "1 bit" is the nominal rate |
| [Argus, 2611.10511](https://arxiv.org/abs/2611.10511) | The new name of CALFA-KV since its second version; 56 FP16 anchors per layer and KV head; the authors do not claim a gain at equal total cache memory |
| [WUSH-KV, 2609.38121](https://arxiv.org/abs/2609.38121) | The dense transform of [shaping.py](shaping.py); WikiText-2 perplexity at 2 bits on Qwen3-8B: 10.51 against 13.74 for OSCAR |
| [Transform coding, 2608.14191](https://arxiv.org/abs/2608.14191) | Error of the values weighted by the output matrix; 5.82 times smaller; no CUDA implementation |
| [FOSCAR, 2611.09722](https://arxiv.org/abs/2611.09722) | Folding a scale into the other operand instead of decoding the cache; INT2 on H100, 2.03 times TensorRT-LLM FP8 |
| [BitNest, 2610.02800](https://arxiv.org/abs/2610.02800) | The nearest prior work: a base and a refinement "stored as two independently packed bit planes", 4 bits each, for speculative decoding |
| [RDKV, 2605.08317](https://arxiv.org/abs/2605.08317) | Bits given to each position by the attention it received: the idea our count rejects here |
| [Calibrated canary, 2612.19731](https://arxiv.org/abs/2612.19731) | Checking a compressed cache on the real input, on a 12 GB consumer card |

In these eight texts we found no cache stored in the format of the 1-bit weights and read by their
kernel. Eight papers are not a proof of novelty.

The state of the art handed over by the owner also names GSRQ
([2607.01065](https://arxiv.org/abs/2607.01065)): 33.54 on LongBench at 1 bit in the arXiv version;
the page of the talk gives 32.26.
