# How short the KV cache may be

Asked by the owner on 1 January 2027: test the conjectures on the KV cache and set an
acceptable threshold. The rule came first: [criteria.md](criteria.md).

| File | What it holds |
|---|---|
| [criteria.md](criteria.md) | What the product already accepts, the threshold, how a cache is judged, the predictions |
| [data/control.csv](data/control.csv) | The recorded program of the edge study, run again on other processor kernels |
| [texts.py](texts.py), [talk.py](talk.py), [recall.py](recall.py) | The texts: novels, documents, programs, conversations, and numbers to find again |
| [weights.py](weights.py) | Reads a GGUF file and writes its tables out on the card |
| [formats.py](formats.py), [conditions.py](conditions.py) | The roundings, and the list of the caches that are tried |
| [reading.py](reading.py) | The attention that reads a rounded cache |
| [dense.py](dense.py) | The 1.7B, a whole text at once |
| [hybrid.py](hybrid.py), [recurrence.py](recurrence.py) | The 2B, 4B and 9B, and the memory of their recurrent blocks |
| [measure.py](measure.py), [run.py](run.py) | What a cache changes at each position, and the run over the texts |
| [tables.py](tables.py) | Gathers the runs of one model into the two tables of the judge |
| [intervals.py](intervals.py), [judge.py](judge.py) | The bounds of a mean, and the verdict. The only copy of the thresholds |
| [tests/test_study.py](tests/test_study.py) | Checks without a card and without a model |

## Reproduce

The checks need NumPy only and run in under a second:

```sh
python3 research/kv-threshold/tests/test_study.py -v
```

The passes need the model files, CuPy and a CUDA card with 11 GB of memory. `TOKENIZE` is
the program `llama-tokenize` of the reference runtime, `SOURCES/books` holds the four books
that [texts.py](texts.py) names, and `SOURCES/talk` the conversations that
[talk.py](talk.py) asks of a `llama-server`:

```sh
cd research/kv-threshold
python3 talk.py http://127.0.0.1:PORT SOURCES/talk/MODEL
python3 texts.py MODEL.gguf TOKENIZE SOURCES TEXTS
python3 recall.py MODEL.gguf TOKENIZE SOURCES TEXTS
python3 run.py MODEL.gguf OUT CANDIDATES TEXTS/*
python3 tables.py MODEL data OUT
python3 judge.py data/*/ > data/verdicts.csv
```

A conversation is drawn by the model with a seed: another card may write another one. The
hash of each text says whether it is the one of the study.
