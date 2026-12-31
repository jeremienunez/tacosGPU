# HorizonKV mechanisms, read from the code

> **Delegated reading, filed as written** but for the local path of the clone. A reading agent of this study wrote this report
> on 31 December 2026; "I" is that agent. The owner asked the same day to file it, as raw
> material for the conjecture tree. Nothing of HorizonKV was built or run.
>
> **What it is worth.** The author of the study re-opened only the lines that
> [SOURCES.md](../SOURCES.md) marks "Lu". Every other line here rests on this single
> reading: take it as reported, not as checked.
>
> **Re-opened since.** The chosen slots are 8-bit in the default cache (`gqa_cache.py:261` sets `l2_bits=8`),
> while the bare setting of the engine defaults to 16 (`engine.py:109`).

Clone of [ashhart/HKV](https://github.com/ashhart/HKV) at commit 9e08461fee4a88f48292170f832b155ad542dc96. Paths below are relative to it. Nothing was built, imported or run.

Labels used:
- no label: read in the code at the cited line
- **[doc]**: only a README or report statement; the underlying receipt JSON was not opened
- **[arith]**: my arithmetic from the code's record layout
- **[inferred]**: my reading of the code's behaviour, not tested

Short names: `gqa_cache.py`, `attach.py`, `mla.py`, `torch_mla.py`, `eps_attention.py`, `wht_quant.py`, `crypto.py`, `radix.py`, `flash_decode_cuda.py` are in `horizonkv/`. `engine.py`, `l4_archive.py`, `flash_decode.py`, `qwen4_hkv.py` are in `palimpsest/mlx_x0/`.

## 1. Tiers

- L0 = attention sinks. L1_hot = recent window. L1_med = optional int8 ring, off (`w_med: int = 0`, `engine.py:110`). L2_ep and L2_hh = int8 slots on the GPU. L4 = cold archive in RAM or on disk (`engine.py:83-116`, `engine.py:389-580`).
- GQA defaults: 4 sinks and 512 hot tokens at bf16, plus 256 int8 L2 slots per KV group (`gqa_cache.py:187-189`, `attach.py:200-201`).
- `decode_slack=32` (`gqa_cache.py:262`): during decode the window grows to 544, then evicts back to 512, so 33 tokens leave at once (`engine.py:1371-1373`).
- Hot membership is pure recency. L2 keeps the highest "novelty" (1 minus the maximum cosine to a bank of 128 keys), not attention mass (`gqa_cache.py:256-259`, `engine.py:866-884`, `engine.py:1528-1534`).
- Tokens rejected or evicted from L2 go to L4 (`engine.py:1583-1619`).
- Layerwise prefill sends the middle of the prompt straight to L4, and fills L2 only for groups without an archive (`gqa_cache.py:1266-1350`).
- `l4_frac` is the fraction of (layer, KV group) pairs that get an archive. Default 0.50, chosen nearest to 55% of the depth (`attach.py:172-193`, `attach.py:202`).
- Pairs without an archive do drop old tokens: "Unarchived pairs permanently discard non-sink KV entries once evicted from L1 and L2" (`attach.py:227-228`). The loss is counted in `dropped_kv_tokens` (`engine.py:661-707`).
- `nvme_dir=None` is the default, and L4 is then host RAM (`attach.py:199`, `attach.py:243`).

## 2. Cold storage format (GQA)

- `.blk` record, block B=16: `k` i8[B,D], `v` i8[B,D], `ks` f16[B], `vs` f16[B], `pos` i32[B] (`l4_archive.py:635-644`). One file set per (layer, KV group), so scales are per token per KV head, one for the key and one for the value.
- `.box` record, keys only: `bmin` i8[D], `bmax` i8[D], one f16 scale, 2 pad bytes (`l4_archive.py:660-668`). The midpoint is derived at query time, not stored (`l4_archive.py:1787`).
- Optional `.mbox` record: 4D+10 bytes (`eps_attention.py:52-68`) plus two i32 positions (`l4_archive.py`, `_mbox_dtype` in `GroupL4Archive.__init__`).
- Bytes per token per KV head: `(2*D + 8)` in `.blk` and `(2*D + 4)/B` in `.box` (`l4_archive.py:15-16`).
- D=128: 264 B in `.blk` against 512 B at fp16; wht4 132 B; wht3 100 B **[doc]** (`TECHNICAL_REPORT.md:304`). The int8 figure agrees with the record layout. `.box` adds 16.25 B and `.mbox` 33.1 B **[arith]**.
- `sector_align=True` pads each block record to a multiple of 4 KiB (`l4_archive.py`, `_disk_blk_bytes` in `__init__`). At D=128 a 4,224 B block becomes 8,192 B, i.e. 512 B per token, the fp16 size **[arith]**.
- Out-of-order evictions add an 8 B/token position index in RAM (`l4_archive.py:17-18`, `l4_archive.py:1561-1569`).

## 3. Quantisation

(a) int8
- Symmetric, `max|x|/127`, one f16 scale per token vector, identical for keys and values (`engine.py:327-332`). Keys are stored after RoPE.

(b) Walsh-Hadamard (WHT)
- Keys and values are both centred and rotated (`l4_archive.py:1141-1142`).
- The mean is per KV group, frozen from up to the first 64 tokens of the first flush (`l4_archive.py:1137-1140`).
- The transform runs over the head dimension, split into powers of two, e.g. 96 = 64+32 (`wht_quant.py:144-161`), with deterministic random signs (`wht_quant.py:75-82`).
- Bits are uniform across coordinates: one f16 RMS per vector (or per power-of-two chunk) plus fixed Gaussian Lloyd-Max codebooks (`wht_quant.py:36-68`, `wht_quant.py:297-302`).
- On the GQA path the input is already int8, so it is quantised twice (`l4_archive.py:1132-1142`). On read it is inverse-rotated, the mean is added back, and it is requantised to int8 (`l4_archive.py:1159-1181`).
- Scoring in rotated space exists for MLA candidate scoring only (`mla.py:1768-1784`).
- The GQA cache accepts `int8`, `wht4`, `wht3`; 2-bit is rejected (`l4_archive.py:504-508`). The 2-bit codec exists in `wht_quant.py`.

(c) Value moment residual (`.mbox`)
- Each block stores: key min and max, mean key, mean value, two scales, key radius, value radius, token count (`eps_attention.py:52-68`, built at `eps_attention.py:71-136`).
- At a refresh, each block containing no fetched token gets weight `n_tok * exp(s * q·k_mu)`, and all such blocks merge into one (value, log-mass) pair per head (`l4_archive.py:1302-1417`, weight at line 1377).
- The kernel merges that pair by log-sum-exp (`flash_decode.py:258-272`).
- Between refreshes the mass is updated as `log_neff + s * q·k_res` (`engine.py:1049-1054`).

## 4. Selection at decode

- Upper bound: `scale * (max(q,0)·bmax + min(q,0)·bmin) + c_D * ||q|| * ||max(|bmin|,|bmax|)|| * scale`, with `c_D = (D+4) * 2^-22` (`l4_archive.py:19-24`, `l4_archive.py:1761`, `l4_archive.py:1799-1803`).
- Disk mode, per head: half the block budget by upper bound, half by box midpoint (`l4_archive.py:1764-1765`). Budget = `max(48, 2*k)` blocks per head (`l4_archive.py:2278`). The result is a union over the heads that share a KV group (`l4_archive.py:1842`).
- If the archive holds no more blocks than the budget, no box scan is made and every block is read (`l4_archive.py:1756-1758`).
- Tokens of the chosen blocks are rescored with their stored int8 keys, then top-k per head, `k = min(32, 256 // (heads_per_group * 6))` (`engine.py:774-789`). With 7 heads per group that gives 6 **[arith]**.
- Each hit is expanded to positions -1..+4 (`gqa_cache.py:196-197`, `l4_archive.py:1699-1735`, `l4_archive.py:1976-2087`).
- RAM mode uses no boxes: every cold key is scored (`l4_archive.py:2397-2414`).
- Refresh interval 16: the fetched K/V set is reused unchanged between refreshes (`engine.py:1021-1032`).
- With an interval above 1, tokens newly evicted to L4 do not invalidate that set unless it overlaps L2 (`engine.py:1474-1475`, `engine.py:1589-1591`). They are therefore unseen until the next refresh **[inferred]**.
- The result is an approximation, not exact attention.
- A certified branch-and-bound search exists (`certified=True`, `l4_archive.py:2089-2236`); a grep of `*.py` found callers only in tests (`tests/test_mlx_x0.py:683, 1142, 1157`). It certifies the top-k set, not the attention output.
- Exact pruning on real Qwen4 index keys: `0.00%` temporal and `0.02%–0.04%` mean clustered, max `0.12%` **[doc]** (`README.md:434`); `<0.5%` **[doc]** (`TECHNICAL_REPORT.md:462`).

## 5. Zero-drift layerwise prefill

Steps, per layer (`gqa_cache.py:1067-1480`):
1. compute K and V for the whole prompt in slices of 4,096 tokens (`:1189`)
2. copy sinks and hot window (`:1220`)
3. write the middle as int8 to L4 (`:1266`)
4. run ordinary causal attention in query tiles over full-precision K and V, then free them (`:1355`)

- The 1/L claim covers the transient K/V of one layer out of L. The full hidden sequence `h` of shape (1, T, d_model) also stays live, and concatenation can briefly hold slices plus result **[inferred]**.
- Whole-process GPU peak, Qwen2.5-7B at 32K: 4.79 GiB against 7.86 GiB stock **[doc]** (`README.md:343-352`).
- "Zero-drift" is not bit-identical. The test compares last-token logits with the stock model: maximum absolute difference `< 1e-3` plus the same argmax, on tiny random models at T=24 and T=96 (`tests/test_horizonkv_universal.py:2330-2332`, `:2361-2363`).
- It covers prefill only. Later decode uses the approximation of section 4.
- It needs fresh empty caches and batch 1 (`gqa_cache.py:1088-1130`). `auto` mode uses it when T exceeds the hot window (`attach.py:584`).
- The MLA version carries the same claim in its docstring (`mla.py:3012-3018`); its body was not opened.

## 6. Decode kernel

- Metal: reads int8 K/V directly, with no float copy. The arithmetic is float32 query times `float(int8)`, not int8 by int8. The key scale multiplies the finished dot product; the value scale multiplies the softmax weight (`flash_decode.py:190-219`).
- L0 and L1 are read as bf16 in the same dispatch (`flash_decode.py:72-125`). 256 threads per query head with online softmax (`flash_decode.py:433-434`).
- Requires D%32==0 and D<=256 (`flash_decode.py:368`).
- Multi-token chunks do dequantise to float32 (`engine.py:1202-1203`).
- CUDA/HIP: same arithmetic, D in {64, 128, 256} (`horizonkv/csrc/flash_decode_int8.cu:85-99`, `:102`, `:156-166`; the file was grepped, not read in full). Otherwise it falls back to a float32 PyTorch reference (`flash_decode_cuda.py:3-11`, `:200-202`).
- A grep of `*.py` found no caller of `flash_decode_int8_cuda` outside its own module and `tests/test_flash_decode_cuda.py`.

## 7. I/O

Reads
- `pread`; adjacent blocks are grouped into runs; more than 4 runs go to a 16-thread pool (`l4_archive.py:86`, `l4_archive.py:1438-1507`).
- A single read of 512 KiB or more uses 16 native threads (`l4_archive.py:399-404`).
- Cache bypass: `F_NOCACHE` on macOS (`l4_archive.py:106-112`), `POSIX_FADV_DONTNEED` after each read on Linux (`l4_archive.py:332-354`, `:419`).
- `O_DIRECT`: found in the PyTorch MLA cache, default `use_o_direct=False` (`torch_mla.py:1332`, `:1633-1656`), and in the radix store (`radix.py:520`, `:567`). Not in the GQA archive.

Async prefetch
- Present for Qwen4 (default on, `qwen4_hkv.py:351`) and PyTorch MLA (default on, `torch_mla.py:1323`). A grep for "prefetch" found none in `mla.py`, and none was seen in the GQA path.
- It predicts nothing: one step before a refresh it submits the current query (`qwen4_hkv.py:3155-3187`, `torch_mla.py:5300-5349`).
- Stale data: it snapshots block counts, defers flushes while a read is in flight (`qwen4_hkv.py:2965-2972`), then appends the missing newer tokens (`qwen4_hkv.py:3051-3073`, `torch_mla.py:5451-5457`). The choice of blocks still comes from the previous step's query.

Writes (GQA)
- A token is written only after eviction, in full blocks of 16; the remainder stays in a RAM tail (`l4_archive.py:1571-1597`).
- On Linux each write is followed by `fdatasync` (`l4_archive.py:390`, `:335-340`), whose errors are swallowed (`l4_archive.py:353-354`). On macOS there is no fsync on this path.

## 8. Persistence (GQA)

- Files: `meta.json`, `hot_state.npz`, `L###_g##.blk`, `.box`, optional `.mbox` (`gqa_cache.py:1568-1575`, `:1918-1920`, `:2028`).
- Payloads go to temporary files, are fsynced, then renamed (`gqa_cache.py:1527-1539`, `:1697-1712`). `meta.json` is replaced last (`gqa_cache.py:2055`).
- Cold resume needs the manifest, the hot state (sinks, ring, L2, novelty bank, cached L4 set, tails, WHT means) and the cold files (`gqa_cache.py:2190-2330`). The cold files open read-only and new blocks go to separate delta files (`gqa_cache.py:2084-2085`, `:2298-2305`).
- Integrity without encryption: version, family, matching layer offsets and minimum file size only. The SHA-256 of the hot state is computed only when a cipher is present (`gqa_cache.py:2019-2029`, `:2131-2138`). The model fingerprint is optional (`gqa_cache.py:2040`).
- Encryption: AES-256-GCM per record, +20 B (`crypto.py:22-23`, `:39`); HKDF-SHA256 subkeys per layer and file kind (`crypto.py:92`, `:270-277`); HMAC-SHA256 over the manifest (`crypto.py:330-339`). Cold records and the hot blob are encrypted; `meta.json` is signed, not encrypted (`gqa_cache.py:2050-2055`).

`SESSION_FORMAT.md` against the code
- Agrees: `format_version` is a strict integer 1 for GQA (`SESSION_FORMAT.md:11-15`, `gqa_cache.py:2092-2096`).
- Differs: the spec gives the HKDF info as `"hkv-l4-aead-v1"` (`SESSION_FORMAT.md:169`); the code uses `horizonkv-l4-v1|<layer>|<kind>` (`crypto.py:276`, `:299`).
- Differs: the spec says savers write into `gen_<uuid>/` (`SESSION_FORMAT.md:29`); the code does so only when replacing an existing session (`gqa_cache.py:1844`; same in `mla.py:3276`).

## 9. Theorems

- **Theorem 1.** The softmax mass of a block lies between a Jensen lower bound and a box/ball upper bound (`TECHNICAL_REPORT.md:86-118`). Assumes valid outward-rounded summaries and the Higham float32 margin. Computed in `score_moment_boxes` (`eps_attention.py:139-184`).
- **Theorem 2.** The output L2 error is at most a sum over skipped blocks of (maximum mass × value radius + mass uncertainty × distance to the output), divided by the minimum total mass (`TECHNICAL_REPORT.md:136-158`).
- **Theorem 2b.** Same error, bounded using the fact that the skipped mass is a fraction no larger than 1 (`TECHNICAL_REPORT.md:160-184`). The code takes the smaller of the two bounds (`eps_attention.py:337-357`).
- Run time: Theorems 2 and 2b are evaluated, and drive fetching, only in `certified_eps_exact_attention` (`eps_attention.py:319-405`). A grep found callers in tests, benchmark scripts 55 and 56, and `HorizonWHTColdArchive` (`wht_quant.py:811-845`), which is itself constructed only in `tests/test_v060_eps_wht_folding.py:254` and `scripts/55_bench_v060_certified_eps_real.py:157`.
- The attached GQA decode path neither computes nor enforces these bounds. Its residual weight is not clamped to the certified interval (`l4_archive.py:1377`), unlike the report's formula (`TECHNICAL_REPORT.md:122-126`).
- Mean certified bound 12.91 against mean actual error 0.0587 **[doc]** (`TECHNICAL_REPORT.md:186`).
- **Proposition 1.** Log-mass of the skipped blocks = score at their centroid + log B + entropy (`TECHNICAL_REPORT.md:234-248`). Exact only at the refresh query; reuse at later queries is an approximation. The report describes a clip on the stored scalar (`TECHNICAL_REPORT.md:250`); neither the GQA code (`l4_archive.py:1409-1410`) nor the MLX MLA code (`mla.py:1941-1945`) applies it. The PyTorch MLA equivalent was not opened.

## 10. What contradicts or weakens the README headlines

1. By default half the (layer, group) pairs of a GQA model drop old tokens (`attach.py:202`, `:227-228`). The v0.5 layerwise and v0.8 benchmark runs used `l4_frac=1.0` **[doc]** (`README.md:343`, `TECHNICAL_REPORT.md:402`).
2. "Theorem 2b deterministic L2 output error certificates" (`README.md:7`) are not on the attached decode path (section 9).
3. Moment residuals are off by default (`attach.py:210`). At refresh interval 16 on Phi-3.5 the int8 residual was worse than dropping: KL 0.173 against 0.115 **[doc]** (`TECHNICAL_REPORT.md:412-413`, acknowledged at `:461`).
4. Quality, Qwen2.5-7B on RULER **[doc]** (`TECHNICAL_REPORT.md:438-445`; 2 samples per task, `:427`): 32K stock 72.0%, int8 55.0%; 64K 63.5% for both; wht4 at 64K 47.5%.
5. 2/3/4-bit storage is opt-in (`cold_quant="int8"`, `attach.py:211`). In RAM mode the live archive stays int8: packing happens only on disk write or session export (`l4_archive.py:1113-1157`, `:1537-1550`).
6. The CUDA/HIP kernel is not wired into any cache that I found (section 6).
7. The community CUDA/ROCm/Windows MLA results are synthetic lookups with "zero Transformer layer compute" **[doc]** (`README.md:388`, `:525`).
8. Exact pruning is opt-in because it removes almost nothing on real keys **[doc]** (`README.md:434`, `:645`).

## Constants

| Name | Value | Where |
|---|---|---|
| `hot_window` | 512 | `gqa_cache.py:187`, `attach.py:200`, `mla.py:534`, `torch_mla.py:1308`, `qwen4_hkv.py:345` |
| `sink` | 4 GQA; 16 MLA | `gqa_cache.py:188`; `mla.py:533`, `torch_mla.py:1307` |
| L2 slots (`k_ep`, `l2_slots`) | 256 | `gqa_cache.py:189`, `attach.py:201` |
| `decode_slack` | 32 | `gqa_cache.py:262` |
| `w_med` | 0 (off) | `engine.py:110` |
| `bank_size` (novelty keys) | 128 | `engine.py:91` |
| `l4_frac` | 0.50 | `attach.py:202` |
| Archive depth centre | 0.55 | `attach.py:185` |
| `refresh_interval` | 16 (raw `L4Config`: 32) | `gqa_cache.py:193`, `attach.py:203`; `l4_archive.py:522` |
| `top_tokens` | 256 GQA and PyTorch MLA; 384 MLX MLA | `gqa_cache.py:194`, `torch_mla.py:1315`; `mla.py:538` |
| `k_per_query` | 32 | `gqa_cache.py:195` |
| `expand_lo` / `expand_hi` | -1 / +4 | `gqa_cache.py:196-197` |
| `box_block_size` | 16 | `l4_archive.py:525`, `mla.py:536`, `torch_mla.py:1313` |
| `box_top_blocks` | 48 GQA and PyTorch MLA; 96 MLX MLA | `gqa_cache.py:199`, `torch_mla.py:1314`; `mla.py:537` |
| `sbox_size` | 8 PyTorch MLA; 64 Qwen4 [doc] | `torch_mla.py:1327`; `SESSION_FORMAT.md:46` |
| Qwen4 `compress_ratio` | 4 | `qwen4_hkv.py:343` |
| WHT mean calibration | 64 tokens | `l4_archive.py:1138` |
| Float32 margin `c_D` | (D+4) * 2^-22 | `l4_archive.py:1761` |
| `kv_proj_chunk` | 4096 | `gqa_cache.py:1073` |
| `chunk_q` | 2048 (`prefill()` passes 1024) | `gqa_cache.py:1072`; `attach.py:531`, `:585` |
| Prefill spill chunk | 8192 tokens | `gqa_cache.py:1273` |
| Follow-up tile | 128 tokens, when L > 512 | `gqa_cache.py:719-721` |
| Read pool | 16 threads | `l4_archive.py:86` |
| Prefetch pool | 2 threads | `qwen4_hkv.py:212`, `torch_mla.py:192` |
| Native parallel read threshold | 524,288 B | `l4_archive.py:399` |
| Maximum open files | 256 | `l4_archive.py:160` |
| `split_k` (CUDA) | 8 | `flash_decode_cuda.py:161` |
| `eps_out` / fetch step (certified function) | 1e-2 / 4 | `eps_attention.py:229`, `:232` |
| `eps_out` / `min_blocks` / `max_blocks` (`HorizonWHTColdArchive`) | 0.05 / 4 / 16 | `wht_quant.py:805-807` |
| AEAD overhead per record | 20 B | `crypto.py:39` |

## Coverage: opened, partly opened, not opened

- Read closely: the main GQA paths in `gqa_cache.py` and `engine.py`; the relevant parts of `l4_archive.py`; `flash_decode.py`; `flash_decode_cuda.py`; `eps_attention.py` up to line 420; `wht_quant.py` up to line 330 and lines 800-845; `SESSION_FORMAT.md`; `attach.py` in the cited ranges.
- `TECHNICAL_REPORT.md`: sections 1 to 5, 6.3, 6.5, 6.6 and 7. Sections 6.1, 6.2 and 6.4: not opened.
- Grep plus short extracts only: `mla.py`, `torch_mla.py`, `qwen4_hkv.py`, `crypto.py`, `handoff.py`, `direct_io.py`, `radix.py`, `qbox.py`, `_native/hkv_native.zig`, `csrc/flash_decode_int8.cu`, `README.md`, tests.
- Not opened: `delta_softmax.py`, `native.py`, `kv_folding.py`, `quantmla.py`, `zipback.py`, `qwen4_handoff.py`, `_native/hkv_eps.zig`, `_native/hkv_radix.zig`, `_native/hkv_wht.zig`, every JSON file in `reports/`. `vllm_connector.py`: grep only.
- "Found no caller" statements rest on `grep` over `*.py` files.
- A light grep over `.md`, `.py` and `.zig` files for instructions aimed at AI agents found none.
