pass

Correction handoff, 2026-12-24. [PR 11](https://github.com/jeremienunez/tacosGPU/pull/11)
targets [PR 10](https://github.com/jeremienunez/tacosGPU/pull/10). The TODO, changelog,
memory guide and BDD matrix reflect the [tested code](03-validation.md#correction-for-pr-10).
This record covers the correction only. The owner retains the merge into `main`.

Delivery review, 2026-12-24, on the commit that adds this record, on top of `76ab6c7`.

- The status documents say what the [validation record](03-validation.md)
  shows and no more: the bytes that the pinned file fixes are counted and
  agree between two independent computations on x86-64 and native ARM64;
  no memory was measured; tokenizer, inference and devices stay open.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-002-memory-accounting`,
  published, proposed as pull request 10, not merged.
- The changelog has a new entry on top with the evidence, the decisions left
  to the owner and one next action.

Merged, 2026-12-24: pull request 11 into the feature as `b097254`, then pull
request 10 into `main` as `51a2846`, after the validations ran again on the
feature branch. The delivery and validation records name the runs.
