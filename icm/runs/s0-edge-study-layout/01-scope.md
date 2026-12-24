# TG-003 — toolchain hygiene, second slice: the two programs of the edge study under 200 lines

## Requirements and baseline

[TODO](../../../TODO.md), TG-003, last open box: bring `research/edge/lab.rs`
(239 lines) and `research/edge/model_probe.py` (267 lines) under the 200
lines of the [layout rule](../../../CONTRIBUTING.md).
[check_layout.py](../../../scripts/check_layout.py) holds both at their length
meanwhile. The [first slice](../s0-toolchain-hygiene/04-delivery.md) left
them out: they are the programs of a [published study](../../../research/edge/README.md),
and a split must show the same results.

Baseline `6207280`, `main` after [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12), green CI
([51634521710](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521710), [51634521768](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521768)).

Who uses the two files, read on that commit:

- `lab.rs` is compiled alone, twice, by [run.sh](../../../research/edge/run.sh): as a program
  and as a WebAssembly library. It is also a module of
  [replay.rs](../../../research/edge/replay.rs), which [probe.sh](../../../research/edge/probe.sh) builds.
- `model_probe.py` is run as a script by `probe.sh` and imported by
  [test_lab.py](../../../research/edge/test_lab.py) and [attention.py](../../../research/edge/attention.py).
  It keeps three settings as names of the module, and the script replaces
  them when it starts: the functions that read them cannot leave the file
  without changing how that works.
- Two workflows run them, [edge-lab.yml](../../../.github/workflows/edge-lab.yml) and
  [edge-probe.yml](../../../.github/workflows/edge-probe.yml), only on the branch `research/edge-q1` or
  when started by hand. The CI of `main` does not run them.

Measured on that commit on the owner's VM, 2026-12-24, before any change:

- `test_lab.py`: 10 tests pass, with Python 3.12.16 and NumPy 2.3.5.
- `bash research/edge/run.sh native`: 96 `SAMPLE` lines, six shapes of 16
  rounds, in 52 s. The error field of each shape is recorded.
- A program written for this run, outside the repository, fingerprints every
  output value of the eight projection methods on six shapes: 48 lines.
- The commands of `probe.sh` on the pinned file already on disk, without
  the download: one run of 3 min 15 s on two cores. Its lines of results are
  those of the published `research/edge/data/probe128.json`, digit for digit.

## Inputs

- The two files, their users listed above, and the [layout rule](../../../CONTRIBUTING.md).
- [check_layout.py](../../../scripts/check_layout.py) and [its test](../../../scripts/tests/test_layout.py).
- [Engineering rules](../../_shared/engineering.md).

## Scope

One slice: the two files under 200 lines, by moving code. Nothing they
compute changes, and nothing that was published is touched.

1. `lab.rs` keeps its name and its place, so that `run.sh`, `probe.sh` and
   `replay.rs` stay as they are. It becomes the entry of a folder
   `research/edge/lab/` of three files: the projection methods, the test case
   with its checks, the synthetic weights. The entry keeps the shapes, the two
   exported functions and the timing loop, and says what each file holds.
2. `model_probe.py` keeps its name and its place. The arithmetic that does
   not depend on the three settings moves to one new file beside it. The
   functions that read the settings stay.
3. The code is moved, not rewritten. The only edits are the visibility of
   what the files now share, the `use`, `mod` and `import` lines.
4. Each workflow also starts on a change of the new files of its program.
5. `check_layout.py` holds no file at its length any more: the exception is
   removed, with the sentence of the layout rule that announced it.

## Acceptance

No scenario changes status. The proofs are mechanical.

| Claim | Proof |
|---|---|
| The split moves code and changes nothing else | a generator that copies ranges of lines of the old files gives exactly the committed files; every line of the old files is taken once |
| The Python functions are the same | the syntax tree of each function is identical before and after, and the set of functions is the same |
| The Rust program computes the same values | the fingerprint of every output value, eight methods on six shapes, is the same before and after; so is the error field of each shape in the output of `run.sh native` |
| The Python program computes the same values | `test_lab.py` passes unchanged; on the pinned file, on the same machine, the lines of results and the captured vectors are identical before and after |
| The Rust replay gives the same result | its line of results on the captured vectors is identical before and after |
| The programs build as before | `run.sh` and `probe.sh` are untouched; the program, the WebAssembly library and the replay compile |
| Their own workflows pass | "Edge Q1 laboratory" and "Edge model sensitivity", started by hand on the branch, pass; the fields that do not depend on timing are compared with a run on `main` started the same way |
| Layout | `check_layout.py`: every code file within 200 lines, none held |

## Out of scope

- Formatting the Rust files of the study with `rustfmt`, or adding them to
  the `lint` job. Their dense style is the author's and they are outside the
  workspace.
- Any change to the measurements in `research/edge/data/`, to the report, to
  the paper or to the branch `research/edge-q1`.
- Renaming, simplifying or correcting anything in the two programs.

## Dependencies

None added. The comparison on the real model uses the pinned file, fetched
earlier into a folder outside the repository, and NumPy 2.3.5 in an isolated
environment, as the study's own instructions ask.
