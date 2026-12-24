# TG-003 delivery — the two programs of the edge study under 200 lines

Branch `feature/tg-003-edge-study-layout`, cut from `main` at `6207280`,
proposed as [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `6b61a64` | records of the merge of pull request 12 |
| `886e38f` | scope of the slice |
| `ae7b3fe` | `lab.rs` as the entry of a folder of three files |
| `89369d9` | the arithmetic of `model_probe.py` in its own file |
| `0ea56a4` | a case of the layout test: no path keeps a length of its own |
| `1ee6c2b` | the exception leaves the layout check and the rule |
| `3b42ff8` | implementation record |
| `24e50f5` | one sentence of the layout rule made exact |

The commit that adds this record carries the validation record, the
evidence and the status updates below.

## Evidence

[Validation record](03-validation.md). Both splits are regenerated from the
old files. The old and the new programs give the same values: 48
fingerprints of the Rust outputs, the 12 lines of results of the probe on
the pinned file and its captured vectors byte for byte, which are also the
figures the study published. The two workflows of the study passed on the
branch, runs [51636603272](https://github.com/jeremienunez/tacosGPU/actions/runs/51636603272) and [51636607326](https://github.com/jeremienunez/tacosGPU/actions/runs/51636607326), with the results of a run on
`main` started at the same minute.

## Status updates

- [TODO](../../../TODO.md): the last box of TG-003 is ticked. TG-003 has no
  open box.
- [Development notes](../../../docs/DEVELOPMENT.md): no file is held at a
  length of its own.
- [Layout rule](../../../CONTRIBUTING.md): the sentence on older code says
  that none is exempt.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [BDD matrix](../../../docs/BDD.md): unchanged. No scenario changes status.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md)
  and in the pull request: the two files keep their names; `lab.rs`
  declares its files with `path` attributes; the new Python file is named
  `model_probe_math.py`; the Rust files of the study stay unformatted and
  outside the `lint` job.
- The published file `holdout.json` cannot be reproduced from today's
  documents, on this branch or on `main`. The study's README says how: go
  back to the commit of the measurement.
- Still open from TG-002, for the owner: the reading of NFR-03, the project
  licence, the target-device metadata, the device and browser baselines.

## Next action

After the owner's review and merge: scope the first slice of TG-004 on its
own branch. The [TODO](../../../TODO.md) lists the operators of the reference
path: embedding, RMSNorm, RoPE, GQA, SwiGLU, softmax and residuals. The scope
chooses the first of them and their deterministic fixtures, checked against
an independent oracle.

## Merged, 2026-12-24

By the owner: [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13) into `main` as `6eb91b7`. Runs on `main` and on the
last head of the pull request: [validation record](03-validation.md#after-the-merge-2026-12-24).
The sentences above that say "not merged" describe the state at the time they
were written.
