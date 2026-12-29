# TG-006 · Rust integration in the README

The owner requested a clearer entry point for Rust developers after
[#61](https://github.com/jeremienunez/tacosGPU/pull/61), at `b409348`.
Keep the existing identity, progress links and [L03](../../../features/cli.feature)
reference. Leave the demo and runtime untouched.

- Show linked CI, Rust, MIT, ARM64, WASM and WebGPU badges.
  Move representative device results before architecture. Preserve
  measurement conditions and link back to the device evidence.
- Include a real Cargo dependency and generation example using the
  existing [library](../../../crates/tacosgpu-cli/src/lib.rs). Compile
  in an independent package on Rust 1.81 and compare exact output and
  stop reason against the CLI. Check the missing-model path.
- Add a concise FAQ. Collapse secondary material while keeping the
  quick start, constraints and navigation easy to find. Check rendered
  links, both image variants, badges and roadmap totals.
- No new SDK, package publication, device claims, UI change, model files
  in Git, release, scenario changes or extra weighted tasks.
