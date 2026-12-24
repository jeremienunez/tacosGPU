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
