pass

Delivery review, 2026-12-24, on the commit that adds this record, on top of `d8043f6`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: seven scenarios pass on three architectures and with the minimum Rust version;
  nothing is claimed of a model file, of the reference runtime on real activations, of
  speed, of a browser or of a device.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-004-row-operators`, published, proposed
  as pull request 14, not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.

Correction of pull request 14, 2026-12-24, on the commit that adds this paragraph, on
top of `f0b811b`: pass.

- What is shipped for review is named: branch `correction/tg-004-row-operators/pr-14`,
  [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15) into the feature branch, not merged.
- The TODO, the changelog, the BDD matrix and the active record say what the
  [validation record](03-validation.md) shows and no more: the loss under the smallest normal
  float is stated and checked, not removed, and the decision is the owner's.
- The failing run of the tests alone is kept with its number.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.

Second review, 2026-12-24, on the commit that adds this paragraph, on top of `318f536`:
pass. The delivery record names the four commits of the second review; the TODO and
the changelog say what the [validation record](03-validation.md) shows, the wrong assertion of
the tests included. `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
`python3 scripts/check_layout.py` and `git diff --check` pass.

Merged, 2026-12-24: pull request 15 into the feature branch as `b0b496e`, then pull
request 14 into `main` as `f041b0b`. The validations of pull request 14 passed again
between the two, and CI passed on `main`. Recorded in the first commit of the next branch.
