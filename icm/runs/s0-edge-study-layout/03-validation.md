# TG-003 validation — the two programs of the edge study under 200 lines

Validated commit: `1ee6c2b`, the last one that changes code. The two splits
are `ae7b3fe` and `89369d9`. "Before" is `6207280`, `main`.

## The claims of the scope

| Claim | Proof | Result |
|---|---|---|
| The split moves code and changes nothing else | each generator, run again on the old file | gives exactly the committed files. `lab.rs`: 234 of 239 lines taken once each, the 5 left out are blank. `model_probe.py`: 253 of 267 lines taken, the import of NumPy twice since both files need it, the 14 left out are blank |
| | count of lines of `lab.rs`, old file against new files | the 223 non-blank lines are all found. 4 gained `pub(super)`. Added: 13 lines of module documentation, 3 `mod` lines, 7 `use` lines, 4 attributes on them |
| The Python functions are the same | syntax tree of each function, old file against the two new ones | 13 functions, each with the same tree: 6 stay, 7 move. Of the 21 other statements none is lost. Three are new: the second import of NumPy, the import of the moved names, the description of the new file |
| The Rust program computes the same values | a program outside the repository builds the old and the new code with the flags of `run.sh`, runs the eight methods on six shapes and fingerprints every output value | 48 fingerprints, identical before and after |
| | `bash research/edge/run.sh native` on the VM | 96 `SAMPLE` lines before and after; shape, round and error fields identical on every line |
| The Python program computes the same values | `test_lab.py`, untouched | 10 tests pass before and after |
| | the commands of `probe.sh` on the pinned file, on the VM, before and after | the 12 lines of results are identical, and the 4,975,376 bytes of captured vectors are identical |
| | the same 12 lines against the published `research/edge/data/probe128.json` | every field identical in every digit, before and after: fingerprints, layer statistics, last choices, the seven rows of quality figures |
| The Rust replay gives the same result | its output on those captured vectors | identical before and after: 197 matrices, 725,109 values, four methods |
| The programs build as before | `run.sh` and `probe.sh` untouched; the program, the WebAssembly library and the replay compiled with their commands | each compiles before and after without a warning |
| Their own workflows pass | "Edge Q1 laboratory" on the branch, [51636603272](https://github.com/jeremienunez/tacosGPU/actions/runs/51636603272), and on `main`, [51636594728](https://github.com/jeremienunez/tacosGPU/actions/runs/51636594728) | three jobs passed on each side, details below |
| | "Edge model sensitivity" on the branch, [51636607326](https://github.com/jeremienunez/tacosGPU/actions/runs/51636607326), and on `main`, [51636599089](https://github.com/jeremienunez/tacosGPU/actions/runs/51636599089) | two jobs passed on each side, details below |
| Layout | `python3 scripts/check_layout.py` | 70 code files within 200 lines, tests exempt; no file held |

## What the logs of the study's workflows say

All four runs were started by hand, at the same minute, two on `main` at
`6207280` and two on the branch at `1ee6c2b`. The logs were read and
compared by a script, not taken from the green marks.

"Edge Q1 laboratory", rustc 1.100.1, no compiler warning on either side:

| Job | Machine before / after | `SAMPLE` lines | Error field of the six shapes | Timing, after / before, 48 medians |
|---|---|---|---|---|
| ARM64, native | Neoverse-N2 / Neoverse-N2 | 96 / 96 | identical | median 1.002, from 0.630 to 1.082 |
| x86-64, native | EPYC 9V45 / EPYC 9V45 | 96 / 96 | identical | median 0.983, from 0.848 to 1.016 |
| x86-64, Chrome 158 | Xeon 8573C / EPYC 7763 | 96 / 96 | identical | not comparable: two different processors |

The error fields are also the same on the three platforms and on the VM.

"Edge model sensitivity", Python 3.12.3, NumPy 2.3.5, rustc 1.100.1:

| Job | Lines of results | Before against after |
|---|---|---|
| `--refine` | 2 `CORPUS`, 1 `PROBE`, 3 `LAYER`, 1 `TOP_REFERENCE`, 8 `QUALITY`, 1 `REPLAY` | identical, line for line |
| `--holdout` | the same count of each kind, 16 lines | identical, line for line |

The `CORPUS` lines carry the fingerprints of the documents read, the same on
both sides. The run `--refine` on the branch also gives the published
`research/edge/data/refine.json` in every digit. The run `--holdout` does
not give the published `holdout.json`, on the branch or on `main`: its
inputs differ from those of the publication, and they already did at
`51a2846`, before pull request 12.

## Speed

Asked of the VM only, since the hosted runs use a different machine each
time. The old and the new program, built with the flags of `run.sh`, ran in
turn on one core with nothing else running, twice each.

| Comparison, 48 medians of 32 rounds | Lowest | Median | Highest |
|---|---|---|---|
| new program against old | 0.906 | 1.001 | 1.115 |
| old program against itself, second run against first | 0.925 | 0.999 | 1.188 |

The difference between the two programs is within what one program shows
from one run to the next. This is one shared machine: it shows no change of
speed, and does not prove there is none.

## On the owner's VM

Linux x86-64, Xeon Platinum 8167M, Rust 1.95.0, Python 3.12.16 and NumPy
2.3.5 in an isolated environment, low priority. The probe ran once before and
once after, 3 min 15 s and 3 min 13 s on two cores, 955 MB at most. The
benchmark ran once before and once after through `run.sh`, then twice each
for the speed. The repository checks and the test of the layout check pass.

"Core correctness" passed on `1ee6c2b`, [51636575180](https://github.com/jeremienunez/tacosGPU/actions/runs/51636575180), with its six jobs: the
change touches a script and its test that this workflow runs.

## Limits

- The fingerprints and the published figures compare what the programs
  compute. The timings of the publication are not measured again.
- The old and the new binaries are not identical byte for byte: the names of
  the modules and the places of the checks that can stop the program are
  part of them.
- The comparison on the real model was made on one dataset on the VM, the
  short one, and on the two long ones on the hosted runners. The dataset
  `--long` was not run.
- The fingerprint program and the comparison scripts were written for this
  run and are not in the repository.

## After the merge, 2026-12-24

The owner merged [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13) into `main` as `6eb91b7`. Its tree is the one of
`fafb564`, the head that the pull request validated. On `main`, "Core
correctness" [51638560853](https://github.com/jeremienunez/tacosGPU/actions/runs/51638560853) passed with its six jobs.

On `fafb564`, before the merge: "Core correctness" [51637989997](https://github.com/jeremienunez/tacosGPU/actions/runs/51637989997) and
[51637996997](https://github.com/jeremienunez/tacosGPU/actions/runs/51637996997), six jobs each, all green. The commits after `1ee6c2b` add
documents only. "Real model import" did not start on the branch or on `main`:
no file of its list changed.

The automatic reviewer of the repository did not review this pull request:
it answered that the review quota of the account was used up. No review
other than the owner's took place.
