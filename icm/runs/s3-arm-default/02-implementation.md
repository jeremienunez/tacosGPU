# Native dispatch and per-response helpers

- `7da12cb` adds [borrowed projection strategies](../../../crates/tacosgpu-core/src/block/projection.rs),
  row stripes and an explicit path through blocks, session, output head
  and greedy steps. Existing core entry points retain scalar behavior.
- `ec6e897` applies the [native scheduler](../../../crates/tacosgpu-cli/src/engine/mod.rs)
  in Model::generate and Prepared::run. Each helper receives borrowed
  Q1 stripes and reuses bounded scratch. Startup failure joins any
  helpers before scalar prefill. The core stays allocation-free and no_std.
- `1de71d6` and `f2552bb` cover L06 and GB08–09, the optional thread
  setting, actual execution counts, timing and Python report checks.
  The native request includes startup and teardown. The older lab
  records remain readable. Default selection applies to the actual
  workspace executables, without patching or extracting the sources.

Run cargo test --workspace --locked --offline and the recorded stage
checks. Verify the release binaries on the USB phone with 4 GB RLIMIT_AS,
both without thread flags and with an explicit request. Check the list
against all 128 earlier replayed choices. Preserve the chat EOS case and
report requested and actual parallelism separately.
