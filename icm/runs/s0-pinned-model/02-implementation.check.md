pass

Review, 2026-12-23, on Linux x86-64, working tree on `cf3328f`.

- `python3 scripts/check_bdd.py`: 27 mapped Rust tests, 12 future scenarios,
  39 total. `git diff --check`: clean. `python3 scripts/check_layout.py`: 44
  code files within 200 lines; the three new scripts hold 40, 28 and 147.
- Each row of the scope's expected-tests table has its check: header figures,
  tensors by name, Q1_0 block counts and checksums, metadata pairs and the
  address range of every payload in `bdd_g01`; tokenizer and template equality
  in the reference script; the run without the file and the altered manifests
  in `bdd_g01` and in the workflow.
- No file under `crates/tacosgpu-core/src/` or `crates/tacosgpu-bench/`
  differs from `main`: the diff against `b95dacd` is empty there. No
  dependency, no `unsafe`, `Cargo.lock` untouched.
- No weight, prompt or credential is added. The manifest holds names, shapes,
  positions and checksums.
- G01 is tagged `@implemented`, which in this repository means a matching test
  exists, not that it passed on every platform. The BDD matrix says so.
- The [deviations](02-implementation.md) are recorded and three decisions are
  left open to the owner.

This gate covers structure and review. Compiler, test and platform results
belong to stage 03.
