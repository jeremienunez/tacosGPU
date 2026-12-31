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

## The web module

Commits on `feature/tg-013-web-context` from `495a934`: `1561b6a` (scenarios W94 to W96 and
their tests), `2e20941` (the context at creation), `5ab207e` (literals), `f3790a1` (Chrome),
`07a495c` (tests of the three bounds left), `fa4782b` (their removal), `91efe4b` (bench),
`48372c2` and `f4036af` (a fault of this slice on WebGPU, its test then its correction),
`cedc397` (Chrome: a generation of 136 tokens compared with the command line).

Commits on `correction/tg-013-web-context/pr-73` from `4826abd`, after the owner refused the
two defaults: `45ee1a4` (W94 reworded and its tests), `be6f0a8` (the module writes no
default), `71b1066` (the tests and scripts run by hand give the context and the quota).

Commits on `correction/tg-013-web-context/pr-73-02` from `8a4aad6`, after the review of
2026-12-31: `ded2605` (the clause of W96 and its tests), `694a17a` (the refusal before the
processor stands in), `6cb2708` (the same in a Chrome worker without JSPI, run by hand).

### What changed

- `crates/tacosgpu-web/src/context.rs`, new: `Rows` holds the tokens of a request and the row
  of the session for one context. `Bonsai::rows(context, budget)` counts them from the file,
  refuses a context outside the file or past the budget, then takes them. `declared_context`
  and `context_bytes` give the bound and the count. `request_bytes` is what one request may
  send: for each token of the context, the longest token of the vocabulary and the header of a
  record.
- `lib.rs`: `CONTEXT`, `MAX_NEW` and `PROMPT_BYTES` are gone. `check_request` takes the
  context. `Failure` gains `InvalidContext` and `UnsupportedContext`. The slice first named
  two defaults there, `DEFAULT_CONTEXT` and `DEFAULT_NEW_TOKENS`; the correction removes them.
- `generation.rs`, `prompt.rs`: a request borrows the rows of the module. The count of 80
  messages is gone.
- `worker.rs`: `choose_context` takes the rows and the request row once, after the file is
  sealed. `request_bytes` answers the page. The correction removes `default_context` and
  `default_new_tokens`: the worker has no value to hand out.
- `resident.rs`, `device.rs`: the context and the request row of the kernels live with the
  device. `admit` refuses any other context.
- `worker.rs`, `web/worker.mjs`, with the second correction: the two binaries of the
  processor export `device_admits`, which answers from `admit` as `choose_context` does in
  the binary of the device. Asked for WebGPU by name, the worker asks the module that would
  stand in before it reads the file, and refuses with `UnsupportedContext` and the name of
  the setting when the kernels do not hold the context.
- `web/index.mjs`, `web/worker.mjs`, `web/gpu/generation.mjs`, `web/index.d.mts`: the option
  `context`, `context` on the module returned, `setting` on a refusal. The page counts neither
  tokens, bytes nor messages. The worker reads the values of the engine once, at creation.
  With the correction `context` is required at creation and `maxNewTokens` with each
  request, on every backend: the page refuses a missing one by its name before a worker
  exists, and the worker refuses a missing context before it fetches anything.
- `web/site/chat/engine.mjs`, `web/standalone/page.mjs`, `web/standalone/measurements.mjs`,
  with the correction: the site gives the context of its own settings, the standalone page
  names its own, and its report says the context that the module took.
- `scripts/build_web.sh`: no `--max-memory` unless `TACOSGPU_WEB_MEMORY_BYTES` is given.
- `research/hybrid/bench/engines/tacosgpu_web.mjs` and `concurrents.json`: the module is
  created with the context of the point and reports the one it took; `fixed_context` is gone.
- `scripts/check_literals.py`: five files of the web crate are watched.

### Why this way

The three refusals are decided in Rust, where the file is read, so the page and the bench say
the same thing as the tests. The rows are taken once at creation: a context that the machine
cannot hold is refused before the first request, by the name of the setting, and a request
never allocates what the context asks.

The bytes of a request follow the rule of the command line, context times the longest token.
A count written here bound the context without saying so: with the pinned vocabulary no text
of more than 65,536 bytes has fewer than 513 tokens, so that bound was silent at 512 tokens
and refused long prompts at any larger context.

The refusal of the second correction sits at the one place where the processor takes the
place of a device asked by name, not in front of each reason to fall back: no JSPI, a
missing file of the device and a failed import all pass there, and a reason added later
will too. The answer comes from `admit`, the one rule of the crate, so no number is written
in the worker. Checking the context before JSPI in `prepare` was not kept: without JSPI the
build must not download the module of the device, which a test holds, and that order would
still let the processor stand in when the files of the device are missing.

### Tests

| Scenario | Test | Before the code |
| :--- | :--- | :--- |
| W94, W95 | `crates/tacosgpu-web/tests/context.rs`, pinned file | do not build: no `Rows`, no `rows`, no default named |
| W96 | `crates/tacosgpu-web/tests/resident.rs` | does not build: no `admit`, no `UnsupportedContext` |
| W06, W09 | `crates/tacosgpu-web/tests/worker.rs` | W06 does not build (`check_request` takes three values); reworded, W06 fails at 65,537 bytes and W09 at 81 messages |
| W95, the build | `web/tests/module.mjs` | fails: the three binaries declare 8,192 pages at most |
| the page | `web/tests/module.mjs` | fails: a message of 65,536 bytes is refused before the worker |
| the worker | `web/tests/context.mjs` | fails: a request past what its context holds is served |
| the device | `web/tests/context.mjs` | fails with `GenerationFailed`: the fault below |
| N08 | `scripts/tests/test_literals.py` | fails: the files of the web crate are not watched |
| W96, before every fallback (`ded2605`) | `web/tests/context.mjs` | on the code of `8a4aad6`: 3 tests fail. Without JSPI, and without the files of the device, a context of 1,024 reaches the processor, which answers `InvalidModel` for the stand-in file instead of `UnsupportedContext`; no binary of the processor exports `device_admits` |
| W94, no default (`45ee1a4`) | `context.rs`, `web/tests/module.mjs`, `web/tests/context.mjs`, `web/tests/api.mts`, `test_literals.py` | on the code of `4826abd`: 12 Node tests fail (the three binaries export the two defaults, the worker asks for them, a missing context is taken), N08 names the two constants, `tsc` refuses the declarations |

### Deviations

- W06 and W09 are reworded, and W95 gains a line: none of the three bounds is written.
- The Rust API of the web crate changes: `generate` and `run` take the rows of a module, and
  `check_request` takes the context. No other crate used them.
- The first test of W06 gave a window one token shorter to a request that does not fill it.
  It was wrong, not the code: corrected in `2e20941`, after the commit of the tests.
- The slice was first delivered with the ceiling of 512 MiB, the 65,536 bytes and the 80
  messages in place. The owner refused it. `07a495c` and `fa4782b` remove them.
- A fault of this slice, found by the short trial of the bench and by no test of the
  repository: the worker asked the module for two values at each request, and on WebGPU the
  module is suspended between two requests. Every WebGPU generation failed from `2e20941` to
  `91efe4b`. `48372c2` reproduces it without a device, `f4036af` corrects it. Nothing was
  pushed in between.
- The line of W95 about the build is held by a Node test, the count by the Rust test.
- Pull request 73 was opened with two defaults named in the web crate, 512 tokens and a quota
  of 128. The owner refused them: no value is written anywhere. W94 is reworded with the same
  ID, and `be6f0a8` removes both. The public API changes again: `context` and `maxNewTokens`
  are required.
- A test of the correction replaced `fetch` and `WebAssembly.instantiate` several times in
  one test and left a stand-in to the next one. It is one test for each case in `be6f0a8`.
- Five scripts of `research/prefill`, outside the files of the slice, created the module
  without a context: `71b1066` gives them 512, one argument each, so that they still run.
- A fault of this slice, kept by the first correction and found by the review of 2026-12-31,
  by no test of the repository: asked for WebGPU by name where JSPI is missing, the worker
  let the processor stand in at the context asked, 1,024 for example. This record listed
  that among its known limits, though W96 forbids any stand-in, and the Node test of W96
  defined JSPI itself, so it never reached that order. `ded2605` reproduces it without a
  device, `694a17a` corrects it. Pull requests 73 and 74 were open with the fault.

### Known limits

- In 32-bit WebAssembly one row holds less than 2 GiB. The session row of this model stops at
  9,359 tokens; the 32,768 of the file are refused by the memory.
- The WebGPU variant holds 512 tokens and a request row of 65,536 bytes, until its plan is
  computed from the file.
- Without JSPI, or without the files of the device, the processor stands in for the WebGPU
  variant at the context of the kernels only. To refuse another one, the worker fetches a
  binary of the processor, 145 kB, and asks it what the device holds: the file of the model
  is not read and nothing is created, but that one download happens before the refusal.
- The tokenizer is rebuilt at each request, as before.
- `PIECE` and `PLACES` stay constants of the output and of the reader of the format, as
  `PLACES` does in the command line. Both can be counted in the file; no slice does it yet.
- The site and the standalone page write what they ask, 512 tokens and a quota of 128, in
  their own settings. The command line has no default configuration yet.

### Validation commands

```sh
cargo test --release --locked --offline -p tacosgpu-web -- --include-ignored --test-threads=1
scripts/build_web.sh && node web/tests/module.mjs && web/tests/limits.sh
node web/tests/browser.mjs artifacts/web
TACOSGPU_CLI=target/release/tacosgpu node web/tests/context-browser.mjs artifacts/web
node web/tests/without-jspi-browser.mjs artifacts/web
HEADED=1 REQUIRE_HARDWARE=1 node web/gpu/tests/generation.mjs artifacts/web
```
