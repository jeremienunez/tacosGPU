pass

Delivery review, 2026-12-25, on the commit that adds this record, on top of `ce47318`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: four scenarios pass on three architectures and with the minimum Rust version,
  the fifth on the real file on two architectures. Nothing is claimed of a weight, of a
  computation made with a configuration, of the reference runtime, of speed, of a
  browser or of a device.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `8d81e36`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-005-model-configuration`, published,
  proposed as [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20), not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.

Correction of pull request 20, 2026-12-25, on the commit that adds this paragraph.

- What is shipped is named: branch `correction/tg-005-model-configuration/pr-20`,
  published, proposed as [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) into the feature branch, not merged.
- The status documents say what the [validation record](03-validation.md) shows and no
  more: the four corrections of the review, the tests that failed before them, the two
  optional remarks, the additions of the same kind, the faults that were tried. The
  gain of the search is given for one x86-64 virtual machine, and nothing is claimed of
  an ARM device, of a weight, of a computation made with a configuration, of the
  reference runtime, of speed, of a browser or of a device.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `1647433` on CI and of `036b5cc` for the local run, one test apart.
- The changelog has a new entry on top with the evidence, why the defects were not
  seen, what is left to the owner, the limits and one next action.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.

Review of pull request 21 (#21), 2026-12-25, on the commit that adds this paragraph.

- What is shipped is named: the same branch and pull request 21 (#21), with the commits
  from `822487c` to `04c00b7`. Not merged at this commit; the owner's word for the merge
  is recorded with the three things that he asked before it.
- #21 is named in the TODO, the changelog, the active item and the three records. Rows
  R03 and R04 of the BDD matrix point to [run 51849995450](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995450), on the last commit that
  changes code or a test.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `04c00b7`.
- The changelog has a new entry on top with the evidence, what is left to the owner,
  the limits and one next action.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.

Merged, 2026-12-25: pull request 21 into the feature branch as `62140a2`, then pull
request 20 into `main` as `0ca192e`. The validations of pull request 20 passed again
between the two, and CI passed on `main`. Recorded in the first commit of the next branch.
