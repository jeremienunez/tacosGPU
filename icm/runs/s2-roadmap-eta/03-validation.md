# Validation

## Initial branch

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

## Synchronization with main after #35

At `0560f32`, [core CI](https://github.com/jeremienunez/tacosGPU/actions/runs/52125111936)
and [roadmap verification](https://github.com/jeremienunez/tacosGPU/actions/runs/52125112006)
passed. The publication job is intentionally skipped on pull requests.

Integrating `0664a46` from [#35](https://github.com/jeremienunez/tacosGPU/pull/35)
preserved all 44 task IDs, stages and weights. Only `f32-oracle` and
`llama-difference` changed to complete. A01 remains open. Both previews
now show 83/138 points (60%) and “Collecting history”.

The six roadmap tests, BDD (108 mapped, 11 planned), ICM (22 runs),
layout, independent Python oracles and whitespace checks passed locally.
Check the [combined branch](https://github.com/jeremienunez/tacosGPU/pull/36/checks)
before merging. Publication still needs a run on `main`.

## Completion checked after merge, 2026-12-27

The original gate failed pending Rust CI and publication. At `792556a`
[core](https://github.com/jeremienunez/tacosGPU/actions/runs/52125794825) and
[roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52125794805) passed.
On the merge `5937a01`, [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52126638594)
and [publication](https://github.com/jeremienunez/tacosGPU/actions/runs/52126638467)
passed. Both SVGs on `origin/automation/roadmap-status` at `77262ba`
report 83/138 and “Collecting history”.
