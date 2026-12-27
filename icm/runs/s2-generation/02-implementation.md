# TG-007 implementation

- [Worker](../../../crates/tacosgpu-bench/src/bin/generation/main.rs),
  [timing](../../../crates/tacosgpu-bench/src/timing.rs) and
  [memory](../../../crates/tacosgpu-bench/src/memory.rs) reuse the CLI
  library's checked file and [prepared rows](../../../crates/tacosgpu-cli/src/model.rs).
  One session per process keeps VmHWM attributable. No runtime change
  in core, unsafe code or external crate. One workspace dependency on CLI.
- [Driver](../../../scripts/benchmark_generation.py) and
  [helpers](../../../scripts/generation/) build, deploy over USB, record
  sensors and enforce the requested cap. Cache evidence was tightened
  after the first comparison. Unknown disk residency never certifies a
  cold or warm load. [Reproduction and field definitions](../../../docs/BENCHMARK.md).
- [GB01–04](../../../features/benchmark.feature) map to
  [Rust tests](../../../crates/tacosgpu-bench/tests/generation.rs), GB04
  in the real-model workflow. [Python tests](../../../scripts/tests/test_generation.py)
  check timing consistency, missing readings, partial quality, schedule
  and CSV/JSON round trips. Both CI trigger lists cover the worker.
- The [offline replay](../../../crates/tacosgpu-bench/examples/verify_choices.rs)
  raises the test-only S13 oracle input ceiling from 34 to 288, enough for
  the largest supported fixture and 255 earlier outputs. Check every
  winner separately from the even-sequence task. No new F32 tolerance.

Run the stage baseline plus `python3 scripts/tests/test_generation.py`,
`cargo test --locked --offline -p tacosgpu-bench --example verify_choices`
and `cargo test --release --locked --offline -p tacosgpu-bench --test generation -- --ignored`
with TACOSGPU_BONSAI_GGUF. Retain the physical 4 GB requirement.
