pass

Validation review, 2026-12-24.

[CI run 51680740352](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) passed for `4b04464` with its six jobs, and so did the
[pull-request run](https://github.com/jeremienunez/tacosGPU/actions/runs/51680842878) of the same commit. P01 to P07 pass on x86-64, on native ARM64,
as 32-bit WebAssembly under WASI and with Rust 1.81. On both Linux runners the Python
oracle writes the committed fixture again, line for line.

Slice acceptance, against the [scope](01-scope.md):

- Each scenario of the acceptance table has its test, and each test counts what it
  compared: 47 logarithms, 77 sines and 77 cosines, 38 tables, 2 lines of pairs, 16
  rotations, 4 lookups, 268 lines.
- The scenarios run in the default test run on the three architectures and with the
  minimum Rust version.
- The oracle runs in CI on both Linux runners and its own test alters the fixture.
- The [validation record](03-validation.md) holds the deliberate faults in the Rust code: 103,
  of which 93 are caught and 10 change no result, nine of them by a complete pass over
  the positive 32-bit floats and one by its own reason.
- It also holds the faults in the second writing: 71, of which the oracle stops 67 and
  4 change no line. 8 were written with other lines before the checks required the
  word; the tests that require it came first and failed.
- The checks of the repository are green: registry, oracle, ICM, layout, formatting,
  Clippy, both WASM32 targets.

Where the record says more than the scope asked, it says so: the nearest float is
required on the compared values and is not stated for every float; three logarithms
that are not the nearest float are named.

Not shown by this stage, and not claimed: any result on a model file, any agreement with
the reference runtime on real activations, any speed, any browser or device.
