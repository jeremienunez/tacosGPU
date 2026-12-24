pass

Delivery review, 2026-12-24, on the commit that adds this record, on top of `24e50f5`.

- The status documents say what the [validation record](03-validation.md)
  shows and no more: the two programs of the study are under 200 lines and
  compute what they computed; nothing is claimed of their speed beyond one
  comparison on one machine; the published measurements are untouched.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-003-edge-study-layout`,
  published, proposed as pull request 13, not merged.
- The changelog has a new entry on top with the evidence, the decisions left
  to the owner and one next action.

Merged, 2026-12-24: pull request 13 into `main` as `6eb91b7`. The delivery
and validation records name the runs.
