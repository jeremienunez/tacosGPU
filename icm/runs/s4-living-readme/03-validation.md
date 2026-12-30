# A README that follows the repository, checks · 2026-12-30

The five workflow runs of [#70](https://github.com/jeremienunez/tacosGPU/pull/70) passed at `389bb14`.

| Checked | Where | Result |
| --- | --- | --- |
| RD01 to RD07 and the check of the README | [Core correctness](https://github.com/jeremienunez/tacosGPU/actions/runs/52841442688), Linux x86-64 and native ARM64 | Passed |
| W39 to W42 on each push | Same run, Node | Passed |
| Roadmap, unchanged | [Roadmap status](https://github.com/jeremienunez/tacosGPU/actions/runs/52841442791) | Passed |
| README as GitHub renders it | HTML given by its API, against `bc3056c` | Only the intended words differ. No marker shows |

[#68](https://github.com/jeremienunez/tacosGPU/pull/68) was merged into `main` meanwhile.
With it, the check of the README, RD01 to RD07, W39 to W42 and the registry, ICM and
layout checks pass locally. The runs of #70 repeat them after this commit.

## Limits

- The FAQ and the introduction still describe the CLI with the 1.7B file alone. #68 leaves
  its list of files to the owner, and no fact reads that list.
- `--write` was tried on copies of the sources, not yet by a real new measurement.
