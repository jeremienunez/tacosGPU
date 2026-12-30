# TG-006 · Local CPU command

From [the agreed scope](01-scope.md) on `295fc9d`, `feature/tg-006-cli`
adds the `tacosgpu` executable. The [guide](../../../docs/CLI.md) gives
the build, invocation and expected output. The workspace still has no
external Rust dependencies. The core and benchmark are unchanged.

- `a1ee142` extends the [BDD registry](../../../scripts/check_bdd.py) to
  integration tests across crates. The [regression check](../../../scripts/tests/test_bdd.py)
  covers a missing CLI binding, an ignored model test and a duplicate ID.
- `40df3be` adds [argument validation](../../../crates/tacosgpu-cli/src/arguments.rs)
  before I/O, including standalone help. The [loader](../../../crates/tacosgpu-cli/src/model.rs)
  checks the local file size and SHA-256. A callback keeps the file and
  indices alive while the weights and tokenizer borrow them.
- [Input](../../../crates/tacosgpu-cli/src/input.rs) bounds the two messages
  by one combined byte limit. A count-only call includes template overhead
  before allocating the session. [Output](../../../crates/tacosgpu-cli/src/output.rs)
  decodes one token at a time, flushes complete characters before advancing
  and checks the final write. Optional tracing contains generated IDs only.
- [L01–L02](../../../crates/tacosgpu-cli/tests/command.rs) exercise invalid
  arguments, bounded reads, UTF-8 fragments and writer failures.
  [L03–L05](../../../crates/tacosgpu-cli/tests/pinned.rs) check prompt
  IDs in the harness, drop that GGUF, then pass only text and file paths
  to the executable. A fourth pinned test checks invalid stdin with a
  verified model. The expected IDs come from the reference records.
- `719cb6d` runs the CLI suite serially after X10 and S12 in
  [model CI](../../../.github/workflows/model.yml). The job timeout is
  25 minutes to accommodate the extra full-model runs. The
  [path check](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py) now follows
  Cargo's selected package. The [command check](../../../scripts/tests/test_model_text_commands.py)
  rejects filtered, skipped and parallel examples for both suites.

Run the [stage checks](../../03_validation/CONTEXT.md), the CLI commands
in the guide and the workflow checks above. Native ARM64 execution,
independent F32 logit tolerances and the physical device trial have
separate evidence requirements.
