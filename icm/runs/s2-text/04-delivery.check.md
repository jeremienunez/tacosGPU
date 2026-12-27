pass

Delivery review, 2026-12-27, on the commit that adds this record, on top of `ee21bd7`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: nine scenarios pass on three architectures and with the minimum Rust version,
  with each table of the classes of characters; one on the real file, on two
  architectures, where it holds which token has the highest score. Nothing is claimed
  of another template, of a token chosen by the engine, of a text generated, of the
  distance of a score to the reference runtime, of speed, of a browser or of a phone.
- The commit changes no code, test, workflow or fixture, and `ee21bd7` before it
  changed none: the evidence is the one of `6ab2487`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-005-text`, published, proposed as
  [pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29), not merged.
- The owner's review of that pull request is named with its four remarks, and none is
  said to be corrected: the correction has its own branch.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.

Correction of pull request 29 (#29), 2026-12-27, on the commit that adds this paragraph,
on top of `dd79aba`.

- The status documents say what the [validation record](03-validation.md#review-of-pull-request-29) shows and no more. The
  context map and the development page no longer say that what the template writes is
  read with its markers.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `dd79aba`. It carries `[skip ci]`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `correction/tg-005-text/pr-29`, published, proposed as
  [pull request 30](https://github.com/jeremienunez/tacosGPU/pull/30) (#30) into `feature/tg-005-text`, not merged.
- The changelog has a new entry on top, the TODO a line for the review and one for the
  merge, the BDD matrix the runs of the new cases of X02, X04 and X06, and the active
  item names the correction.
