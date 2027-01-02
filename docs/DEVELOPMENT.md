# Development

## Current entry points

Start with the [contribution guide](../CONTRIBUTING.md), the
[agent workflow](../icm/CONTEXT.md) and the [device matrix](DEVICES.md).
Use [native dispatch](NATIVE.md), [the browser worker](WEB.md) and
[resident WebGPU](WEBGPU_GENERATION.md) for the standard 1.7B paths.
The [optional GPU profiles](../research/prefill/README.md) require
explicit builds. The [larger model report](../research/scaling/README.md)
documents an external experiment. It adds no hybrid runtime to the workspace.

## Engineering decisions

- Name selected by PO: TacosGPU. The public repository is jeremienunez/tacosGPU. TacosGPU uses the [MIT License](../LICENSE).
  See [licensing and attribution](LICENSING.md) for the scope of the decision
  and the components with separate terms.
- Rust 1.81+, edition 2021, no runtime dependency for core, no unsafe in initial slice.
- Internal weight formats intentionally separate from model file formats. Q1Matrix handles the interleaved Q1_0 payload. `Gguf` validates a GGUF v3 directory and locates payloads ([contract](GGUF.md)).
- The GGUF reader keeps its own `GgufError`, takes its index from the caller instead of allocating, and requires the back-to-back tensor layout upstream writes. It accepts a restricted subset on purpose: version 3, little-endian, F32, F16 and Q1_0.
- `rustfmt.toml` sets `use_small_heuristics = "Max"`, the closest to the existing dense style. Every Rust file of the workspace follows it since TG-003, and CI refuses one that does not. The Rust files of the [edge study](../research/edge/) are outside the workspace: the check does not cover them.
- CI runs the core tests as `wasm32-wasip1` under Node.js to cover a 32-bit `usize`. [wasi_runner.mjs](../scripts/wasi_runner.mjs) gives the test program no directory and no environment. Node.js is given `--no-incremental-marking`: Node.js 22.23.5, the one of the CI runner, stops with SIGSEGV when its garbage collector starts marking while a WASM program holds more than about 32 MB, and scenario X06 holds a text of 76,695,845 letters there. A program that only holds such a text, with nothing of the engine, stops the same way. With the option it runs; Node.js 26.15.1 runs it with or without.
- A code file holds at most 200 lines, very long test files excepted; [check_layout.py](../scripts/check_layout.py) refuses a longer one. The GGUF reader is a folder of eleven files for that reason, and the synthetic kernels a [folder of six](../crates/tacosgpu-core/src/matrix/mod.rs). No file is held at a length of its own: the two programs of the edge study that were over the limit were split by moving code in the second slice of TG-003, and [their record](../icm/runs/s0-edge-study-layout/03-validation.md) shows that they compute the same values. CI runs the check on both Linux runners.
- The real model is [pinned](MODEL.md) by revision, size and SHA-256 and stays outside Git. The reference for its directory is the GGUF reader of llama.cpp (`gguf-py`) at a pinned revision, not a runtime build. The reference writes a small text manifest that is committed; scenario G01 compares the Rust reader with it. The G01 test is ignored by default and run by its own workflow, [started by hand](#what-the-hosted-checks-run).
- The runtime of llama.cpp, at the same pinned revision, is the [reference for tokens and logits](REFERENCE.md). It is built from `reference/`, in C++, outside the Rust workspace and never linked to the engine, and run by its own workflow on Linux x86-64 and native ARM64. The recorded file uses 32-bit floats for the attention, not the 16-bit default of the runtime. The runtime rounds activations to 8 bits before each product with Q1_0 weights, so its own logits differ between the two architectures; the tolerance and the lead required of a recorded greedy choice are sized on that measurement and serve that comparison only. The thresholds of the engine are defined apart, in TG-006, against an independent scalar F32 oracle.
- The bytes that a model file fixes are [counted from its directory](MEMORY.md): weights, scales, stored tokenizer, one row of logits and the KV cache at a chosen context. Scratch, staging and margin are not in the file: the caller must state them, and `WorkingBytes` has no default value for that reason. Only a dense Qwen3 directory is accepted and its keys must be present; the defaults of llama.cpp for absent keys are not reproduced. The memory code is a folder of nine files, each named after what it holds.
- Three checks that were made by hand are jobs of [CI](../.github/workflows/ci.yml) since TG-003. `lint` runs `cargo fmt --all --check`, then Clippy on every target with warnings as errors; both steps always run. It uses the toolchain of the runner, as the other jobs do, so a new Rust release can add a lint and turn it red on an unrelated change. `minimum-rust` reads `rust-version` from the workspace manifest, installs that toolchain and runs the workspace tests with it, on x86-64 only.
- The [operators of the reference path](OPERATORS.md) work in 32-bit floats, one value at a time and in place. They follow the scalar code of llama.cpp at the pinned revision, operation for operation, and refuse non-finite values as the 1-bit products do. The core has its own square root and exponential: Rust has neither without the standard library, and a dependency is excluded. Both use only operations that IEEE 754 defines to the last bit, so the expected results are recorded as 32-bit words and must be the same on x86-64, ARM64 and WASM32. A Python oracle writes those words from the definitions, with no Rust code, and checks each against exact arithmetic; CI has it reproduce the committed fixture on both Linux runners. Following the reference's order has a cost, found by the owner's review of pull request 14: an intermediate value that falls under the smallest normal float, about 1.2e-38, is rounded before the gain multiplies it, and its digits are lost. The page states that loss and the oracle checks it; the order is kept.
- The [embedding lookup and the rotary positions](POSITIONS.md) are built the same way: the scalar operations of llama.cpp at the pinned revision, a logarithm, a sine and a cosine of the core's own, expected 32-bit words from a second Python oracle. The quarter turns of an angle are counted on whole numbers of 128 digits, so that the largest float is reduced as exactly as a small one. A plan holds what the model file fixes (head, frequency base, extension); the caller owns the table of each position. The pinned model uses extended positions (YaRN, factor 4): its plan is on the page. No value of the reference runtime is compared yet.
- The [grouped-query attention](ATTENTION.md) is built the same way, for one token over the tokens that it sees: the scalar operations of llama.cpp at the pinned revision on its path with 32-bit keys and values, expected 32-bit words from a third Python oracle. A sum of products adds 32-bit products in order in a 64-bit sum that is rounded once; the square root and the softmax are those of the first slice. The caller owns the rows of queries, keys and values and gives only the tokens that may be seen: that choice is the causal mask. The builds of the runtime use vector code with another order of additions, so no value of the reference runtime is compared yet.
- The [configuration of a model](CONFIGURATION.md) is read from the directory of its file alone, before any weight. Every key is required with one type, as for the memory plan: the defaults of llama.cpp are not reproduced. The reader fails closed on what it does not read: a key of the `qwen3.` family or of the `prism.` family that is not in its list, and a tensor that is not one of the 13 sorts that the reference runtime creates for a dense Qwen3, give no configuration. A configuration cannot be written by hand, so the two plans that drive the computation are those of a checked file. A second writing in Python, from the reference manifest, gives the expected lines; a small model with a different size in each place shows a dimension taken for another, which the pinned model, 2048 in four places, would hide.
- The [weights of a model](WEIGHTS.md) are views of the bytes of its file: a 1-bit table as the `Q1Matrix` that the lookup of tokens takes, gains as 32-bit floats written into a row of the caller. Nothing is copied. They are read after the configuration and keep it; every payload must be whole, then every scale and every gain finite, once, at reading. A block is then found by the names of its eleven tensors, without a weight being read. A second writing in Python builds the file of the small model and records what each view must hold; on the pinned file every weight is held against the checksums of the reference reader. No table is multiplied through its view yet.
- [One token goes through one block](BLOCK.md) with these weights. The product of a 1-bit table by a row adds 32-bit products in column order in a 64-bit sum that is rounded once, as the attention adds a sum of products and as the scalar code of llama.cpp does: the crate has one way to add. A block takes the state of a token, its position, the rows of keys and values of the tokens that it sees and one working row whose length the configuration gives; it allocates nothing and takes its figures from the configuration that came with its weights. The order of its steps was read in llama.cpp at the pinned revision and in the NumPy reference of BitGPU at a pinned revision. A second writing in Python records every word for a small model. On the pinned file the first block is compared with the values that BitGPU keeps for 12 tokens: the two engines add in other orders, so the test holds a distance, 0.0001, and not the words. The scripts refuse the pinned model; the workflow of the real model fetches three files of BitGPU at the pinned revision to rebuild the record.
- The [tokenizer](TOKENIZER.md) of a file gives the tokens of the reference runtime for a text, and the bytes of a token. The lists stay in the file; the caller lends a row that is kept to search them, a row for the reading and a working row for the merges. The markers of a text are read in one of three ways, and what a person typed can be read with none. The cut into pieces reads the class of a character in one of two tables, the standard one or a tiny one behind a feature, both written from a record of the reference runtime. Every expected token and every expected end of a piece comes from a program of llama.cpp at the pinned revision; the owner's study of 2026-12-26 gave the tables, the texts and a campaign of 133,481 texts. The text of several tokens put back together and the template of a conversation are left to the session.
- [The tokens of a text go through every block](SESSION.md) in a cache. The cache is cut in one row that the caller lends: the configuration gives its length for a context, the count of the memory plan in 32-bit values, so the memory of a text is known before its first token. One call writes the state of a token from the table of tokens and takes it through each block, at the position that the count of tokens held gives. A full cache refuses the next token with its context: nothing slides and nothing is dropped. A refused token leaves the tokens held as they were. A second writing in Python chains the mirrors of a block for two texts on the small model; on the pinned file the scores of 12 tokens after the 28 blocks are compared with those that BitGPU keeps, within 0.0002. It takes numbers of tokens and chooses none.
- [A text goes through the model](TEXT.md) as a conversation. The chat template that the pinned file stores is known by its SHA-256, computed by the crate; the engine does not run it and writes its layout for messages that are plain texts, part by part: its four markers are written by the tokens that the vocabulary gives for them, and the roles, the new lines and what a message holds are read as text, so a marker that a person typed is never the token of a turn. The two cases that the template writes otherwise are refused. A text that arrives in parts is joined in a row that the caller lends before it is cut, and the bytes of the tokens that come out are held until a character is whole. No row is shortened: a row that is too short refuses with the length that it needs. Every expected token is one that llama.cpp gives at the pinned revision when it runs the template, through a short program built with it; on the pinned file a conversation of two messages gives the 33 tokens of the reference run, then its whole answer. X10 feeds the recorded answer back to the model.
- [Greedy generation](GENERATION.md) selects the next ID in the engine. S12 checks both the eight-token continuation and the answer followed by EOS. Run X10 and S12 serially to keep one model copy in memory.
- [Native dispatch](NATIVE.md) lives in the CLI library. The no_std core takes borrowed projection strategies. Exercise the automatic path and the explicit scalar override separately and check the reported helper counts.
- The [local CLI](CLI.md) uses the same model for process tests L03–L05. Run the pinned CLI suite separately with one test thread. L01–L02 run offline in the default workspace suite.
- Keep the synthetic bit-plane microbenchmark separate from model
  throughput. The CLI detects NEON at runtime and the browser selects a
  SIMD or scalar worker. See [CPU measurements](DEVICES.md#cpu-generation)
  for the tested settings and limits.
- Do not prematurely build a general tensor framework. Prioritize a correct vertical model slice.

## What the hosted checks run

A hosted runner is a small machine, and a slower one on some days. A step that takes a
model through its blocks is long there. The `test` job of pull request 68
[stopped at its ten minutes](https://github.com/jeremienunez/tacosGPU/actions/runs/52839942647) on one runner, with every test passed, and passed
in 590 seconds when started again. The owner, on 2026-12-30: the hosted checks are not
made for inference.

So no workflow that starts by itself, on a push, on a pull request or at a set time,
runs a model. Those build, lint, run the tests of the engine, whose small models are
built in memory, and check the repository. Five workflows run a model and start by
hand only:

| Workflow | What it runs |
| --- | --- |
| [Real model import](../.github/workflows/model.yml) | The reader, the engine, the command line and the native measures on the 248 MB file, on x86-64 and ARM64 |
| [Reference runtime](../.github/workflows/reference.yml) | llama.cpp, built, on the same file: outputs, tokens, conversations, the campaign of the tokenizer |
| [Home page with the real model](../.github/workflows/site-model.yml) | The built page in Chrome with that file, and the worker tests on it |
| [Small model references](../.github/workflows/small-models.yml) | The Python references of a block, of a session, of the generation and of the hybrid graph, against their records |
| [Edge model sensitivity](../.github/workflows/edge-probe.yml) | The probe of the edge study on that file |

`gh workflow run model.yml --ref <branch>` starts one on a branch. The same commands,
[below](#commands), run on a machine of ours. What one of them checks is not checked on
a model until someone does one or the other: a pull request that changes it says
which, and where the result is. [A test](../scripts/tests/test_workflow_models.py)
holds the rule for every workflow and says what counts as running a model.

The [program of a graphics card](NATIVE_CARD.md) is outside the workspace, with crates from elsewhere.
The job `native-gpu` runs [one script](../ci/native-card.sh): its form, its lints, and a build
with the oldest Rust that it declares. A hosted machine has no graphics card, so no test of it runs
there.

The page in Chrome went with the model: [one script](../web/tests/site-browser.mjs)
holds its layout, its motion and its talk with the real file. Its checks that need no
model are not cut out of it yet.

## Commands

Each step of the hosted checks calls one script of [ci/](../ci/README.md), which runs the
same way on a machine of ours. The commands below are the ones behind them, with those that
need a model or a toolchain of their own.

```sh
python3 scripts/check_bdd.py
python3 scripts/tests/test_native_generation.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
python3 scripts/check_dependencies.py
python3 scripts/check_conjectures.py
python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv
python3 scripts/tests/test_operator_oracle.py
python3 scripts/position_oracle.py --check fixtures/positions/rotary_positions.tsv
python3 scripts/tests/test_position_oracle.py
python3 scripts/attention_oracle.py --check fixtures/attention/grouped_attention.tsv
python3 scripts/tests/test_attention_oracle.py
python3 scripts/model_configuration.py --check fixtures/bonsai-1.7b/configuration.tsv
python3 scripts/model_configuration.py --manifest fixtures/configuration/small_manifest.tsv \
  --check fixtures/configuration/small_model.tsv
python3 scripts/tests/test_model_configuration.py
python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv
python3 scripts/tests/test_model_weights.py
python3 scripts/model_block.py --check fixtures/block/small_block.tsv
python3 scripts/tests/test_model_block.py
python3 scripts/tests/test_block_reference.py
python3 scripts/model_session.py --check fixtures/session/small_session.tsv
python3 scripts/generation_scores.py --check
python3 scripts/tests/test_model_session.py
python3 scripts/tests/test_session_reference.py
python3 scripts/tests/test_workflow_models.py
python3 scripts/tests/test_model_text_commands.py
python3 scripts/tokenizer_table.py --check
python3 scripts/tests/test_tokenizer_table.py
python3 scripts/tests/test_reference_classes.py
python3 scripts/tests/test_reference_tokens.py
python3 scripts/tests/test_reference_pieces.py
python3 scripts/tests/test_reference_chat.py
python3 scripts/text_fingerprints.py --check fixtures/text/fingerprints.tsv
python3 scripts/tests/test_text_fingerprints.py
cargo test --workspace --locked --offline
cargo test --locked --offline -p tacosgpu-core --features tiny-character-table
cargo build --workspace --release --locked --offline
cargo run --release --locked --offline -p tacosgpu-bench --bin pieces
cargo run --release --locked --offline -p tacosgpu-core --example gguf_directory -- model.gguf
bash scripts/fetch_pinned_model.sh /path/outside/bonsai
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model -- --ignored
python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_memory -- --ignored
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_configuration -- --ignored
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_weights -- --ignored
python3 scripts/block_reference.py --from /path/outside/bitgpu/test-fixtures/forward-1.7b-gguf \
  --check fixtures/bonsai-1.7b/first_block.tsv
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_block -- --ignored
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_tokenizer -- --ignored
python3 scripts/session_reference.py --from /path/outside/bitgpu/test-fixtures/forward-1.7b-gguf \
  --check fixtures/bonsai-1.7b/all_blocks.tsv
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_session -- --ignored
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_text -- --ignored --nocapture --test-threads=1
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_logits -- --ignored --nocapture --test-threads=1
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
rustup toolchain install 1.81 --profile minimal
cargo +1.81 test --workspace --locked --offline
rustup target add aarch64-unknown-linux-gnu wasm32-unknown-unknown
cargo check -p tacosgpu-core --target aarch64-unknown-linux-gnu
cargo check -p tacosgpu-core --target wasm32-unknown-unknown
rustup target add wasm32-wasip1
CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-incremental-marking $PWD/scripts/wasi_runner.mjs" \
  cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
```

The commands of the reference run need CMake and a C++ compiler; they are on the [reference page](REFERENCE.md). Rust checks, fmt and clippy need an installed Rust toolchain. The Linux jobs exercise ARM64 and x86-64. One WASM job checks compilation for `wasm32-unknown-unknown`. Another runs the core tests as `wasm32-wasip1` under Node.js, outside any browser. Mobile operation requires device tests. Do not put Rust tests in green status until the actual cargo suite passes. [Baseline CI](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847) passed at `5c45f09`. Formatting, lints and the minimum Rust version are checked by CI since TG-003; the [record of that run](../icm/runs/s0-toolchain-hygiene/03-validation.md) holds the evidence. Follow the [ICM stage gates](../icm/CONTEXT.md) and [agent changelog](../CHANGELOG.md).

## Development priorities

Follow the [current backlog](../TODO.md#current-work), [product requirements](PO.md)
and [device scenarios](../features/roadmap.feature). The following guides
describe the executable paths and the evidence expected for changes.

- Check the [pinned model](MODEL.md), [reference run](REFERENCE.md) and
  [logit limits](LOGITS.md) before changing arithmetic.
- Compare the [native ARM64 path](NATIVE.md) with the scalar reference
  and measure the complete response as well as individual kernels.
- Test the [WASM worker](WEB.md), [WebGPU decoder](WEBGPU_GENERATION.md)
  and offline page with their real inputs. Report the adapter and fallback.
- Run `python3 scripts/tests/test_license.py` after changing package metadata.
  Keep [notices](../THIRD_PARTY_NOTICES) current when adding third-party material.

Performance claims need reproducible data and explicit limitations.
