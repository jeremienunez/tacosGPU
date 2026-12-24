pass

Review, 2026-12-24, commit `3fd0e9b` of [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12).

- Required baseline: registry, oracle, ICM and layout checks, the script
  tests, workspace tests, release build, benchmark smoke, WASM32 compilation
  and the WASM32 test run passed in "Core correctness" on x86-64 and native
  ARM64, runs [51631058231](https://github.com/jeremienunez/tacosGPU/actions/runs/51631058231) and [51631134146](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134146). "Real model import" passed on
  both runners, run [51631134046](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134046).
- Scope acceptance: each row of the acceptance table of the [scope](01-scope.md)
  has its proof and its result in the [validation record](03-validation.md).
- Each new check was seen failing before it was trusted: the format check on
  a runner, in [run 51629748381](https://github.com/jeremienunez/tacosGPU/actions/runs/51629748381); the lint check and the minimum-version
  check on a deliberate fault in a copy of the tree.
- The two new jobs passed on the formatted code, with the Clippy of the
  runner, 0.1.100, and with Rust 1.81.0.
- The logs were read, not only the green marks: the lines are quoted in the
  validation record.
- What is claimed of the split and of the format commit was checked by
  regenerating them, not by reading the diff.

Limits of this pass: no timing is compared; the lint job covers the
workspace only and follows the toolchain of the runner; the minimum version
is tested on x86-64 only. The validation record lists what was not run on
the owner's VM and why.
