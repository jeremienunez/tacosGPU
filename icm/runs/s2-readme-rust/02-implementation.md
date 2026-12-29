# TG-006 · README and Rust caller

The [README](../../../README.md) links six badges and moves the shared
[OnePlus control](../../../research/baseline/README.md) before architecture.
Keep the two INT8 comparisons in separate rows. Cross-precision speedups
and sustained rates are outside the evidence. Use the existing details
sections for secondary material and add five FAQ entries. The
[asset notes](../../../docs/assets/readme/ASSETS.md) identify badge sources
and the generated progress branch.

The [Rust integration](../../../README.md#generate-from-rust) uses the
existing `tacosgpu-cli` library via a sibling Cargo package. It reads
the same environment variable and runs the same plain L03 input as
the CLI. The [CLI guide](../../../docs/CLI.md) links back to both paths.

An initial trial of `cargo new ../bonsai-client` from within a disposable
clone caused Cargo 1.81 to add a workspace member with inherited metadata
outside the workspace. Its manifest then failed to parse. The documented
sequence first moves to the parent directory. Verify in a clean clone
that the source manifest stays untouched and the consumer compiles
offline. Check stdout, stderr and the missing-variable failure.

Validate links, Markdown, six badge images and both progress URLs.
Compare the existing CLI shell blocks and local artwork with the base.
Run the [stage checks](../../03_validation/CONTEXT.md). Keep the demo,
generation engine, package metadata and roadmap automation unchanged.
