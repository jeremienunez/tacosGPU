pass

Delivery review, 2026-12-23, on the commit that adds this record, on top of `c5e5e0e`.

- The status documents say what the [validation record](03-validation.md)
  shows and no more: G01 passed on x86-64 and native ARM64 for the directory
  of the pinned file; tokenizer, inference and devices stay open.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py` and
  `git diff --check` pass.
- What is shipped is named: branch `feature/tg-002-pinned-model`, published,
  proposed as pull request 5, not merged.
- The changelog has a new entry on top with the evidence and one next action.

Review follow-up, 2026-12-23: the correction is prepared for review as
[pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6) into the feature branch, not merged. The delivery
record names its commits and its evidence, and the changelog has a new entry
on top. `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py` and
`git diff --check` pass.

Second round, 2026-12-24: [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6) also carries the refusal
of a directory in the place of a pinned file. The delivery record lists its
commits and the changelog has a new entry on top. `python3 scripts/check_icm.py`,
`python3 scripts/check_bdd.py` and `git diff --check` pass. Still not merged.

Merged, 2026-12-24: pull request 6 into the feature as `5066c04`, then pull
request 5 into `main` as `eb73e04`, after the validations ran again on the
feature branch. The delivery and validation records name the runs.
