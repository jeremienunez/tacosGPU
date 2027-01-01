# What to take from HorizonKV for the KV cache

A study of [ashhart/HKV](https://github.com/ashhart/HKV) at commit `9e08461`, asked by
the owner on 31 December 2026: how its ideas could serve the KV cache of TacosGPU, and
how to do better. Nothing of that repository was built or run.

| File | What it holds |
|---|---|
| [RESULTS.fr.md](RESULTS.fr.md) | The findings, in French: what HorizonKV does, what its figures are worth, what we take, what we leave, the ranked experiments |
| [SOURCES.md](SOURCES.md) | Every claim about HorizonKV with a permanent link to its lines |
| [criteria.md](criteria.md) | The decision rule and the predictions of the probe, written before its first run |
| [tiers.py](tiers.py) | The probe on the real weights: fourteen KV caches against the 32-bit reference |
| [data/](data/) | What the probe printed on 1 January 2027, one record for each pair of texts |
| [record.py](record.py) | Keeps the printed lines of a probe as such a record |
| [tiers_math.py](tiers_math.py) | Its arithmetic: the roundings, the rule of the near cache, the attention on two caches |
| [rounding.py](rounding.py), [rounding.csv](rounding.csv) | What each rounding loses on synthetic values |
| [budget.py](budget.py), [budget.csv](budget.csv) | Bytes of each cache and what a decode step reads with it |
| [tests/test_tiers.py](tests/test_tiers.py) | Checks of the arithmetic, without a model |
| [digit_recall.py](digit_recall.py), [digit_recall.csv](digit_recall.csv) | A recount in their own receipts: the seven-digit numbers each cache fails to return |
| [readings/mechanisms.md](readings/mechanisms.md) | Delegated reading of their code: tiers, cold format, roundings, selection, prefill, kernel, storage, session, theorems, constants |
| [readings/evidence.md](readings/evidence.md) | Delegated audit of their receipts: what is verified, quality against compression, bytes, speed, admitted weaknesses, statistical care |
| [readings/replications.md](readings/replications.md) | Delegated reading of five third-party repositories and of their issue tracker |

The three readings are filed as their agents wrote them, at the owner's request, as raw
material for the conjecture tree. They are reported, not checked: the author of the study
re-opened only the lines that SOURCES.md marks "Lu".

The tree is built by another agent and will live in `research/conjectures/`: its agent
announced that folder on 31 December 2026, and it did not exist yet when this was written.
It reads the tables of this folder as data, the readings as unchecked reports, and sends
back here any claim its tests refute.

## Reproduce

The two tables and the checks need NumPy only and run in under a second:

```sh
python3 research/horizonkv/tests/test_tiers.py -v
python3 research/horizonkv/rounding.py > research/horizonkv/rounding.csv
python3 research/horizonkv/budget.py > research/horizonkv/budget.csv
```

The recount needs the three RULER receipts of their repository at the commit read
(`reports/v090_ruler_longbench_v2_*.json`). It reads them as data and runs nothing of theirs:

```sh
python3 -I research/horizonkv/digit_recall.py qwen25_7b.json deepseek_v2_lite.json qwen4_35b.json \
  > research/horizonkv/digit_recall.csv
```

The probe needs the pinned model, `Bonsai-1.7B-Q1_0.gguf` (248,302,272 bytes, SHA-256
`3d7c6c90…e5f7e3`, checked at start), NumPy 2.3.5 and the texts of commit `94ccf76`: they
have changed since, and the program prints their hashes. It ran on 1 January 2027, in ten
minutes for each pair of texts on four threads of a Xeon with AVX-512.

```sh
OPENBLAS_NUM_THREADS=4 python3 -u research/horizonkv/tiers.py MODEL.gguf > selection.log
OPENBLAS_NUM_THREADS=4 python3 -u research/horizonkv/tiers.py MODEL.gguf --holdout > holdout.log
python3 research/horizonkv/record.py selection.log > research/horizonkv/data/selection.json
python3 research/horizonkv/record.py holdout.log > research/horizonkv/data/holdout.json
```

Rule 1 discards a run whose 4-bit control moves by more than one position. It moves by 4 to
14 with the AVX2 kernels of OpenBLAS, so a run there does not count.

It imports the [edge probe](../edge/model_probe.py) and changes none of its files: same
weights, same texts, same reference, same two thresholds.

**Do not run the probe while the comparative bench holds a device**: any file
`/tmp/tacosgpu-bench/lock-*.json` means a timed series is running, on the desk computer
or on the phone, and three busy cores would spoil it.

## Lines of the probe

- `QUALITY`: one per cache, as in the edge probe. `matches` counts the positions of each
  text whose first choice is that of the reference, `mean_kl` is in nats.
- `PLACES`: the same losses by quarter of the text.
- `BIAS`: for the keys and the values of each layer of the reference. `mean_over_spread`
  is the norm of their mean vector over what moves around it; `first_to_rest` and
  `shrink` say whether the mean of the first 64 positions holds for the rest;
  `channels` is the strongest channel over the median one.
- `MASS`: the share of the weights of the attention on the last 64 and 128 positions and
  on the first 4, for the queries from position 128.

## Names of the caches

`kv8_g16` is the cache the edge study nominated: 8 bits, one scale per 16 channels of one
position. `g128` has one scale per vector, as the 8-bit record of HorizonKV. `t16` and
`t64` have one scale per channel and per page of 16 or 64 positions, and the page in
progress stays on 32 bits. `rot` rounds after a Walsh-Hadamard rotation, `c` after the
mean of the first 64 positions is removed, `hkv4` and `hkv3` rebuild the 4-bit and 3-bit
record of HorizonKV. `near64_…` reads the last 64 positions and the first 4 from the
`kv8_g16` cache and every other position from the named one.

## Next action

The owner decided on 31 December 2026 that these ideas will be tested when long contexts
and compaction are pushed, model by model. Then: run the probe at 512 positions to find
its two controls again, extend it to 2,048 positions and to the other models, and judge
it with [criteria.md](criteria.md). Its lines go in part 9 of RESULTS.fr.md.
