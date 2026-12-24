# TG-003 delivery — format, lint and minimum version in CI

Branch `feature/tg-003-toolchain-hygiene`, cut from `main` at `51a2846`,
proposed as [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12). Not merged: merging is the owner's decision.

| Commit | Content |
|---|---|
| `711958d` | records of the merge of pull requests 10 and 11 |
| `0f4bd16` | scope of the slice |
| `c372fc8` | the two CI jobs, pushed alone |
| `3b65f18` | the kernel file as a folder of six files |
| `3fd0e9b` | `rustfmt` on the files that predate `rustfmt.toml` |
| `647ad0a` | implementation record |

The commit that adds this record carries the validation record, the CI
evidence and the status updates below.

## Evidence

[Validation record](03-validation.md). The format check failed on a runner
before anything was formatted, in [run 51629748381](https://github.com/jeremienunez/tacosGPU/actions/runs/51629748381). On `3fd0e9b` the six
jobs of "Core correctness" passed, the two new ones included, in runs
[51631058231](https://github.com/jeremienunez/tacosGPU/actions/runs/51631058231) and [51631134146](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134146), and "Real model import" passed in run
[51631134046](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134046). The split and the format commit were checked by regenerating
them.

## Status updates

- [TODO](../../../TODO.md): the boxes "Check formatting and Clippy on a Rust
  runner" and "Establish CI regression gates" are ticked. The box of the
  files over 200 lines is split: the kernel file is ticked, the two files of
  the edge study stay open.
- [Development notes](../../../docs/DEVELOPMENT.md): the formatting rule now
  covers the workspace, the kernel is a folder, the two jobs are described
  and the commands are those of CI.
- [README](../../../README.md): one line of status for the three checks.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [BDD matrix](../../../docs/BDD.md): unchanged. No scenario changes status.

## Open items

- Decisions left to the owner, listed in the [scope gate](01-scope.check.md),
  the [implementation record](02-implementation.md) and the pull request: `lint` follows the toolchain of the runner
  instead of a pinned version; `minimum-rust` tests on x86-64 only; the
  version it installs is read from the workspace manifest.
- The Rust files of the edge study are outside the workspace: `lint` does
  not see them, and they differ from `rustfmt`.
- Still open from TG-002, for the owner: the reading of NFR-03, the project
  licence, the target-device metadata, the device and browser baselines.

## Next action

After the owner's review and merge: the second slice of TG-003, on its own
branch. Bring `research/edge/lab.rs` (239 lines) and
`research/edge/model_probe.py` (267 lines) under 200 lines, with the
evidence of their own workflows that the published data are unchanged.

## Merged, 2026-12-24

By the owner: [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12) into `main` as `6207280`. Runs on `main` and on the
last head of the pull request: [validation record](03-validation.md#after-the-merge-2026-12-24).
The sentences above that say "not merged" describe the state at the time they
were written.
