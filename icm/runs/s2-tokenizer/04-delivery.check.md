pass

Delivery review, 2026-12-26, on the commit that adds this record, on top of `3229d33`.

- The status documents say what the [validation record](03-validation.md) shows and no
  more: nine scenarios pass on three architectures and with the minimum Rust version,
  with each table; one on the real file and one on the campaign of the owner's study,
  on two architectures, with each table. Nothing is claimed of a conversation written
  by a template, of a text given in parts, of a text put back together, of the
  tokenizer of the publisher, of speed on a device, of a browser or of a phone. The
  measures made once are written as such.
- The commit changes no code, test, workflow or fixture, and `3229d33` before it
  changed none: the evidence is the one of `8410d36`.
- `python3 scripts/check_icm.py`, `python3 scripts/check_bdd.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.
- What is shipped is named: branch `feature/tg-005-tokenizer`, published, proposed as
  [pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26), not merged.
- The changelog has a new entry on top with the evidence, the decisions left to the
  owner, the limits and one next action.
- One decision is the owner's before anything else is built on it: the licence of this
  project, with records that derive from llama.cpp, from Unicode data and from his
  study.

Merged, 2026-12-26: pull request 26 into `main` as `fbc3634`, by the owner, without a
remark. CI passed on `main`, in the three workflows. Recorded in the first commit of
the next branch.
