# A KV cache made of 1-bit weight rows

Research asked by the owner on 1 January 2027, from a state of the art on 1-bit KV caches. Ideas are
sorted on Bonsai 1.7B Q1_0, then judged on the hybrid 9B and checked on the 4B. No speed of a compressed
cache is measured and nothing in the engine changed. The owner kept two modes: 4 bits, comfortable, and 2 bits, aggressive.

| File | What it holds |
|---|---|
| [HYBRIDES.fr.md](HYBRIDES.fr.md) | The 4B and the 9B: word by word, hidden facts, a conversation with traps, sizes, what is unknown |
| [hybrid/](hybrid) | The scripts of these trials; [hybrid/measures.csv](hybrid/measures.csv) has one line per judged format and text |
| [RESULTS.fr.md](RESULTS.fr.md) | The findings on the 1.7B, in French, with what was dropped and what is still unknown |
| [PREDICTIONS.fr.md](PREDICTIONS.fr.md) | The ideas and the figures predicted before any run, ours and those of DeepSeek |
| [SOURCES.md](SOURCES.md) | The papers, and what each one is used for |
| [measures.csv](measures.csv) | Every judged format: loss, agreement, numbers recalled, pages touched |
| [codec.py](codec.py), [shaping.py](shaping.py) | A vector as rows of the Q1_0 format; the transform applied before coding |
| [common.py](common.py), [capture.py](capture.py), [texts.py](texts.py), [stats.py](stats.py) | The weights and texts, the 32-bit caches, the foreign and long texts, the calibration |
| [prepare.py](prepare.py), [judge.py](judge.py), [collect.py](collect.py) | Compress the prefixes, judge the 128 next positions, gather the logs |
| [allocate.py](allocate.py), [predict.py](predict.py), [archive.py](archive.py) | Three side questions: bits by past attention, values predicted from keys, a format for storage |
| [budget.py](budget.py), [budget.csv](budget.csv) | Bytes kept and bytes read per token |
| [kernel/read.rs](kernel/read.rs), [kernel/identity.py](kernel/identity.py) | The engine's own 1-bit kernel reads these keys and values |

## Reproduce

NumPy 2.3.5 with OpenBLAS. `KV_PLANES_DATA` is a folder on a disk, about 8 GB: never `/tmp`, which
is memory here. `KV_PLANES_TEXTS` holds `verne.txt`, `darwin.txt`, `alice.txt` (Project Gutenberg
4791, 1228, 11), `gpl.txt` (GPL-3) and `argparse.txt` (the module of Python 3.14).

```sh
export BONSAI_GGUF=... KV_PLANES_DATA=... KV_PLANES_TEXTS=...
python3 codec.py && python3 shaping.py            # checks, no model
python3 capture.py judge; python3 capture.py calib; python3 stats.py
python3 texts.py; python3 capture.py foreign; python3 capture.py long
SET=long python3 prepare.py k:wush6 v:wush5 k:nest2of6 v:nest2of5
SET=long FINE=wush6/wush5 python3 judge.py wush6/wush5 nest2of6/nest2of5@5
```

A format is `keys/values`. `wush5`: transform then five planes. `nest2of6`: the first two planes of
a code of six. `@5`: the fine code is read on the best 5% of positions. `+` and `-`: the correction
of the softmax, in both signs. `h` and `o`: positions drawn at random, or chosen by the exact scores.
