pass

Delivery review, 2026-12-26, on the commit that adds this record, on top of `e006125`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: six scenarios pass on three architectures and with the minimum Rust version,
  with each table of the classes of characters; one on the real file, on two
  architectures, within a distance to another engine. Nothing is claimed of a text, of
  a conversation, of a token chosen, of the reference runtime, of speed, of a browser
  or of a phone. The bytes of the rows of a text are written as counts.
- The commit changes no code, test, workflow or fixture, and `e006125` before it
  changed none: the evidence is the one of `abd6c8a`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-005-session`, published, proposed as
  [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27), not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.

Correction of pull request 27 (#27), 2026-12-26, on the commit that adds this
paragraph, on top of `ca2bf60`.

- The status documents say what the [validation record](03-validation.md#review-of-pull-request-27-447316b-to-ca2bf60) shows and no more. The
  page of the cache gives the longest row and the contexts of the pinned model that
  have one where a count is 32 bits; S03 holds each figure.
- The commit changes no code, test, workflow or fixture: the evidence is the one of
  `ca2bf60`. It carries `[skip ci]`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `correction/tg-005-session/pr-27`, published,
  proposed as [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28) into `feature/tg-005-session`, not merged.
- The changelog has a new entry on top, the TODO a line for the review, the BDD matrix
  the new cases of S03 and S05 with their run, and the active item names the
  correction.

Merged, 2026-12-27, on the owner's word for both: pull request 28 into the feature
branch as `c5b47c3`, then pull request 27 into `main` as `b84bf96`. The checks of pull
request 27 passed again between the two, read on the feature branch and not replayed
locally, and CI passed on `main`. Recorded in the first commit of the next branch.
