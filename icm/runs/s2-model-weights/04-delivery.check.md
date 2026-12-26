pass

Delivery review, 2026-12-26, on the commit that adds this record, on top of `e6f580a`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: three scenarios pass on three architectures and with the minimum Rust version,
  the fourth on the real file on two architectures. Nothing is claimed of a product, of
  a block, of the reference runtime, of speed on a device, of a browser or of a phone.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `78eecb4`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-005-model-weights`, published, proposed
  as [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22), not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.

Review of pull request 22 (#22), 2026-12-26, on the commit that adds this paragraph, on
top of `7c4ee4b`.

- The status documents say what the [validation record](03-validation.md#review-of-pull-request-22-e351646-to-7c4ee4b) shows and no more: the
  script refuses a model of more than 2,000,000 values before it starts its file, on
  x86-64 and ARM64 runners and under three versions of Python. Nothing is claimed of
  the memory that an accepted model takes beyond one measure on one machine.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `7c4ee4b`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `correction/tg-005-model-weights/pr-22`, published,
  proposed as [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23) into `feature/tg-005-model-weights`, not merged.
- The changelog has a new entry on top, the TODO a line for the review, and the active
  item names the correction.

Review of pull request 23 (#23), 2026-12-26, on the commit that adds this paragraph, on
top of `6c25fec`.

- The status documents say what the [validation record](03-validation.md#review-of-pull-request-23-8b13c68-to-6c25fec) shows and no more.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `6c25fec`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: the same branch and the same [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23), not
  merged at this commit; the owner gave his word for the merge once this is done.
- The changelog has a new entry on top, the TODO a line for this review, and the
  description of the pull request names the commit that it corrects.

Merged, 2026-12-26: pull request 23 into the feature branch as `3f03fc1`, then pull
request 22 into `main` as `3a43ec7`. The validations of pull request 22 passed again
between the two, and CI passed on `main`. Recorded in the first commit of the next branch.
