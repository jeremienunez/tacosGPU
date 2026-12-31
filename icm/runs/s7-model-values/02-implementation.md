# The bound comes from the file, and one spelling gives any setting

Commits `fb05cfe` (scenarios and tests), `a3f8c8e` (code), `31ba8f1` and `ba8aa2e` (pages), on
`feature/tg-013-model-values` from `eee60f7`.

## What changed

- `crates/tacosgpu-cli/src/budget.rs`: `limits` reads the directory of the 1.7B file, checks it
  against its pinned SHA-256 and returns the limits of a request with the declared context
  length. `with_directory` is the one place that reads and checks that directory; the memory
  plan uses it too.
- `crates/tacosgpu-cli/src/model.rs`: the constant of 2,048 and its `LIMITS` are gone. `OPEN`
  is the limits of a file that cannot say its bound.
- `crates/tacosgpu-cli/src/command.rs`: the command of the 1.7B resolves its request once,
  under the limits of its file when its directory is readable, under `OPEN` otherwise.
- `crates/tacosgpu-cli/src/arguments.rs`: `--set NAME=VALUE`, read before the options. It
  gives the setting to the same request as the option does, so the effect, the trace and the
  refusals are those of the option.
- `crates/tacosgpu-cli/src/usage.rs`: the help text, moved out of `arguments.rs`.
- `scripts/check_literals.py`: a watched entry may be one file. Five files of the command of
  the 1.7B join the watch.
- `scripts/readme/facts.py`: the 2,048-token column of the memory table of the README takes
  its figure from the memory plan, since the command no longer writes it.

## Why this way

One resolution, under the limits of the file, keeps the order of the refusals of the table and
lets the refusal of the bound cite the value of the file. A file that is missing or is not the
pinned one cannot give a bound: with the bound left open, a context of 0 is still refused by
its name and every other context fails where it failed before, when the file is opened, with
the same message and the same code.

`--set` requires a name of the table and never quotes what was written, as every diagnostic
of the crate. A switch takes `on` or `off`. A path that is not UTF-8 goes by its option.

## Tests

| Scenario | Test | On the baseline |
| :--- | :--- | :--- |
| N05 | `crates/tacosgpu-cli/tests/file_bound.rs`, real files | fails: the plan at the declared length is refused by 2,048 |
| N06, N07 | `crates/tacosgpu-cli/tests/set_syntax.rs` | fail: `--set` is an unknown argument |
| N08 | `scripts/tests/test_literals.py` | fails: the files of the 1.7B are not watched |
| L18 | `crates/tacosgpu-cli/tests/dense_unchanged.rs`, real file | fails: the refusal cites 2,048 |
| L19 | none: the scenario stays `@planned` | a test of the command line failed there, then ran 26 minutes on one processor thread without a result on the new code; the owner had it stopped and it is removed |

L15 now skips the three recorded commands that the bound of before refused; L18 holds them.

## Deviations

- Scenario L09 said that the 1.7B keeps its bounds. It now says that it keeps its messages
  and its exit codes and takes its bound in its file. The tests of L01 and L09 expected the
  bound of 2,048 before the file is opened: they expect the bound to wait for the file.
- N08 is held by a Python test, so the registry keeps it `@planned`: `@implemented` means a
  Rust test.
- The help text is exempt from the literals rule, with its reason in the check: it names the
  admitted files and repeats a default of the table to its reader.
- `README.md` was outside the files planned for the slice. Two of its sentences gave the
  bound of 2,048; they are corrected in a commit of their own, `ba8aa2e`.
- The bound and `--set` are one commit of code: both pass through the one entry of the
  command and the one help text.
- L19 has no test in this slice. Its prompt and the record of what llama.cpp adds to it are in
  `fixtures/bonsai-1.7b`, for the GPU path that will prove it. The record keeps the rows of the
  generated steps only, 12 kB instead of 1.2 MB. [The reference page](../../../docs/REFERENCE.md#a-prompt-past-2048-tokens) gives the two
  commands that write it.

## Known limits

- Each command of the 1.7B reads and hashes its directory once more, 5.9 MB: a memory plan
  takes 98 ms instead of 73 ms on the desk computer, mean of 20 commands.
- At the declared length the F32 cache alone takes 7.5 GB; the plan asks for 7.9 GB and says
  so before anything is allocated. No generation was run at that length.
- `crates/tacosgpu-bench/src/bin/generation/main.rs` and `scripts/benchmark_generation.py`
  keep a workload bound of 2,048, and the web module a context of 512.
- The page of the scenarios, `docs/BDD.md`, has no row for the hybrid command line on this
  branch; none was added for these six.

## Validation commands

```bash
cargo test --workspace --locked --offline
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
python3 scripts/check_bdd.py && python3 scripts/check_literals.py && python3 scripts/tests/test_literals.py
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf TACOSGPU_HYBRID_MODELS=/path/outside/models \
  cargo test --release --locked --offline -p tacosgpu-cli --test file_bound --test dense_unchanged \
  --test pinned --test allocation -- --ignored --test-threads=1 bdd_
```
