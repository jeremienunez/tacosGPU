pass

Delivery review, 2026-12-25, on the commit that adds this record, on top of `f5ebccd`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: six scenarios pass on three architectures and with the minimum Rust version;
  nothing is claimed of a model file, of the reference runtime on real activations, of
  speed, of a browser or of a device.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-004-attention`, published, proposed as
  pull request 18, not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.

Correction of pull request 18, 2026-12-25, on the commit that adds this paragraph.

- What is shipped is named: branch `correction/tg-004-attention/pr-18`, published,
  proposed as [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19) into the feature branch, not merged.
- The status documents say what the [validation record](03-validation.md) shows and no
  more: the three corrections of the review, the tests that failed before them, the
  faults and the sizes that were tried. The part of C01 on sizes past 2^53 is said to
  run on 64-bit machines only. Nothing is claimed of a model file, of the reference
  runtime on real activations, of speed, of a browser or of a device.
- The changelog has a new entry on top with the evidence, why the faults were not seen,
  what is left to the owner, the limits and one next action.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.

Merged, 2026-12-25: pull request 19 into the feature branch as `9309be4`, then pull
request 18 into `main` as `9c958b6`. The validations of pull request 18 passed again
between the two, and CI passed on `main`. Recorded in the first commit of the next branch.
