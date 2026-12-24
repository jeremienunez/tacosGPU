pass

Second attempt, 2026-12-23, commits `13b67c0` and `c5e5e0e` of [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5).

- Required baseline: registry, oracle, ICM and layout checks, workspace tests,
  release build, WASM32 compilation and the WASM32 test run passed in
  "Core correctness" on x86-64 and native ARM64, runs [51462764590](https://github.com/jeremienunez/tacosGPU/actions/runs/51462764590)
  and [51463093506](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093506). The same passed locally with Rust 1.95.0 and 1.81.0.
- Scope acceptance: "Real model import" passed on x86-64 and native ARM64,
  runs [51462764724](https://github.com/jeremienunez/tacosGPU/actions/runs/51462764724) and [51463093674](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674). On each runner the fetch
  script enforced the pins, the reference reader reproduced the committed
  manifest, G01 failed without the file and passed on it.
- The logs were read, not only the green marks: the lines are quoted in the
  [validation record](03-validation.md).
- Altered manifests are refused inside the test itself, so that part of the
  acceptance ran on both runners too.

Limits of this pass: G01 covers the directory, the payload checksums, the
scales and the first row of each Q1_0 tensor. It is not evidence of a working
tokenizer, of inference or of any device. G01 does not run as WASM32.

Review follow-up, 2026-12-23, `573ef40` of [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6): the gate
still passes for the corrected scripts. Both regression tests failed before
the fixes and pass after them, locally and in [run 51467807753](https://github.com/jeremienunez/tacosGPU/actions/runs/51467807753) on
x86-64 and native ARM64. "Real model import" passed again on both runners in
[run 51467807791](https://github.com/jeremienunez/tacosGPU/actions/runs/51467807791), with the real download, the reuse without download,
the manifest reproduced and G01. Details in the [validation record](03-validation.md).
The feature's own validations run again once the correction is merged into it.

Second round, 2026-12-24, `7b34c42` of [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6): the gate still
passes. The five directory cases failed before the fix, in CI too (runs
[51469193717](https://github.com/jeremienunez/tacosGPU/actions/runs/51469193717) and [51469184906](https://github.com/jeremienunez/tacosGPU/actions/runs/51469184906)), and pass after it on x86-64 and
native ARM64 in [run 51469380794](https://github.com/jeremienunez/tacosGPU/actions/runs/51469380794). "Real model import" passed on both
runners in [run 51469380856](https://github.com/jeremienunez/tacosGPU/actions/runs/51469380856).

## History

First attempt, 2026-12-23, working tree on `cf3328f`, Linux x86-64. The gate
then read:

> fail: G01 has not run on native ARM64 nor in CI; the branch is not published yet

Everything local had passed. The scope requires G01 on x86-64 and native
ARM64 and a manifest reproduced in CI, and neither workflow had run. The
repair was to publish the branch, open the pull request and read the runs.
