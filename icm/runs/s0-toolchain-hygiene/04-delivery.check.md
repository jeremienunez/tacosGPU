pass

Delivery review, 2026-12-24, on the commit that adds this record, on top of `647ad0a`.

- The status documents say what the [validation record](03-validation.md)
  shows and no more: formatting, lints and the minimum Rust version are
  checked by CI on the two crates of the workspace; the kernel file is a
  folder of six files and computes what it computed; nothing is claimed of
  speed, and the files of the edge study are not covered.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-003-toolchain-hygiene`,
  published, proposed as pull request 12, not merged.
- The changelog has a new entry on top with the evidence, the decisions left
  to the owner and one next action.

Merged, 2026-12-24: pull request 12 into `main` as `6207280`. The delivery
and validation records name the runs.
