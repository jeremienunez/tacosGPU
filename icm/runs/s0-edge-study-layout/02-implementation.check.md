pass

Review, 2026-12-24, on Linux x86-64, commit `1ee6c2b` plus the record of this
stage.

- Each point of the [scope](01-scope.md) has its change, one commit per
  program, and the two commits of the layout check come after them, the
  test first.
- `python3 scripts/check_layout.py`: 70 code files within 200 lines, tests
  exempt, none held. The six files of the two programs hold between 33 and
  184 lines.
- The test of the layout check, with its new case, fails against the script
  of `main`, which accepted `research/edge/lab.rs` at 201 lines, and passes
  against the script of this branch.
- `python3 scripts/check_bdd.py`: 32 mapped Rust tests, 12 future scenarios,
  44 total, as before.
- Nothing outside the scope moved: the diff against `6207280` is empty under
  `crates/`, `features/`, `fixtures/`, `reference/`, `research/edge/data/`
  and `research/edge/paper/`, and for `run.sh`, `probe.sh`, `replay.rs`,
  `test_lab.py`, `attention.py`, the report and the README of the study.
- The four documents that the probe reads as text, `docs/PO.md`,
  `docs/FORMAT.md`, `docs/BDD.md` and `crates/tacosgpu-core/src/q1.rs`, do
  not differ from `main`: a run on the branch and a run on `main` read the
  same inputs.
- `git diff --check`: clean.

This gate covers structure and review. Compiler, test and platform results
belong to stage 03.
