# HorizonKV: audit of the evidence

> **Delegated reading, filed as written** but for one sentence about an earlier message. A reading agent of this study wrote this report
> on 31 December 2026; "I" is that agent. The owner asked the same day to file it, as raw
> material for the conjecture tree. Nothing of HorizonKV was built or run.
>
> **What it is worth.** The author of the study re-opened only the lines that
> [SOURCES.md](../SOURCES.md) marks "Lu". Every other line here rests on this single
> reading: take it as reported, not as checked.
>
> **Re-opened since.** The count of seven-digit numbers of section 2.2, with the same
> result, and the settings of the arms of the three v090 receipts:
> [digit_recall.py](../digit_recall.py), [digit_recall.csv](../digit_recall.csv).

Clone at commit 9e08461fee4a88f48292170f832b155ad542dc96. Static reading only: nothing from the clone was built, imported or run. JSON receipts were parsed with small `python3 -I` scripts kept outside the clone. No text addressed to an AI was seen in the parts read.

**Labels**
- [A] value read in a receipt JSON
- [B] value read only in README / TECHNICAL_REPORT prose or tables; the receipt field was not opened
- [calc] arithmetic done for this audit

**Short names** (`R/` = `reports/`)
- v060 = `R/v060_certified_eps_wht_dense_code_qwen25_7b_16k.json`
- v070 = `R/v070_frontier_multimodel_receipt.json`
- v080 = `R/v080_fused_flash_mbox_receipt.json`
- v090-qwen25, v090-deepseek, v090-qwen4 = `R/v090_ruler_longbench_v2_{qwen25_7b,deepseek_v2_lite,qwen4_35b}.json`
- LG = `R/phase12_v051_qwen4_long_gen_io_receipt.json`
- P9 = `R/phase9_groundbreaking_receipt.json`

**Terms**
- `ri`: refresh interval, the number of decode steps between two retrievals from the cold store
- drop: unretrieved cold blocks are ignored
- res: a per-block value summary (moment residual) stands in for unretrieved blocks

## 1. What a receipt is, and what is verified

A receipt is JSON output of a benchmark script in `scripts/`. Fields vary by version. Recent ones carry git SHA, 16-hex source hashes, platform, Python version, configuration and sample counts.

Gaps in provenance [A]:
- The v090 receipts have no timestamp, machine name or seed field.
- `R/phase8_nvme_l4_500_receipt.json` has only model, context, probe count, mode and results.
- P9 records `git_sha: "unknown"` (`.provenance_offload_sim`, `.provenance_qwen4_kl`).

**Can it be told apart from hand-written JSON?** No. No signature or attestation was found. A grep of `scripts/verify_receipts.py` for `git_sha`, `source_hashes` and `fingerprint` returned nothing. For some receipts it checks that a provenance block or its keys are present.

Hashes compared by hand:
- v080: six recorded hashes match the current files (`scripts/57_…py`, `flash_decode.py`, `engine.py`, `gqa_cache.py`, `mla.py`, `wht_quant.py`). `l4_archive.py` does not match HEAD (recorded `6baf9d7bf2de4774`, current `cdb5cc468a8ab3a6`). `torch_mla.py` was not compared.
- v090: all three cite commit 847dcc0 (line 4 of each file), which does not contain `scripts/58_bench_ruler_longbench_v2.py`.
- v090-qwen4 records script hash `f96c1472b68ccb34` (`:21`), which matches the release commit a27ebae.
- v090-qwen25 and v090-deepseek record `75115e6d0248482c` (`:21`), which matches neither a27ebae nor HEAD. Two of the three receipts therefore come from a script version not found in the commits checked.

**What `scripts/verify_receipts.py` does**
- README cells equal JSON values: "exact normalized string equality against values derived directly from `reports/*.json`" (`:10-11`). It expects 24 tables (`:48`).
- Re-grades saved predictions: v090 RULER and LongBench answers (`:226-292`), needle probes (`:182-205`), LG texts (`:1995-2035`, using script 54's graders, loaded near `:1960-1970`).
- Checks a few directions, for example that the residual lowers KL in three chosen comparisons (`:2060-2075`).
- KL, top-1 and perplexity cannot be recomputed, because v060, v070 and v080 store only aggregates.
- No recomputation of latency percentiles was found. LG stores summaries only (`:47-53`).

**CI** runs `python -O scripts/verify_receipts.py` (`.github/workflows/ci.yml:32`). It runs no benchmark.

## 2. Quality versus compression

**Limits that apply to every number below**
- "Stock" is full KV on models whose weights are already 4-bit.
- HorizonKV arms read a small retrieved subset of cold blocks. v060: 16 of 991 blocks, 1.61% (`.cold_fetch_pct`).
- **No receipt examined measures full attention over a quantized KV.** The pure loss from int8 or 4-bit storage is not found. The nearest signal is int8 against WHT-4 against WHT-3 at equal retrieval.
- v080 replays fixed continuation tokens and compares logits step by step (`scripts/57_bench_v080_fused_flash_mbox.py:185-260`). KL is KL(full KV || arm) (`:106`).

### 2.1 KL (nats) and top-1 agreement [A]

n = 32 consecutive positions of one text, one run. **Every cell is a small sample.**

| Model, context, receipt | ri | drop int8 | res int8 | res WHT-4 | res WHT-3 |
|---|---|---|---|---|---|
| DeepSeek-V2-Lite MLA 16K, v070 | 1 | 0.000038, 32/32 | 0.000018, 32/32 | 0.000032, 32/32 | 0.000279, 32/32 |
| same, v080 | 1 | 0.001418, 32/32 | 0.000417, 32/32 | 0.001573, 32/32 | 0.008269, 32/32 |
| same, v070 | 16 | not found | not found | 0.225461, 31/32 | not found |
| same, v080 | 16 | not found | not found | 0.002270, 32/32 | not found |
| Qwen2.5-7B 16K, v060 | n/a | 0.007509, 32/32 | 0.002475 fixed, 0.002928 adaptive, 32/32 | 0.004056, 32/32 | 0.005102, 32/32 |
| Qwen2.5-7B 8K, v070 | res: effective 1*; drop: 16 | 0.027691, 28/32 | 0.006015, 30/32 | 0.007147, 30/32 | 0.007905, 30/32 |
| Qwen2.5-7B 8K, v080 | 16 | 0.137992, 27/32 | 0.132169, 28/32 | 0.135414, 26/32 | 0.131894, 26/32 |
| same, v080 | 1 | 0.021208, 30/32 | 0.015072, 29/32 | not found | not found |
| Phi-3.5 8K, v070 | res: effective 1*; drop: 16 | 0.581278, 29/32 | 0.002436, 31/32 | 0.005100, 31/32 | 0.019367, 32/32 |
| Phi-3.5 8K, v080 | 16 | 0.115284, 28/32 | 0.173227, 28/32 | 0.169254, 28/32 | 0.183930, 28/32 |
| same, v080 | 1 | 0.022502, 30/32 | 0.007599, 32/32 | not found | not found |

The only drop arm with WHT-4 is v080 DeepSeek at ri=16: 0.048122, 31/32.

\* The project states that v070 residual arms on Qwen and Phi bypassed ri=16 and ran at ri=1 (`TECHNICAL_REPORT.md:461`).

Notes:
- The v060 arms come from an attention loop re-implemented in Python inside the script (`scripts/55_bench_v060_certified_eps_real.py:398-470`), not from the shipped cache.
- v070 full-KV perplexity on DeepSeek is 1.0004 (`.stock_ppl`), so that text is almost fully predictable and is a weak test.
- Worst-position figures can be far from the mean: Phi-3.5 res int8 at ri=16 has a minimum logit cosine of 0.017643 against a mean of 0.968944 (v080).

**Longest live sample:** Qwen4-35B, int8, ri=16, 256 positions of one stream (P9 `.qwen4_long_context_kl`; conditions at `README.md:482-489`).

| Context | KL | Top-1 |
|---|---|---|
| 32,768 | 0.03068 | 91.80% |
| 65,536 | 0.04458 | 90.23% |

**WHT 2-bit:** no model-quality number found. Only the format description (`TECHNICAL_REPORT.md:294`) and a unit test on random vectors (`tests/test_v060_eps_wht_folding.py:111-118`).

**Random-weight model:** 8-layer DeepseekV3 on `mps`, T=1,024, 16 tokens. Drop int8: KL 0.011237, top-1 9/16. Residual int8 / WHT-4 / WHT-3: 0.003985 / 0.003832 / 0.003980, all 13/16 (`README.md:300-305`) [B].

### 2.2 Task scores [A]

v090, ri=16. RULER is 10 prompts per cell (2 for each of 5 tasks). LongBench v2 is 11 questions. **All small samples.**

| Model | Arm | RULER 32K | RULER 64K | LongBench v2 |
|---|---|---|---|---|
| Qwen2.5-7B | full KV | 72.0 | 63.5 | 3/11 |
| | drop int8 | 55.0 | 63.5 | 3/11 |
| | res WHT-4 | 53.5 | 47.5 | 3/11 |
| | eviction (`streaming_llm`) | 25.0 | 35.0 | 3/11 |
| DeepSeek-V2-Lite | full KV | 62.5 | not run | 1/11 |
| | drop int8 | 52.5 | not run | 2/11 |
| | res WHT-4 | 55.0 | not run | 2/11 |
| Qwen4-35B | full KV | 100.0 | 87.5 | 6/11 |
| | int8 | 90.0 | 86.5 | 6/11 |

v090-qwen25 `overall_pct` lines: 595, 611 (full), 1425, 1441 (eviction), 2255, 2271 (int8), 3085, 3101 (WHT-4).

- 3/11 on four-choice questions is about chance level. LongBench does not separate the Qwen2.5 or DeepSeek arms.
- LongBench items are the shortest eligible ones in each domain, from 12,000 tokens up (`scripts/58_bench_ruler_longbench_v2.py:364-421`).

**Digit recall [calc]**, Qwen2.5-7B, 36 seven-digit numbers over 32K and 64K:

| Arm | Numbers missed |
|---|---|
| full KV | 1 |
| drop int8 | 5 |
| res WHT-4 | 9 |

Examples: `8604954` returned as `8604985` (WHT-4), `1786335` as `1786355` (int8), `2395171` cut to `2395` (WHT-4).

### 2.3 Older results

- Llama-3.1-8B, 64K, 500 facts, 20 probes: full KV 19/20 [A], int8 cold store on NVMe 19/20 [A], H2O-int8 and PyramidKV-int8 0.0% [B] (`README.md:607`). Receipts: `R/phase7_anti_saturation_receipt.json`, `R/phase8_nvme_l4_500_receipt.json`.
- LongBench v1, Llama-3.1-8B, 20 items per task, six tasks. Per-task scores are in `R/phase7_llama31_8b_receipt.json` `.longbench` [A], averages in `README.md:611-625` [B]: full KV 55.75%, HKV with RAM cold store 58.12%, H2O-int8 33.93%, StreamingLLM 17.71%.
- Qwen4 64K code lookup, 12 questions [A]: full 10/12, HKV 9/12, eviction 0/12 (`R/phase9_coding_agent_qwen4_64k_receipt.json`).
- Qwen4 reasoning, 12 tasks [A]: 32K 11/12 full against 11/12 HKV [HKV figure B]; 64K 10/12 full against 12/12 HKV [HKV figure B] (`README.md:410-421`, `R/phase11_v040_dense_quality_receipt.json`).

## 3. Bytes

### 3.1 Bits per stored KV element [calc]

From v080 `nvme_blk_mib` and `nvme_total_mib`, over T-528 cold tokens (512 hot, 16 sink). Format: block file / total with index and moment files.

| Model | Elements per token | int8 drop | int8 res | WHT-4 res | WHT-3 res |
|---|---|---|---|---|---|
| DeepSeek MLA, 27 layers | 576 per layer | 8.12 / 9.12 | 8.12 / 9.12 | 4.12 / 5.12 | 3.11 / 4.12 |
| Qwen2.5-7B, 112 groups | 256 per group | 8.25 / 8.76 | 8.25 / 9.79 | 4.25 / 5.79 | 3.25 / 4.79 |
| Phi-3.5, 1,024 groups | 192 per group | 8.33 / 8.84 | 8.33 / 9.89 | 4.50 / 6.06 | 3.50 / 5.06 |

The residual adds about 1.0 bit per element on Qwen2.5 and Phi-3.5, and no NVMe bytes on MLA.

### 3.2 Bytes per token recorded directly [A]

| Source | fp16 | int8 | WHT-4 | WHT-3 |
|---|---|---|---|---|
| v060, per KV group (`:59-139`) | 512 | 264 | 132 | 100 |
| v070 PyTorch MLA, synthetic, blocks (`:416-454`) | not recorded per token | 584 | 296 | 224 |
| same, total (`:417-455`) | not recorded per token | 665.22 | 377.22 | 305.22 |

### 3.3 Footprint at 64K, MiB [A]

| Model, arm | GPU KV | Host RAM | NVMe |
|---|---|---|---|
| Qwen2.5-7B full KV | 3,627.40 | 0 | 0 |
| Qwen2.5-7B drop int8 | 44.90 | 0.21 | 1,964.72 |
| Qwen2.5-7B res WHT-4 | 45.62 | 0.32 | 1,299.59 |
| Qwen4-35B full KV | 1,614.38 | 0 | 0 |
| Qwen4-35B int8 | 51.30 | 0.04 | 689.83 |

## 4. Speed

Apple M5 Max, 128 GiB (`README.md:212`), pretrained 4-bit-weight models, unless stated.

### 4.1 Decode by variant, tok/s, v080, 32 tokens, one run [A]

| Model | ri | drop int8 | res int8 | res WHT-4 | res WHT-3 |
|---|---|---|---|---|---|
| Qwen2.5 8K | 16 | 43.78 | 27.96 | 23.19 | 23.57 |
| Qwen2.5 8K | 1 | 6.03 | 3.24 | not found | not found |
| Phi-3.5 8K | 16 | 7.49 | 6.83 | 5.61 | 5.49 |
| Phi-3.5 8K | 1 | 0.48 | 0.45 | not found | not found |
| DeepSeek 16K | 1 | 6.35 | 5.82 | 4.42 | 4.71 |
| DeepSeek 16K | 16 | not found | not found | 25.85 | not found |

### 4.2 Against full KV, v090-qwen25, tok/s [A]

| | full KV | drop int8 | res WHT-4 |
|---|---|---|---|
| Decode 32K | 68.93 | 23.14 | 11.54 |
| Decode 64K | 52.98 | 12.03 | 10.23 |
| Prefill 32K | 1,817.1 | 1,844.9 | 1,162.3 |
| Prefill 64K | 1,152.2 | 1,148.7 | 936.9 |

### 4.3 By refresh interval, Qwen4-35B 32K (`README.md:325-338`, receipt LG) [B for the means]

| Arm | tok/s | p50 / p95 / p99 ms | Score |
|---|---|---|---|
| full KV | 66.2 | 15.0 / 15.8 / 16.6 | 18/18 |
| ri=1 sync | 18.9 | 47.1 / 82.4 / 102.0 | 18/18 |
| ri=16 sync | 64.9 | 15.0 / 22.7 / 27.2 | 18/18 |
| ri=16 async | 60.3 | 17.8 / 27.0 / 37.7 | 18/18 |
| ri=32 sync | 81.2 | 11.3 / 15.6 / 17.8 | 18/18 |
| ri=32 async | 81.0 | 12.0 / 15.3 / 17.9 | 17/18 |

### 4.4 Qwen4-35B at 1,048,576 tokens (`README.md:442-478`) [B except prefill 436.4, A]

- ri=16 async 80.27 tok/s, p99 15.71 ms. ri=32 async 82.98 tok/s, p99 15.60 ms.
- Full KV 36.4 tok/s. HKV at ri=1 12.7 tok/s (v0.2.1) (`:461`).
- Prefill 436.4 against 554.3 tok/s for full KV (`:458`).

### 4.5 Cold resume

- Qwen4 32K: load 21.75 ms, 274.54 ms including the follow-up (LG `.part_b_prefix_resume_vs_early_edit.b1_exact_prefix_resume`) [A].
- Qwen4 1M: 874.1 ms to first token (`README.md:462`) [B].

### 4.6 Synthetic runs

- CUDA T4, RX 9070 XT, RTX 5070 and 610K-token MLA runs are lookup tests on random latents with zero Transformer compute (`README.md:522-525`, `:385-388`; `R/cuda_t4_trial_20261227.md`).
- HF DeepseekV3 runs on `mps` use random weights (`README.md:369-373`).
- The README states that pretrained CUDA runs remain to be done (`README.md:756-761`).
- No phone or browser result was found.

## 5. Refresh interval and admitted weaknesses

- **ri=1 to ri=16 on standard RoPE models (v080) [calc]:** int8 drop KL rises 6.5 times on Qwen2.5 (0.021208 to 0.137992) and 5.1 times on Phi-3.5 (0.022502 to 0.115284). No KL at ri=32 was found.
- **Residual worse than drop on Phi-3.5 at ri=16:** 0.173227 against 0.115284, called "rotary centroid drift" (`TECHNICAL_REPORT.md:461`).
- **ri=32 async error:** wrote `97` instead of `997`, 17/18 (`README.md:338`).
- **Text diverges early:** at ri=16 sync, output matches full KV for only 15, 7 and 1 tokens on the three tasks; at ri=1 for 365, 7 and 1 (LG `.comparisons.stock_vs_hkv`) [A].
- **WHT needs mean-centering:** constant key offsets reach 39.49 times the varying part on Qwen2.5 (v060 `.max_layer_bias_ratio`; `TECHNICAL_REPORT.md:14`).
- **Retrieval is approximate:** 85.99% top-32 recall, 34.33% softmax mass, output cosine 0.8556, on one KV group. Pre-RoPE ShadowKV is better on all three (`README.md:541-554`).
- **Exact pruning failed on real keys:** 0.02-0.04% mean pruned (`README.md:429-434`).
- **GPU-only prose, Qwen3-30B:** perplexity +7.02% at 2,304 tokens, +6.41% at 8,192 (`README.md:574`).
- **Streaming prefill, 256K, Qwen3-30B:** 0/8 recall, against 8/8 with layerwise prefill (`README.md:575`).
- **1M tokens on Llama-3.1-8B:** 0/8 recall, attributed to the model's trained range (`README.md:626-636`).

## 6. Statistical care

- Most numbers are one run. No confidence interval was found.
- Exceptions: encryption overhead has 3 interleaved pairs, prefill +12.20% ± 1.02% (`R/phase11_v040_zig_crypto_receipt.json:584-585`). The 1M latency test has 15 s settling and an end-of-run repeat, 76.31 against 74.79 tok/s (`README.md:466`).
- v090 arms are paired: gold answers and prompt lengths are identical across arms of each model (checked in the JSON).
- v090 eviction arm uses `prefill_mode: "streaming"`, HKV arms use `"layerwise"` (`.config`). It differs in prefill as well as in eviction.
- v090 WHT-4 also turns the residual on. Its gap to int8 is not a pure bit-width effect.
- The KL text is the repository's own source (`scripts/57_…py:68-82`), so it changes between versions. DeepSeek drop int8 at ri=1 moved 37 times between v070 and v080, Qwen drop int8 at ri=16 moved 5 times [calc]. Code changed too, so the cause is not isolated.
- RULER seeds use Python's `hash(task)` (`scripts/58_…py:152`), which is salted per process. No `PYTHONHASHSEED` setting was found in `scripts/*.py` or `README.md`. The three receipts have different gold numbers for the same task, length and index.

## 7. Tests and CI

- 31 test files, 351 lines matching `def test_`. From test names and partial reading: kernel parity, bound soundness, save/load, encryption, concurrency, connectors, README verifier.
- pytest runs on Linux, Windows and macOS (`.github/workflows/ci.yml:80`, `:104`, `:127`).
- MLX is declared only for Apple ARM (`pyproject.toml:44-45`). The macOS job installs dependencies by hand without it ("GitHub VM has no Metal GPU", `ci.yml:120`). MLX tests therefore skip in CI, including five modules that skip as a whole (95 tests): `test_audit_regressions`, `test_delta_softmax_interop`, `test_horizonkv_universal`, `test_mlx_x0`, `test_qwen4_exact_select`.
- No pretrained-model quality check runs in CI. A grep of the tests for `from_pretrained` and `mlx-community` returned nothing.

## 8. Red flags and strengths

1. **Red: tiny samples.** All WHT KL figures rest on 32 positions of one text. The "21.2x" and "2.96x" gains each compare two such runs.
2. **Red: one headline rests on one token.** The "6.84x" KL cut has `n_tokens: 1` (v060 `:146`, `:163`). `README.md:322` does not say so. `TECHNICAL_REPORT.md:26` says "single-step".
3. **Red: quantization and sparse retrieval are never separated** (section 2).
4. **Red: "receipted" means README equals JSON,** not that a measurement was reproduced or authenticated (section 1).
5. **Red: selective framing.** "Exact Stock parity" for int8 at 64K stands beside a 17-point loss at 32K in the same receipt. WHT-4 errors are called "occasional single-digit rounding swaps" (table notes under `README.md:216`), yet one is a cut-off answer and several change two digits.
6. **Strength:** raw predictions are saved and re-graded in CI for v090, needle probes and LG.
7. **Strength:** negative results and a methodology correction are published with numbers (`TECHNICAL_REPORT.md:454-466`).
8. **Strength:** storage is split into block, index, moment, host RAM and GPU bytes. The v080 block sizes agree with the stated formats [calc].

## 9. What was opened

**Read in part**
- `README.md`: lines 205-640 (long lines cut at 900-1,500 characters) and 750-761
- `TECHNICAL_REPORT.md`: lines 454-475, plus lines returned by keyword search
- `scripts/verify_receipts.py`: lines 1-352 and 1995-2075, plus searches
- `scripts/55`, `57`, `58`: the sections cited above; `scripts/38`, `41`: search results only
- `tests/`: names, skip markers and short excerpts of `test_v060…` and `test_v070…`

**Read in full:** `.github/workflows/ci.yml`, `R/cuda_t4_trial_20261227.md`

**Receipts parsed for the values cited:** v060, v070, v080, the three v090, LG, P9, `phase7_llama31_8b`, `phase8_nvme_l4_500`

**Receipts seen only as an outline or excerpt:** `phase5_1p5b_ruler_vs_baselines`, `phase5_7b_32k_128k`, `phase7_anti_saturation`, `phase8_qwen3_30b_moe`, `phase9_coding_agent_qwen4_64k`, `phase10_v030_1m`, `phase11_v040_dense_quality`, `phase11_v040_zig_crypto`, `phase12_v050_layerwise_gqa_mla`, `phase12_v050_hf_torch_mla_mps_e2e`

**Not opened** (any figure from these comes from the README)
- `head_profiles_*` (5 files)
- `phase6_llama31_8b`, `phase7_1m_proof`, `phase7_qwen7b`
- `phase8_qwen4_35b_1m`, `phase8_qwen4_35b_mem`, `phase8_qwen4_35b_stock_1m`
- `phase9_deepseek_mla`, all `phase9_torch_mla_*`, `win_rtx5070_mla`
- `phase10_v030_crypto`
- `phase11_v040_clustered_qbox`, `phase11_v040_multiturn_soak`, `phase11_v040_torch_mla_sbox`
- `phase12_v050_hf_torch_mla_rocm_e2e`, `phase12_v050_tier_pareto`
- `.github/workflows/release.yml`, and every script not named above
