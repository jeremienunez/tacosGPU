pass

[CI run 51437360015](https://github.com/jeremienunez/tacosGPU/actions/runs/51437360015) passed for `efc96b4` on `ubuntu-24.04`, on native
`ubuntu-24.04-arm` and in `wasm-check`: registry, oracle, ICM, the 26 mapped
tests, release builds and benchmark smoke runs on both architectures, and
WASM32 compilation of the core. The local runs for `c870e3f` in the
[validation record](03-validation.md) add the minimum Rust version, Clippy and
the alteration pass.

Slice acceptance: documented reader API and limits, borrowed ranges, the
independent Q1_0 projection, F32 and F16 size math and typed refusals are all
covered by G02 to G10 on synthetic files. An earlier attempt of this gate, the
same day, was `fail` because ARM64 had not run yet.

G01 stays planned. The gaps listed in the record (no 32-bit test run, WASM32
not executed, no fuzzing) are outside this slice's acceptance.
