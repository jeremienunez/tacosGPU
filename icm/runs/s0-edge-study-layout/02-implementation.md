# TG-003 implementation — the two programs of the edge study under 200 lines

Branch `feature/tg-003-edge-study-layout`, cut from `main` at `6207280`.

## Changed

- Rust program, `ae7b3fe`: [lab.rs](../../../research/edge/lab.rs) goes from 239 to 72 lines and
  becomes the entry of the folder [lab/](../../../research/edge/lab/) of three files. In the same
  commit [edge-lab.yml](../../../.github/workflows/edge-lab.yml) also starts on a change of that
  folder and [check_layout.py](../../../scripts/check_layout.py) stops holding the file at its length.
- Python program, `89369d9`: [model_probe.py](../../../research/edge/model_probe.py) goes from 267 to
  184 lines. Seven functions and the line of the model's dimensions move to
  [model_probe_math.py](../../../research/edge/model_probe_math.py), 94 lines. In the same commit
  [edge-probe.yml](../../../.github/workflows/edge-probe.yml) also starts on a change of the new file
  and `check_layout.py` stops holding the old one.
- Layout check, `0ea56a4` then `1ee6c2b`: a case of [its test](../../../scripts/tests/test_layout.py)
  says that no path keeps a length of its own, then the emptied exception
  leaves the script and the [layout rule](../../../CONTRIBUTING.md) says so.

`run.sh`, `probe.sh`, `replay.rs`, `test_lab.py`, `attention.py`, the data, the
report and the paper are untouched. Nothing changes in the two crates.

## The files

| File | Lines | Holds |
|---|---|---|
| `lab.rs` | 72 | the list of the files, the six shapes, the two exported functions, the timing loop |
| `lab/kernels.rs` | 80 | the projection methods that the study compares |
| `lab/case.rs` | 82 | one matrix with its input, the eight methods, the check against an independent reference |
| `lab/fixture.rs` | 33 | the synthetic weights and inputs of a shape |
| `model_probe.py` | 184 | the settings, the token streams, the tested conditions, the pass through the model, the run |
| `model_probe_math.py` | 94 | the dimensions of the model, one packed matrix read from the file, rounding to a few bits, the operators of the attention, the comparison of rows of logits |

## Design

- **Moved, not rewritten.** Both splits were produced by a generator that
  copies ranges of lines of the old file. In Rust four functions that the
  files now share gained `pub(super)`: `lanes`, `lookup`, `verify` and
  `fixture`. In Python no line of code changes.
- **`lab.rs` stays where it is.** `run.sh` compiles it alone and `replay.rs`
  takes it as a module. Left to itself, the compiler would look for the three
  files beside `lab.rs` in the first case and in `lab/` in the second. One
  `path` attribute per file makes both uses read `lab/`.
- **One import follows the timing loop.** `black_box` is used by the loop,
  which is not built for WebAssembly, and by the test case. In the entry its
  import carries the same condition as the loop, so that the WebAssembly
  build has no unused import.
- **The settings decide what stays in `model_probe.py`.** `LENGTH`, `MODES`
  and `CORPUS` are names of the module that the script replaces when it
  starts, and that `test_lab.py` replaces too. The six functions that read
  them stay. The seven that move read none of them.
- **One line of constants moves whole.** The four dimensions of the model
  are needed on both sides. Their line goes to the new file and
  `model_probe.py` imports them from it, with the seven functions.

## Deviations from the scope

None in what changes. Two things were added to the proofs that the scope
listed: the local run of the probe turned out to give the published figures
of `probe128.json` digit for digit, so the comparison is also made against
the publication; and the two programs of the benchmark, old and new, were
run in turn on one quiet core to see whether the move changes their speed.

## Found on the way, left untouched

- `probe.sh` builds `replay.rs`, which includes `lab.rs`, but
  `edge-probe.yml` does not start on a change of either. It was so before
  this slice.
- The first timing of the benchmark on the VM ran while the probe was
  running on two other cores. Those timings are not used.
- With today's documents the probe gives the published figures for the
  dataset `--refine` and not for `--holdout`. The inputs of the second were
  already different on `main` before pull request 12: its two source
  documents changed since the measurement, as the README of the study warns.
