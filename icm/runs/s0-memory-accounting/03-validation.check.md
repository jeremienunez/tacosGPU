pass

Correction review, 2026-12-24, `d649376`. The [before and after results](03-validation.md#correction-for-pr-10)
cover the four findings. M05 passed on Linux x86-64, native ARM64 and WASM32.
M08 passed on both Linux targets with the exact directory boundary. The
reference plan is unchanged. The combined feature requires its own checks.

Review, 2026-12-24, commit `76ab6c7` of [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10).

- Required baseline: registry, oracle, ICM and layout checks, the script
  tests, workspace tests, release build, WASM32 compilation and the WASM32
  test run passed in "Core correctness" on x86-64 and native ARM64, runs
  [51610029589](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029589) and [51609940726](https://github.com/jeremienunez/tacosGPU/actions/runs/51609940726). The same passed locally with Rust
  1.95.0 and 1.81.0, the WASM32 run excepted.
- Scope acceptance: M04 to M07 passed on x86-64, native ARM64 and WASM32.
  M08 passed on the pinned file on x86-64 and native ARM64 in "Real model
  import", run [51610029483](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029483), after failing without the file as required.
- The expected figures of the scope are the ones found, to the byte, by the
  crate on the real file and by the Python script on the reference manifest.
- The logs were read, not only the green marks: the lines are quoted in the
  [validation record](03-validation.md).
- The tests were tested: 27 deliberate faults in the memory code are caught,
  after one survivor led to a new case.

Limits of this pass: the figures are arithmetic, not measured memory. M08
does not run as WASM32. The comparison with the log of llama.cpp was made by
hand, once. Nothing here is evidence of a tokenizer, of inference or of any
device.
