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
