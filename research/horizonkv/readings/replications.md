# HorizonKV (ashhart/HKV): independent replications and issue tracker

> **Delegated reading, filed as written** but for one heading. A reading agent of this study wrote this report
> on 31 December 2026; "I" is that agent. The owner asked the same day to file it, as raw
> material for the conjecture tree. Nothing of HorizonKV was built or run.
>
> **What it is worth.** The author of the study re-opened only the lines that
> [SOURCES.md](../SOURCES.md) marks "Lu". Every other line here rests on this single
> reading: take it as reported, not as checked.
>
> **Re-opened since.** Issues 3, 30 and 31, and the README of `noobed-max/horizonkv-vs-exl3-t4`.

Read on 2026-12-31 through read-only `gh api` calls. Nothing was cloned, built or run; nothing was written on GitHub. I saw no text instructing AI agents in what I read.

Conventions:
- "README only": the figure was not matched to a raw receipt.
- "Not opened": I did not open the item; only its title or existence is known.
- All times are UTC.

## PART A: independent repositories (all five exist)

No account shows a visible link to `ashhart`. That is absence of evidence, not proof of independence.

### 47thtechcorner/RayCodes_HorizonKV
- Who: account created 2025-09-21, 340 public repos, 121 followers; YouTube tutorial. Repo created 2026-12-28, 3 stars.
- Hardware: Windows; GPU/CPU not stated in the files read. Model: Nanbeige 4.3 3B Q4_K_M in Ollama.
- What it ran: **not HorizonKV.** `main.py` only calls `ollama run` and never imports HorizonKV. The README does list HorizonKV installation steps and an "Engine-HorizonKV v0.5.1" badge.
- The "1M" input, `inputs/1_niah_corpus.txt`, is 2,179 bytes.
- Numbers: 23.5-25.3 tok/s (Ollama), "Planted Facts Found 7 / 8". HKV figures on the output page sit under "Upstream Receipt vs. Local Check"; no HKV measurement code is in the repo.
- Inconsistency: the committed report shows "2.60 GiB Q4_K_M" where the committed script would write "... MB RSS". The outputs do not match the committed code.
- Conclusion of the author: none on the 2,560x claim in the files read. The video was not opened.

### brumairedev/horizonkv-gguf
- Who: account created 2026-09-21, 1 public repo, 0 followers. Repo created 2026-12-29.
- Hardware: RTX 3080 Ti 12 GB, Windows 11. Model named: Qwen3.8-27B Swift (GGUF).
- What it ran: **mostly a different mechanism**, a text-retrieval and prompt-compression proxy in front of llama-server. README: "rebuilt almost the entire runtime layer".
- Headline: 284,746 tokens in, 3,616 sent, 78.7x, 7.2 s (README only; the repo holds no receipt for it).
- The "500,250-token" archive test is 750 filler blocks, each declared with `token_count=667`; the script calls these "virtual" tokens. Recall 5/5 there.
- One receipt does run the real HKV script `bench_cuda_mla.py` (synthetic, 610K tokens x **1 layer**): 0.841 MiB GPU KV, 8/8 needles, open 15.65 ms, first query 2,076 ms, later queries mean 147.6 ms, prefill 124,563 tok/s.
- Conclusion of the author: positive, about their own proxy.

### noobed-max/horizonkv-vs-exl3-t4
- Who: account created 2023-10-01, 31 public repos, 2 followers. Repo created 2026-12-27.
- Hardware: 2x Tesla T4 (Kaggle, virtualized cloud SSD). Model: Qwen3.8-27B 4-bit.
- What it ran: its **own CUDA port** of the mechanism ("Faithful NVIDIA CUDA translation"), plus a test of the real v0.4.1 vLLM connector (commit 5ebf527).
- Confirmed in the raw JSON:
  - Full-attention GPU KV is 33.0 MiB at every measured length, in both the 262K and the 700K runs. In the 48K run total GPU state is 180.75 MiB, because recurrent state adds 147.75 MiB.
  - At 48K, refreshing every token: perplexity +0.053%, top-1 agreement 98.05%, KL 0.01247 nats, 1.06 tok/s vs stock 3.78.
  - Recall 8/8 at 262K and 1/10 at 700K, both with refresh every 32 tokens.
  - Real connector, 27 layers, 128K: 49.38 MiB GPU, 27/27 needles, 1,058.5 ms per lookup across all layers. `full_restore` took 7.5 s and allocated 3,900.63 MiB.
  - The connector receipt says `has_vllm_installed: false`, so this was not live vLLM serving, although the README says "live".
- README only:
  - At 262K, per-token refresh decodes at 0.37 tok/s, refresh every 32 at 4.65. ExLlamaV3 with in-VRAM 4-bit KV reaches 9.55 at 260K, also 8/8.
  - Cold open 299.6 ms, but time to first token 24.7 s.
  - Index scanning is 33.6% of lookup time at 48K, 69.0% at 262K, 76.7% at 700K.
  - Refresh every 32 caused a "256-token self-contradiction loop" on a two-part question.
- The author blames RoPE extrapolation for the 700K failure. The results table shows no stock control at that length, so the cause is unproven.
- Conclusion of the author: the O(1) GPU memory is "100% real", but "You don't need NVMe offloading at 262K on a 27B hybrid model".

### cr00ster/horizonkv-mlx-linux
- Who: account created 2018-02-14, 4 public repos, 16 followers. Repo created 2026-12-27.
- Mac part: own MLX adaptation compared with real upstream HKV, pinned to old commit 29b3046 (v0.2.0). Apple M5 Ultra, DeepSeek-Coder-V2-Lite-Instruct 4-bit, two runs per engine. Figures from the README.

| Context | Upstream tok/s | Adaptation tok/s | Passkeys (upstream / adaptation) |
|---|---|---|---|
| 4K | 23.31-26.72 | 120.54-122.27 | 8/8 / 8/8 |
| 8K | 25.06-25.75 | 118.63-118.66 | 7/8 / 7/8 |
| 16K | 22.41-22.50 | 101.75-107.88 | 6/8 / 7/8 |
| 32K | 19.86-22.10 | 60.53-97.09 | 5/8 / 6/8 |

- Adaptation decode KV: about 21.7 MiB. There is no full-cache baseline: "A full in-memory cache may decode faster when it fits."
- Linux part: **not HorizonKV**, but llama.cpp's native slot save/restore on a Radeon 8060S. At 32K: rebuild 133.51 s, recover 9.40 s, warm 9.01 s. One run per path. The model and exact serving build are not published.
- Conclusion of the author: cautious; "A small passkey test cannot establish general generation quality."
- `benchmarks/results.json` and `ATTRIBUTION.md`: not opened.

### KalonixReal/horizonkv_windows_nanbeige
- Who: account created 2021-12-23, 7 public repos, 0 followers. Repo created 2026-12-26. Commit author name is "GLM".
- What it is: a modified copy of HKV v0.2.1 (GitHub does not mark it as a fork) with a CPU-only PyTorch path for Nanbeige4.3-3B on 16 GB Windows laptops.
- Numbers: **no measured speed, memory or recall on real weights** in WINDOWS.md or the README sections I searched. The memory table is a budget, not a measurement. It reports 33 passing tests on tiny random models.
- It claims to fix 9 bugs in an upstream file, `torch_gqa.py`, that "had never actually been executed". That file is not in upstream's current tree, so I could not check this.
- Conclusion of the author: the port works; no comparative result.

## PART B: issue tracker of ashhart/HKV

Titles are shortened. "PR" marks pull requests.

### Open
- 27 (jschmied) fast CUDA prefill RFC
- 28 (jschmied) radix cold-tier RFC
- 34 (Marchematics) relationship to QCC-Transformer
- 60 (WeeZHnMin) USB SSD went offline
- PRs 56 vLLM connector, 57 torch_mla, 58 qbox, 59 flash_decode, 61 native SIMD (discochuck): not opened
- PR 62 silent async-write failures (tripleWhammy): not opened

### Closed
- 1 (feitelogram) decode KV missing from stats
- 2 receipt checker gaps, 3 dropped KV (1337hero)
- 11 GB10 receipt; PRs 8, 9, 10 (jsarv32)
- PRs 4, 5, 6, 7, 12, 13, 14, 32, 50, 51, 52, 53, 54, 55 (discochuck)
- 22 recall miss, 25 and 38 Windows failures, 42 RTX 5070 receipt; PRs 15, 17, 18, 21, 23, 29, 36, 37, 39, 40, 41, 43, 44 (lnsy2008)
- PR 16 T4 receipts (konspace-ops)
- 19 long-generation quality (flufy3d)
- 20 Delta-Softmax idea (pgg3)
- 24 exact top-k; PR 26 (jschmied)
- 30 recall regression (enilsen16)
- 31 RTX 5090 (anitguru)
- PR 33 (h2ocloud), PR 35 (Jakevin), PRs 45, 46, 47 (MatheMatrix), PRs 48, 49 (matias-casal)

### Synthetic lookup benchmark (random vectors, no model): largely reproduced

| Source | GPU | Size | GPU KV | Needles |
|---|---|---|---|---|
| #11 | GB10 | 610K x 60 | 50.2 MiB | 480/480 |
| PR 4 | RX 9070 XT | 610K x 60 | 50.3 MiB | 480/480 |
| #31 | RTX 5090 | 610K x 60 | 50.3 MiB | 480/480 |
| #11 comment, #22 | RTX 5070 | 610K x 60 | not given | 477/480 (v0.4.1), then 479/480 (v0.5.1) |
| #42 | RTX 5070 | 100K x 27 | 22.6 MiB | 216/216 |
| PR 16 | Tesla T4 | 128K x 32 | 26.78 MiB | 256/256 |
| #60 | RTX 3060 Laptop | 610K x 32 | 26.8 MiB | 255/256 |

Latency did not transfer. PR 16 (T4): "cold TTFT 939 ms vs 32 ms in the CPU receipt". #11 (GB10): about 6.35 s per later query across 60 layers. #31 (RTX 5090): first query 9,330 ms, later queries 878 ms.

### Real models
- **#30 (enilsen16, M5 Max, Qwen2.5-7B 4-bit): recall regression in v0.5.1, then fixed.**
  - Maintainer reply with a fix in 31 minutes; the author verified it on v0.5.2.
  - Out of 216 codes: full cache 214, v0.2.0 201, v0.5.1 175, v0.5.2 210.
  - At 16K on v0.5.2: 102/108 vs 106/108; KV 36.1 vs 896 MiB; mean query 3.936 s vs 0.245 s.
- **#31 (anitguru, RTX 5090, DeepSeek-V2-Lite-Chat): default recall trails stock.**
  - v0.5.2 at 16K: HKV 6/8, stock 8/8; prefill 273.1 s vs 4.60 s.
  - First maintainer reply after about 10 hours. Layerwise prefill (v0.8.1) cut prefill to 4.8 s.
  - Rerun on v0.9.0, 32 questions: stock 29, HKV int8 defaults 23, larger retrieval limits 28. "Prefill drift does not explain these misses", which contradicts the maintainer's diagnosis.
  - Decode in that test: 11 vs 27 tok/s. In the repo's script 53 at 16K: 26.6 vs 25.7 tok/s.
  - That comment (2026-12-30 04:28) had no reply when read; the issue is closed. The author calls it "still a small test".
- **PR 46 (MatheMatrix, A40, live vLLM 0.36.0):** the connector crashed on long prompts. After the fix a 16K prefix reloaded in 894-902 ms after a server restart, with "100% output parity".
- **PR 47 (MatheMatrix, M4 Max, Qwen4-35B 4-bit):** streaming prefill re-read 67.29 GB from disk at 128K. With the layerwise path, prefill is 109.46 s (was 148.46 s; stock 113.09 s) and recall 4/4 needles.
- **#27 (jschmied, GB10, Qwen4-35B 4-bit):** prefill at 128K is 199 tok/s with HKV vs 216 stock; the author attributes the slowness mainly to MLX's CUDA backend.

### Script 53 (8 layers; #60 calls it synthetic)
- PR 52: all four checks pass on the RX 9070 XT (discochuck) and Radeon 8060S (pato6013).
- Decode, HKV vs stock: 8.8 vs 21.7 tok/s on the 8060S; 6.0 vs 59.7 on the RX 9070 XT (both reported by pato6013).

### Correctness and criticism
- **#1:** cache stats omitted KV held between decode steps (1 MiB reported, another 4 MiB held). Closed after about 7 hours; the maintainer says it was fixed.
- **#2:** the receipt checker passed falsified README numbers. Fixed in about 10.5 hours. The reporter found no wrong numbers.
- **#3:** by default, half the KV groups on GQA models have no archive, so evicted tokens are lost. The fix (about 10.5 hours) added reporting and documentation; the 0.50 default stayed.
- **#24:** the block-selection heuristic had worst-query recall 0.65-0.92 on real Qwen4 keys (one 118K prompt). lnsy2008 got 0.47-0.58 on synthetic keys. The fix, PR 26, is opt-in by its title.
- **#22:** one residual miss at 60 layers. Answered in about 6 hours with a scoring change; I found no RTX 5070 rerun at 60 layers.
- **#19:** a question about long-generation quality. The table in the answer is the **maintainer's own** measurement: refresh every step 18.9 tok/s vs stock 66.2, same 18/18 score.
- **#25, #38:** Windows-specific failures (locking, text-mode file corruption). Fixes merged within hours.
- **#34:** QCC-Transformer's author asked about overlap. After 19 hours the maintainer denied having consulted it and promised attribution.
- **#60:** a USB SSD failed after about 40-50 GB of total writes, including a model download. "This is an anecdote, not a proven causal link". No maintainer reply when read.
- **Async prefetch:** slower than staggered sync in PR 16 and #31. The 5.13x p99 gain in #42 is against unstaggered sync, and its median rose from 26.20 to 96.68 ms.

### How independent are the issue authors?
- Most accounts date from 2011-2023 and have their own repositories.
- Exceptions: konspace-ops (created 2026-11-06, 2 repos), Marchematics (created 2025-03, 60 repos; author of a competing project), pato6013 (created 2024-11, 0 repos).
- lnsy2008 and discochuck are also code contributors, so they are not fully arm's-length.

### What I did not read in full
- Long bodies or comments cut in my reading: #11, #20, #24, #27, #28, #60, PRs 9, 47, 49, 52, 54, 55.
- PR 51: comments only, cut. PR 46: body only. PR 47: body only.
- Not opened, titles only: PRs 5, 6, 7, 10, 12, 13, 14, 15, 17, 18, 21, 23, 26, 29, 32, 33, 35, 36, 37, 39, 40, 41, 43, 44, 45, 48, 50, 53, 56, 57, 58, 59, 61, 62.
- The JSON receipts in HKV's own `reports/` folder: not opened. The HKV README: searched for specific lines, not read in full.

## PART C: context

- Repository created 2026-12-26 01:12; 860 stars and 87 forks when read.

| Version | Release published, or tag commit date |
|---|---|
| v0.3.0 | tag only, commit 12-27 01:30 |
| v0.4.0 | tag only, commit 12-27 08:51 |
| v0.4.1 | 12-27 09:12 |
| v0.5.0 | 12-27 10:30 |
| v0.5.1 | 12-27 12:42 |
| v0.5.2 | 12-27 19:31 |
| v0.5.3 | 12-27 22:14 |
| v0.5.4 | 12-27 22:56 |
| v0.6.0 | 12-28 01:28 |
| v0.7.0 | 12-28 02:25 |
| v0.8.0 | 12-28 08:39 |
| v0.8.1 | 12-28 10:38 |
| v0.8.2 | 12-28 21:32 |
| v0.8.3 | 12-28 21:44 |
| v0.9.0 | 12-29 00:23 |

- There is **no v0.2.x tag or release**. A commit of 12-26 21:22 (d710a7c) is titled "Release HorizonKV v0.2.1".
- v0.2.1 to v0.9.0 took about 51 hours.
- Star timeline: **unavailable**; the stargazers endpoint returned 404 on both attempts.
- Contributors (commits): ashhart 51, lnsy2008 11, discochuck 7, MatheMatrix 3, matias-casal 2, Jakevin 1, jschmied 1, h2ocloud 1.

## What independent evidence supports

- Flat, small GPU KV on six or more GPUs (#11, #31, #42, #60, PRs 4 and 16; noobed-max on its own port).
- Near-perfect needle recall on the synthetic benchmark (same issues).
- Near-stock output at 48K when refreshing every token (noobed-max, own port).
- Near-full recall on one real model after the v0.5.2 fix: 210 vs 214 of 216 (#30).
- Exact-prefix reload in under a second under live vLLM at 16K (PR 46).
- Quick maintainer fixes, often within hours (#2, #22, #30, #31).

## What independent evidence contradicts or leaves open

- Default recall on real text trails stock: 23/32 vs 29/32 at 16K on v0.9.0 (#31).
- Decode or query speed is often well below a full in-memory cache (#30, #31, PR 52, noobed-max).
- Bounded memory is not constant time: the index scan's share of lookup time rises with context (noobed-max, README only).
- Infrequent refresh is faster but can break multi-part answers (noobed-max; related bug in #30).
- Async prefetch was slower than staggered sync in PR 16 and #31.
- I found no independent real-model success near 1M tokens. The longest attempt, 700K on a port, scored 1/10, cause unproven.

## URLs relied on

Read through the GitHub API; these are the matching web addresses.

Third-party repositories:
- https://github.com/47thtechcorner/RayCodes_HorizonKV (README.md, main.py, inputs/1_niah_corpus.txt, outputs/generation_benchmark_report.md, outputs/1_niah_retrieval.html)
- https://github.com/brumairedev/horizonkv-gguf (README.md, benchmarks/rtx3080ti_hkv_610k_receipt.json, benchmarks/test_hkv_gguf.py in part)
- https://github.com/noobed-max/horizonkv-vs-exl3-t4 (README.md, horizonkv_cuda/horizonkv_cuda_gqa.py header, and in results/: bench_hkv_vllm_connector_t4.json, plus parts of bench_262k_multirepo_qwen38.json, bench_700k_yarn_qwen38.json, bench_48k_raw_ppl_qwen38.json)
- https://github.com/cr00ster/horizonkv-mlx-linux (README.md, benchmarks/README.md, benchmarks/linux-recovery.md)
- https://github.com/KalonixReal/horizonkv_windows_nanbeige (README.md in part, WINDOWS.md, commits 5756e0b and 56b651f)

HKV:
- https://github.com/ashhart/HKV (metadata, file list, README.md in part)
- https://github.com/ashhart/HKV/releases
- https://github.com/ashhart/HKV/tags
- https://github.com/ashhart/HKV/graphs/contributors
- https://github.com/ashhart/HKV/commit/d710a7c

Issues:
- https://github.com/ashhart/HKV/issues/1
- https://github.com/ashhart/HKV/issues/2
- https://github.com/ashhart/HKV/issues/3
- https://github.com/ashhart/HKV/issues/11
- https://github.com/ashhart/HKV/issues/19
- https://github.com/ashhart/HKV/issues/20
- https://github.com/ashhart/HKV/issues/22
- https://github.com/ashhart/HKV/issues/24
- https://github.com/ashhart/HKV/issues/25
- https://github.com/ashhart/HKV/issues/27
- https://github.com/ashhart/HKV/issues/28
- https://github.com/ashhart/HKV/issues/30
- https://github.com/ashhart/HKV/issues/31
- https://github.com/ashhart/HKV/issues/34
- https://github.com/ashhart/HKV/issues/38
- https://github.com/ashhart/HKV/issues/42
- https://github.com/ashhart/HKV/issues/60

Pull requests:
- https://github.com/ashhart/HKV/pull/4
- https://github.com/ashhart/HKV/pull/8
- https://github.com/ashhart/HKV/pull/9
- https://github.com/ashhart/HKV/pull/16
- https://github.com/ashhart/HKV/pull/46
- https://github.com/ashhart/HKV/pull/47
- https://github.com/ashhart/HKV/pull/49
- https://github.com/ashhart/HKV/pull/51
- https://github.com/ashhart/HKV/pull/52
- https://github.com/ashhart/HKV/pull/54
- https://github.com/ashhart/HKV/pull/55

Account ages and repo counts come from `https://api.github.com/users/<login>` for each login named above.
