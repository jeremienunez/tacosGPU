pass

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
