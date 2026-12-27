# Validation

Local Linux x86-64, Python 3 standard library, Git, based on main ac5414a2
(PR #34). Actual checks:

- `python3 scripts/tests/test_roadmap.py`: six tests passed, including real
  first-parent Git merge and temporary remote publication/idempotence.
- `python3 scripts/roadmap_status.py`: 75/138 weighted points; insufficient
  comparable history, no ETA.
- `python3 scripts/check_bdd.py`: 106 mapped, 11 planned, 117 scenarios.
- `python3 scripts/check_oracle.py`: all independent Python oracle checks passed.
- `python3 scripts/check_layout.py`: passed.
- `python3 scripts/check_icm.py`: 21 work items, valid structure and links;
  the active validation gate is open.
- `git diff --check`: passed.
- Both SVGs rendered using Inkscape and visually inspected at 1200 and 560 px;
  the progress, stage labels and unavailable ETA are readable.

Rust/cargo/rustup are absent from this environment, so workspace test, release
build, WASM and WASI checks could not execute locally. Existing Core correctness
workflow must provide these checks on the PR. The new workflow is not yet
verified by GitHub Actions; publishing against a temporary local remote is not
evidence of GitHub write permissions. Do not mark the validation gate passed
before CI evidence is available. Next: review the PR and CI, then continue S2
independent scalar F32 comparison and physical A01.
