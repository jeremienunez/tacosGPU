pass

Delivery review, 2026-12-24, on the commit that adds this record, on top of `294ee93`.

- The status documents say what the [validation record](03-validation.md)
  shows and no more: reference tokens and logits recorded from llama.cpp,
  reproduced on x86-64 and within a measured tolerance on native ARM64;
  nothing in the engine compared with them; no scenario closed.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py` and
  `git diff --check` pass.
- What is shipped is named: branch `feature/tg-002-reference-run`, published,
  proposed as pull request 7, not merged.
- The changelog has a new entry on top with the evidence, the decisions left
  to the owner and one next action.
- The CI of this last commit, documents only, is not claimed here: it is
  read on the pull request.

Correction, 2026-12-24, on the commit that adds these lines, on top of `2755e55`:
the correction of pull request 7 is named as shipped for review, branch
`correction/tg-002-reference-run/pr-7`, [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) into the feature
branch, not merged. The status documents say what the validation record
shows. `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py` and
`git diff --check` pass. The changelog has a new entry on top.

Second correction, 2026-12-24. The TODO, changelog and active record now
identify the merge of #8 at `87111bf` and [PR #9](https://github.com/jeremienunez/tacosGPU/pull/9) into the feature.
The BDD, ICM and whitespace checks passed on this documentation update.
The [delivery record](04-delivery.md) points to the feature checks for the final decision.

Merge, 2026-12-24, on the first commit of `feature/tg-002-memory-accounting`.
The records name the merge of [pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9) as `032a7b8` and of
[pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7) into `main` as `e032301`, with the runs on both commits.
One local run is recorded as stopped and is not claimed.
`python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py` and
`git diff --check` pass.
