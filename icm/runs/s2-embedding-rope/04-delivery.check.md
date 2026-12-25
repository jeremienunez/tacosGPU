pass

Delivery review, 2026-12-24, on the commit that adds this record, on top of `4b04464`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: seven scenarios pass on three architectures and with the minimum Rust version;
  nothing is claimed of a model file, of the reference runtime on real activations, of
  speed, of a browser or of a device.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-004-embedding-rope`, published, proposed
  as pull request 16, not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.

Correction of pull request 16, 2026-12-25, on the commit that adds this paragraph, on
top of `e11d5b7`: pass.

- What is shipped for review is named: branch `correction/tg-004-embedding-rope/pr-16`,
  [pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17) into the feature branch, not merged.
- The TODO, the changelog, the BDD matrix and the active record say what the
  [validation record](03-validation.md) shows and no more: the plans that the oracle still
  refuses are counted, and the decision is the owner's.
- The failing run of the tests alone is kept with its number.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.

Merged, 2026-12-25: pull request 17 into the feature branch as `d46cc55`, then pull
request 16 into `main` as `a8f4606`. The validations of pull request 16 passed again
between the two, and CI passed on `main`. Recorded in the first commit of the next branch.
