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
