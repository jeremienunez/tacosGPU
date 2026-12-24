pass

Review, 2026-12-24, on Linux x86-64, working tree on `294ee93`.

- `python3 scripts/check_bdd.py`: 27 mapped Rust tests, 12 future scenarios,
  39 total. `git diff --check`: clean. `python3 scripts/check_layout.py`: 52
  code files within 200 lines; the new ones hold 35, 179, 50, 74, 160, 90
  and 111 lines.
- Each row of the scope's expected-tests table has its check: the fetch
  script in `test_fetch_reference_runtime.py`; the stand-in cases in
  `test_reference_outputs.py` and `test_reference_upstream.py`; the C++ file
  of 201 lines in `test_layout.py`; the runs on the real model, the two
  architectures and the upstream programs in the workflow.
- Two of the new checks were seen to fail before their fix: the continuation
  whose choice led by 0.02, refused by the driver on the real model; and the
  stand-in whose logits all move by 0.2, accepted until the mean and the
  deviation had their own tolerance.
- No file under `crates/` differs from `main`: the diff against `eb73e04` is
  empty there. No dependency, no `unsafe`, `Cargo.lock` untouched.
- No weight, full row of logits, personal prompt or credential is added. The
  recorded file holds token ids and summaries; `*.logits` is ignored by Git.
- No scenario changes status: the registry is as on `main`.
- The [deviations](02-implementation.md) are recorded; the tolerance and the
  prompts changed after the first measurement on ARM64, and that history is
  in the validation record.

This gate is structural. The runs on the real model are the validation's.
Next: 03_validation.
