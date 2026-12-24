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
