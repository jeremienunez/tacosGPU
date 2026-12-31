# The bound read in the file and `--set`, local checks · 2026-12-31

Run on the desk computer, Linux x86-64 (kernel 7.0.0-48), Rust 1.100.1, with nothing else
measuring on the machine. The code is that of `a3f8c8e`; the checks of the whole repository ran
again at `b77c1b3`, after the merge of `feature/tg-017-conjecture-tree`, which changes no file
under `crates/`.

## Seen failing first

On the tree of `fb05cfe`, the scenarios and their tests over the code of the baseline `eee60f7`:

| Test | Result |
| :--- | :--- |
| N06, N07 (`set_syntax`) | fail: `--set` is refused as an unknown argument |
| L01, L09 (changed expectation) | fail: the refusal cites `1..=2048` before the file is opened |
| N05 (`file_bound`, real 1.7B file) | fails: the plan at 32,768 is refused by `1..=2048` |
| L18 (`dense_unchanged`, real file) | fails: the refusal cites `1..=2048` |
| L19 (a test of the command line on the real file, since removed) | fails: a context of 2,598 is refused |
| N08 (`test_literals.py`) | fails: the files of the 1.7B command are not watched |

## Results

| Command | Result |
| :--- | :--- |
| `cargo test --workspace --locked --offline` | 201 passed, 34 ignored (they need a model file) |
| `cargo test --locked --offline -p tacosgpu-bench --example prompt_scores` | pass |
| `cargo test --locked --offline -p tacosgpu-core --features tiny-character-table` | pass |
| `cargo build --workspace --release --locked --offline` | pass |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | pass, with the clippy of Rust 1.100.1 |
| the 49 `python3` steps of the hosted workflow, `check_conjectures.py` among them | pass |
| `cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown` | pass |
| `scripts/build_gpu.sh`, `node web/gpu/tests/module.mjs`, the `tiles` test under WASI | pass |
| `scripts/build_web.sh`, `node web/tests/module.mjs` | pass |

On the real files, in release, one test at a time:

| Scenario | What ran | Result |
| :--- | :--- | :--- |
| N05 | the pinned 1.7B file and the hybrid files beside it: the plan at the declared length, a budget one byte short, one context more | pass |
| L15 | every recorded command of the 1.7B but the three refusals of the bound of before | pass, byte for byte |
| L18 | these three: two refusals that now cite 32,768, and a context of 2,049 that gives what an empty input gave | pass |
| L03, L04, L05, M11, M12 | the pinned tests of the 1.7B that the branch already had | pass |

L19 is not part of these results. Its reference is llama.cpp at the pinned revision, built for the processor only, on the
same file. It adds four tokens, 220, 17, 15 and 16, and each leads the next candidate by 8.2 to
13.0, against a margin of 1.0 for a close choice. What the engine adds to that prompt is not
known: a run on one processor thread was stopped after 26 minutes, on the owner's word.

By hand on the real file: the plan at 32,768 asks for 7,897,910,456 bytes; 32,769 is refused
with `expected --context 1..=32768`; `--set context=4096 --set memory-plan=on` prints the plan
of 4,096; `--set contxt=4096` is refused with `--set: unknown setting`.

## Replay of the hosted workflow

Before the pull request, at `b69c134`: every `run` step of `ci.yml`, job by job, with the
environment of the workflow. The steps that install a tool are skipped; the tools were there.

| Job | Result |
| :--- | :--- |
| `test` | 59 steps pass; `cargo test --workspace`: 201 passed, 33 ignored (L19 has no test any more) |
| `lint` | pass, with the clippy of Rust 1.100.1 |
| `minimum-rust` | pass with cargo 1.81.0, both feature sets |
| `gpu-plan`, `wasm-check` | pass, the build and the tests of the standalone page included |
| `wasm-test` | pass: 162 tests of the core under `wasm32-wasip1` with each feature set, the web worker and the resident session |

## Not run

- L19. A generation past 2,048 positions is not proven on the 1.7B file. The owner does not
  want that proof computed on a processor alone: the scenario stays `@planned` and is owed on
  a GPU path.
- The hosted runners, before the pull request.
- An ARM64 build and a phone. The change is in the arguments and in one more read of the
  directory; the kernels are untouched.
- A generation at the declared length of 32,768 tokens: its plan asks for 7.9 GB.

## Limits

One machine, one run of each command.

## The web module

Run on the desk computer on 2026-12-31: Linux x86-64 (kernel 7.0.0-48), Rust 1.100.1, Node
24.15.0, Google Chrome 159.0.8154.112, an NVIDIA GeForce RTX 5070 Ti Laptop card. The pinned
file is the admitted one (SHA-256 `3d7c6c90…f7e3`). The code is that of `f4036af`; the Chrome
test of the context is the one of `cedc397`. No campaign of the bench ran on the machine.

The owner then refused the two defaults of that code. What follows first is the record of
`f4036af`, kept as it was run; [the correction](#the-correction-of-pull-request-73) has its
own results, on the code of `71b1066`, and they are the ones that hold.

### Seen failing first

| Tests | On | Result |
| :--- | :--- | :--- |
| W94, W95, W96 and the changed W06 (`1561b6a`) | the code of `495a934` | do not build: no `Rows`, no `rows`, no `admit`, no default named, `check_request` takes three values |
| W06 reworded | the tree of `07a495c`, built apart | fails: 65,537 bytes are refused with `InvalidPrompt` |
| W09 reworded | the same tree | fails: 81 messages are refused |
| the three binaries | the same tree and its build | fail: each declares 8,192 pages at most, where none is expected |
| the page | the same build | fails: a message of 65,536 bytes is refused before the worker |
| the worker | the same build | fails: a request past what its context holds is served |
| the device (`48372c2`) | the build of `91efe4b` | fails with `GenerationFailed` |
| N08 | the literals check of `495a934` | fails: the files of the web crate are not watched |

The tests of `495a934` passed on the pinned file before anything changed: W06, W08, W09 and
the two pinned generations of the web crate.

### Results

| Command | Result |
| :--- | :--- |
| `cargo test --release --locked --offline -p tacosgpu-web -- --include-ignored --test-threads=1`, pinned file | W94, W95, W96, W06, W08, W09 and the two pinned generations pass, 1 min 28 s |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | pass |
| `cargo check --locked --offline -p tacosgpu-web --all-targets` with Rust 1.81.0 | pass |
| `scripts/build_web.sh`, `node web/tests/module.mjs` | 15 tests pass: the three binaries declare no maximum |
| `web/tests/limits.sh` | pass: a cap given to the build is declared and held |
| `tsc --strict --noEmit --target es2022 --module nodenext web/tests/api.mts` | pass |
| `python3 research/hybrid/bench/tests.py` | 32 scenarios pass |

### In Chrome, on the pinned file

| What ran | Result |
| :--- | :--- |
| `node web/tests/browser.mjs artifacts/web` | pass in 24 s: created without a context the module has 512, gives the recorded tokens in SIMD and in scalar, and refuses a quota that fills its context |
| `node web/tests/context-browser.mjs artifacts/web` | pass in 5 min 54 s |
| · the default | a quota of 300 is taken, the answer is the recorded one; a prompt of 513 tokens is refused |
| · the file | 32,769 is refused with `InvalidContext`, 32,768 with `InsufficientMemory`; both name `context` and leave no worker |
| · past the ceiling of before | 2,048, 4,096 and 8,192 are created; the last one serves a request |
| · a module of 1,024 | a request of 65,664 bytes and 513 tokens gives the four tokens of the command line; a quota of 136 gives its 136 tokens; a quota that fills the context exactly is taken, one more is refused |
| · the WebGPU variant, asked for 1,024 | refused with `UnsupportedContext`, by the name of the setting; no module of the processor is fetched |
| `HEADED=1 REQUIRE_HARDWARE=1 node web/gpu/tests/generation.mjs artifacts/web` | pass on the NVIDIA card: the WebGPU variant generates at its own context, after the correction of `f4036af` |

### How far the context goes

One process for each question, on the pinned file, without any generation: the file is
sealed, then one context is asked of the SIMD binary.

| Context asked | Answer | Linear memory |
| ---: | :--- | ---: |
| 512 | created | 374,276,096 |
| 2,048 | created | 726,597,632 |
| 4,096 | created | 1,196,425,216 |
| 8,192 | created | 2,135,949,312 |
| 9,359 | created, the largest | 2,403,598,336 |
| 9,360 | `InsufficientMemory` | — |
| 16,384 and 32,768 | `InsufficientMemory` | — |
| 32,769 | `InvalidContext` | — |

Each question took between one and two seconds. 9,360 is where the session row of this model
passes the 2 GiB that one row holds in 32-bit WebAssembly.

### The bench

`python3 -m engines.trial --device pc --only tacosgpu-web`, with the build of `f4036af` in the
record of provenance: WebGPU and WASM are both `prepared`, 16 tokens read and 8 produced,
each on the backend asked, and the module says the context of the point, 512. The first trial,
with the build of `91efe4b`, gave `GenerationFailed` on WebGPU: the fault that `f4036af`
corrects.

### Replay of the hosted workflow

At `f4036af`, with the pages of this record in the tree: every `run` step of `ci.yml`, job by
job, with the environment of the workflow and without the pinned file. 89 steps pass. The five
steps that install a tool are skipped; the tools were there.

| Job | Result |
| :--- | :--- |
| `test` | 59 steps pass, `cargo test --workspace` and the release build among them |
| `lint` | pass, with the clippy of Rust 1.100.1 |
| `minimum-rust` | pass with cargo 1.81.0, both feature sets |
| `gpu-plan` | pass |
| `wasm-check` | pass: the build without a ceiling, `web/tests/module.mjs`, the size check, `web/tests/limits.sh`, the build and the tests of the standalone page |
| `wasm-test` | pass under `wasm32-wasip1`: the core with each feature set, the web worker and the resident session |

### Not run

- The hosted runners at the time of these runs: the branch was local. Pushed since, pull
  request 73 passed its 17 hosted checks at `4826abd`, the publication skipped.
- A phone. The verdicts of the short trial on the OnePlus date from the module of before and
  are to be redone before any series there.
- A generation in a context past 1,024 tokens, and one of more than 136 tokens. The larger
  contexts are created, and the one of 8,192 serves one short request; by the owner's word a
  long context is not computed on a processor alone.
- The WebGPU variant in another context than 512: it refuses it.
- Firefox and Safari.

### Limits

One machine, one run of each command. The count of 9,359 tokens is the one of this file and
of this build.

### The correction of pull request 73

Run on the same machine on 2026-12-31, on `correction/tg-013-web-context/pr-73` at `71b1066`.
No campaign of the bench ran on the machine. The module that the bench holds is this build.

Seen failing first, the tests of `45ee1a4` on the code of `4826abd`:

| Tests | Result |
| :--- | :--- |
| `node web/tests/module.mjs`, `web/tests/context.mjs` | 12 tests fail: the three binaries export `default_context` and `default_new_tokens`, the worker asks its module for them, and the page and the worker take a missing context |
| N08, `python3 scripts/tests/test_literals.py` | fails, and names `DEFAULT_CONTEXT` and `DEFAULT_NEW_TOKENS` in `lib.rs` |
| `tsc --strict` on `web/tests/api.mts` | fails: a call without a context or a quota is accepted, and `"maxNewTokens"` is no name of a setting |

Results on the corrected code:

| Command | Result |
| :--- | :--- |
| `cargo test --release --locked --offline -p tacosgpu-web -- --include-ignored --test-threads=1`, pinned file | W94, W95, W96, W06, W08, W09 and the two pinned generations pass; the two tests of the context take 63 s |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | pass |
| `scripts/build_web.sh`, `node web/tests/module.mjs` | 19 tests pass: no binary exports a default, and without a context the worker creates nothing |
| `web/tests/limits.sh` | pass |
| `tsc --strict --noEmit --target es2022 --module nodenext web/tests/api.mts` | pass: `context` and `maxNewTokens` are required by the declarations |
| the standalone page, the site | 8 and 46 tests pass: each gives its own context and quota |
| `python3 scripts/tests/test_literals.py`, `scripts/check_literals.py` | pass: `lib.rs` holds `MODEL_BYTES`, `DIGEST` and `PLACES`, and no default |
| `python3 research/hybrid/bench/tests.py` | 32 scenarios pass |

In Chrome, on the pinned file:

| What ran | Result |
| :--- | :--- |
| `node web/tests/browser.mjs artifacts/web` | pass in 24 s: a module without a context is refused, and at 512 the recorded tokens come out in SIMD and in scalar |
| `node web/tests/context-browser.mjs artifacts/web` | pass in 5 min 51 s |
| · no default | a module without a context and a request without a quota are refused by the name of their setting; at 512 a quota of 300 is taken and a prompt of 513 tokens refused |
| · the file | 32,769 is refused with `InvalidContext`, 32,768 with `InsufficientMemory`, both by the name `context` |
| · past the ceiling of before | 2,048, 4,096 and 8,192 are created |
| · a module of 1,024 | 65,664 bytes and 513 tokens give the four tokens of the command line, in 170 s; a quota of 136 gives its 136 tokens; a quota that fills the context exactly is taken |
| · the WebGPU variant, asked for 1,024 | refused, and nothing stands in |
| `HEADED=1 REQUIRE_HARDWARE=1 node web/gpu/tests/generation.mjs artifacts/web` | pass on the NVIDIA card: offline generation, device loss, budget fallback and abort |

The bench: `python3 -m engines.trial --device pc --only tacosgpu-web`, with the build of
`71b1066` in the record of provenance. WebGPU and WASM are both `prepared`, 8 tokens produced
each, on the backend asked.

Replay of the hosted workflow at `210fc9a`, with the pages of this record in the tree: every
`run` step of `ci.yml`, job by job, with the environment of the workflow and without the
pinned file. 89 steps pass in 9 min 29 s: `test` 59, `lint` 4, `minimum-rust` 4 with cargo
1.81.0, `gpu-plan` 3, `wasm-check` 12, `wasm-test` 7. The five steps that install a tool are
skipped; the tools were there. The three binaries that the replay built are byte for byte the
ones that Chrome and the bench ran.

The hosted runners: pull request 74, from the correction branch to
`feature/tg-013-web-context`, passed its 17 checks at `d86efb3`, the publication skipped.

Not run for the correction: a phone; Firefox and Safari; a generation in a context past
1,024 tokens. The scripts of `research/prefill`
that gained an argument were not run: they need the model and a long session in a browser.

### The second correction of pull request 73

Run on the same machine on 2026-12-31, on `correction/tg-013-web-context/pr-73-02` at
`694a17a`. No campaign of the bench ran on the machine. The module that the bench holds is
this build.

Seen failing first, on the code of the first correction:

| Tests | Result |
| :--- | :--- |
| `node --test web/tests/context.mjs`, the tests of `ded2605` on the code of `8a4aad6` | 3 of 16 fail. Asked for WebGPU by name without JSPI, then without the files of the device, a context of 1,024 reaches the processor: the worker answers `InvalidModel` for the stand-in file, not `UnsupportedContext`. No binary of the processor exports `device_admits` |
| `node web/tests/without-jspi-browser.mjs` of `6cb2708`, on the build of `71b1066` that the bench held | fails: in Chrome, at 1,024 tokens, the module is created on `simd` with `fallback: "NoJSPI"`, as the review reported |

The Chrome test was written after the correction and run against the older build, which the
bench had kept; its worker is the one of `8a4aad6`, byte for byte.

Results on the corrected code:

| Command | Result |
| :--- | :--- |
| `cargo test --release --locked --offline -p tacosgpu-web -- --include-ignored --test-threads=1`, pinned file | W94, W95, W96, W06, W08, W09 and the two pinned generations pass, 1 min 26 s |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, the same linter on the web crate for `wasm32-unknown-unknown` | pass |
| `scripts/build_web.sh`, `node web/tests/module.mjs` | 24 tests pass, the 16 of the context among them: the two refusals, the two fallbacks kept, and one answer of the three binaries about the device. Without JSPI the module of the device is still not downloaded |
| `web/tests/limits.sh`, `node web/gpu/tests/module.mjs` | pass |
| `tsc --strict --noEmit --target es2022 --module nodenext web/tests/api.mts` | pass |
| the standalone page, the site | 8 and 46 tests pass |
| `python3 scripts/tests/test_literals.py`, `scripts/check_literals.py`, `scripts/check_layout.py`, `scripts/check_bdd.py`, `scripts/check_icm.py` | pass |
| `python3 research/hybrid/bench/tests.py` | 32 scenarios pass |

In Chrome 159, on the pinned file:

| What ran | Result |
| :--- | :--- |
| `node web/tests/without-jspi-browser.mjs artifacts/web` | pass in 12 s. A worker without JSPI, asked for WebGPU by name: at 1,024 tokens the creation is refused with `UnsupportedContext` by the name `context`, `webgpu.wasm` is not downloaded and no worker stays; at 512 the module is created on `simd` with `fallback: "NoJSPI"` and gives the recorded answer |
| `node web/tests/browser.mjs artifacts/web` | pass in 24 s |
| `node web/tests/context-browser.mjs artifacts/web` | pass in 6 min 0 s, with the results of the first correction: the refusals by name, 2,048, 4,096 and 8,192 created, the tokens of the command line at 1,024 (65,664 bytes and 513 tokens in 174 s, then 136 tokens), and with JSPI the WebGPU variant refused at 1,024 with `webgpu.wasm` alone downloaded |
| `HEADED=1 REQUIRE_HARDWARE=1 node web/gpu/tests/generation.mjs artifacts/web` | pass on the NVIDIA card: offline generation, device loss, budget fallback and abort |

The bench: `python3 -m engines.trial --device pc --only tacosgpu-web`, with the build of
`694a17a` in the record of provenance. WebGPU and WASM are both `prepared`, 8 tokens produced
each, on the backend asked.

Replay of the hosted workflow at `6cb2708`, with the pages of this record in the tree: every
`run` step of `ci.yml`, job by job, with the environment of the workflow and without the
pinned file. 89 steps pass in 9 min 21 s: `test` 59, `lint` 4, `minimum-rust` 4, `gpu-plan` 3,
`wasm-check` 12, `wasm-test` 7. The five steps that install a tool are skipped; the tools
were there. The three binaries that the replay built are byte for byte the ones that Chrome
and the bench ran.

The hosted runners: pull request 75, from the correction branch to
`feature/tg-013-web-context`, passed its 17 checks at `0276a07`, the publication skipped.

After the two merges into the feature, on the owner's word: pull request 74 as `5f64121`,
pull request 75 as `9a84033`. `git diff 0276a07 9a84033` is empty, so the merged tree is
the one that the checks above ran on. The validations of pull request 73 ran again there:
its 17 hosted checks passed at `9a84033`, on x86-64 and on ARM64, the publication skipped.

Not run for this correction: a phone; Firefox and Safari; a browser that ships without JSPI.
The case without JSPI is a Chrome worker whose two entries are removed by one line served in
front of the worker, and Node 24, which has none. The six switches of Chrome that were tried
leave JSPI in place. No generation ran in a context past 1,024 tokens.

The review found seven other faults, in the page, the bench and the command line. None is
corrected here; each was confirmed by reading the code it cites, not replayed.
