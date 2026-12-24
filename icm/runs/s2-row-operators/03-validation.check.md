pass

Validation review, 2026-12-24.

[CI run 51648216615](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) passed for `d8043f6` with its six jobs, and so did the
[pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51648290234) of the same commit. O01 to O07 pass on x86-64, on native ARM64,
as 32-bit WebAssembly under WASI and with Rust 1.81. On both Linux runners the Python
oracle writes the committed fixture again, line for line.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and each test counts what it
  compared: 38 square roots, 59 exponentials, 14, 5, 10 and 6 cases of rows, 135 lines.
- The scenarios run in the default test run on the three architectures and with the
  minimum Rust version.
- The oracle runs in CI on both Linux runners and its own test alters the fixture.
- The [validation record](03-validation.md) holds the deliberate faults: 57, of which 54 are
  caught and 3 change no result on any 32-bit float.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy, both WASM32 targets.

Not shown by this stage, and not claimed: any result on a model file, any agreement with
the reference runtime on real activations, any speed, any browser or device.

Review fixes, 2026-12-24, commit `f0b811b` of [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15): pass.

- The tests came first and failed: [run 51652351655](https://github.com/jeremienunez/tacosGPU/actions/runs/51652351655) on `6ba2a6f`, red on
  x86-64, on native ARM64, as WASM32 and with Rust 1.81.
- [Run 51653956752](https://github.com/jeremienunez/tacosGPU/actions/runs/51653956752) and the [pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178) passed on `f0b811b`, six jobs
  each, with the tests of `6ba2a6f` unchanged. The oracle writes the same 137 lines on
  both Linux runners; O01 to O07 pass on the three architectures and with Rust 1.81.
- The counts of the acceptance are now 38 square roots, 59 exponentials, 15, 6, 10 and 6
  cases of rows, 137 lines.
- The six faults of the review are refused by the checks, 16 wrong values of 16, and
  from end to end: of seven faults put in the second writing, the reviewed code wrote
  four fixtures; the corrected code writes none.
- The new case of O07 fails on a deliberate fault that the earlier tests let through. The
  same fault in the other row of the gated activation passed too: `1aa7b65` adds its case.
- Evidence and limits: [validation record](03-validation.md), section "Review fixes".

Still not shown, and not claimed: any result on a model file, any agreement with the
reference runtime on real activations, any speed, any browser or device.

Second review, 2026-12-24, commit `318f536` of [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15): pass.

- The tests came first and failed: runs [51657165522](https://github.com/jeremienunez/tacosGPU/actions/runs/51657165522) and [51657175074](https://github.com/jeremienunez/tacosGPU/actions/runs/51657175074) on `5daa974`, red
  on x86-64 and on native ARM64 at the test of the oracle.
- [Run 51657887884](https://github.com/jeremienunez/tacosGPU/actions/runs/51657887884) and the [pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51657892859) passed on `318f536`, six jobs each.
- The two wrong results of the review are refused by the checks and from end to end;
  so are two of the same kind. Thirteen wrong values of thirteen are refused.
- One wrong assertion of the tests is corrected and recorded. The fixture, 137 lines,
  and the crate's source are unchanged.
- Evidence and limits: [validation record](03-validation.md), section "Second review".
