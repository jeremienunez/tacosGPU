pass

Validation review, 2026-12-25.

[CI run 51788325038](https://github.com/jeremienunez/tacosGPU/actions/runs/51788325038) passed for `f5ebccd` with its six jobs, and so did the
[pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51788412675) of the same commit. C01 to C06 pass on x86-64, on native ARM64,
as 32-bit WebAssembly under WASI and with Rust 1.81. On both Linux runners the Python
oracle writes the committed fixture again, line for line.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and the tests count what they
  compared: 13 scales, 21 cases of the shares and their 101 shares, 18 cases of the
  attention and their 4,154 values, 2 chains, 54 lines.
- The scenarios run in the default test run on the three architectures and with the
  minimum Rust version.
- The oracle runs in CI on both Linux runners and its own test alters the fixture.
- The [validation record](03-validation.md) holds the deliberate faults in the Rust code and
  in the fixture: 88, all caught by a scenario.
- It holds the faults in the second writing, in the exact checks and in the program:
  103, all caught by the test of the oracle, with each part of a compound control
  removed alone. Of the 40 of the second writing, the oracle stops 16 when it is asked
  to write its fixture, 24 change no line and none writes other lines.
- The words of the two earlier slices did not change: their fixtures of 137 and 268
  lines are found again by their oracles and by the Rust tests.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy, both WASM32 targets.

Where the record says more than the scope asked, it says so: 16,466 inputs at the
edges given to the exact checks, of which no right result is refused; the searches for
a value that tells two roundings of an inverse from one. Where it says less, too: one
family of edge inputs was run again with smaller scores after a first run did not end.

Review of pull request 18, 2026-12-25, commit `227831d` of [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19).

[CI run 51802533036](https://github.com/jeremienunez/tacosGPU/actions/runs/51802533036) passed with its six jobs, and so did the
[pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51802952428) of the same commit. The regression tests of the review failed
before the corrections, in [run 51798497248](https://github.com/jeremienunez/tacosGPU/actions/runs/51798497248) for the mask and locally for the rounding.

- Each of the three points of the review was reproduced before it was corrected, and
  each correction is the one that the review writes.
- The fixture did not change: 54 lines, the same SHA-256 written with Python 3.9.25 and
  with Python 3.12.16. The fixtures of the two earlier slices, 137 and 268 lines, are
  found again under both Pythons.
- 15 faults in the corrected Python code fail the test of the oracle under both
  Pythons, and one in the crate fails C01.
- Of 52,289 sizes of a head up to 64 bits, with the sizes next to half way between two
  32-bit floats, the exact check refuses none from the corrected second writing, where
  it refused 918 before.
- The 29 local commands pass, the Python ones under both Pythons.
- Evidence and limits: [validation record](03-validation.md), section "Review of pull request 18".
