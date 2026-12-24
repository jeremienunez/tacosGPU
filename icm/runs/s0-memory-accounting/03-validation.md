# TG-002 validation — memory accounting of the pinned model

## Local run, 2026-12-24

Revision: `76ab6c7`, branch `feature/tg-002-memory-accounting`.
Machine: the owner's VM, Linux 6.12 x86-64, Intel Xeon Platinum 8167M, two
cores at low priority.
Tools: rustc and cargo 1.95.0, toolchain 1.81.0 for the minimum version,
Python 3.9.25. This machine has no Node.js: the WASM32 tests are built here
and run only in CI.

| Command | Result |
|---|---|
| `python3 scripts/check_bdd.py` | 32 mapped Rust tests, 12 future scenarios, 44 total |
| `python3 scripts/check_oracle.py` | three sections passed |
| `python3 scripts/check_icm.py` | active run `s0-memory-accounting`, local links valid |
| `python3 scripts/check_layout.py` | 61 code files within 200 lines |
| the seven files of `scripts/tests/` | exit 0, each |
| `python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv` | "Memory figures reproduced: 11 lines identical." |
| `cargo test --workspace --locked --offline` | 1 + 17 + 9 + 4 tests and the doctest passed; `bdd_g01` and `bdd_m08_pinned_model_bytes` reported as ignored |
| `cargo +1.81.0 test --workspace --locked --offline` | same |
| `cargo clippy --workspace --all-targets --locked --offline` | no warning |
| `cargo build --workspace --release --locked --offline` | built |
| benchmark smoke, binary and ternary | exit 0 twice |
| `cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown` | passed |
| `cargo test --no-run --locked --offline -p tacosgpu-core --target wasm32-wasip1` | built, not run here |
| `rustfmt --check --edition 2021` on the ten new Rust files that declare no module | clean |
| `cargo test --release --locked --offline -p tacosgpu-core --test model_memory -- --ignored`, variable unset | failed as required: "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" |
| the same with `TACOSGPU_BONSAI_GGUF` set to the pinned file | `bdd_m08_pinned_model_bytes` passed in 0.33 s |

## M08 on the real file

- File: 248,302,272 bytes, SHA-256
  `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
- The test reads the start of the file in growing steps until the directory
  is whole: 7,340,032 bytes, under 3 % of the file. `Gguf::parse` refuses
  that prefix with `DataOutOfBounds`, as it must; `Gguf::parse_directory`
  accepts it.
- The 11 lines computed by the crate equal the lines that the Python script
  computed from the manifest of the reference reader: the seven figures of
  the shape, four items, six sizes of KV cache.
- Plan with zero working bytes: admitted at 366,329,820 for context 512,
  refused one byte under; context 2,048 refused under that budget with
  `required` 718,651,356; context 32,769 refused as out of range.

## Checks that the tests can fail

- **27 deliberate faults**, introduced one at a time in a copy of the memory
  code, with the tests M04 to M07 run on each: a check of the tensors
  removed or weakened (5), a zero key, any architecture, an empty vocabulary
  or any list as vocabulary accepted (4), context bounds removed or off by one (3),
  products and sums that wrap (3), a factor of the KV formula wrong (3), the
  tokenizer prefix or its bytes wrong (3), scales absent or counted twice
  (2), logits of 8 bytes (1), working bytes dropped, swapped or invented (3).
  All 27 are caught.
- The first pass caught 26. The survivor accepted any list under
  `tokenizer.ggml.tokens`. A case was added to M05, a list of integers in
  the place of the tokens, and the 27 are now caught.
- **The Python test**: with the bound on reads removed in a copy of the
  script, the test of the overlong files fails under its 48 MiB limit. With
  the bound, the two overlong files are refused.
- **M08** alters its own copy of the recorded lines seven times (a figure of
  the shape, each of the four items, two sizes of KV cache) and requires each
  refusal to quote the recorded and the computed line. A file shortened by
  one line gives "11 lines computed, 10 recorded".

## Comparison with the reference runtime, by hand

On the same VM, the program of the [reference run](../../../docs/REFERENCE.md),
llama.cpp at `868803eb50d0c014f8c68a6ab94a877e90920416`, was run once on the
pinned file and its log read. It counts in MiB.

| Line of the log | In bytes | Figure of the crate |
|---|---|---|
| `load_tensors: CPU_Mapped model buffer size = 231.13 MiB` | 242,357,152 | weights + scales |
| `llama_kv_cache: size = 56.00 MiB (256 cells, 28 layers, 1/1 seqs), K (f32): 28.00 MiB, V (f32): 28.00 MiB` | 58,720,256 | the KV formula at 256 cells, 32-bit values |
| `llama_context: CPU output buffer size = 0.58 MiB` | 606,676 | one row of logits |

The log also gives `n_layer = 28`, `n_head_kv = 8`, `n_embd_head_k = 128`,
`n_embd_head_v = 128`, `n_vocab = 151669` and `n_ctx_train = 32768`, the
shape the crate reads. This comparison is not automated and the log is not
kept in the repository.

## CI runs, 2026-12-24

The branch was published and proposed as [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10). Runners: rustc 1.100.1.

| Commit | Workflow | Run | Result |
|---|---|---|---|
| `76ab6c7` | Core correctness | [51610029589](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029589), push [51609940726](https://github.com/jeremienunez/tacosGPU/actions/runs/51609940726) | four jobs passed |
| `76ab6c7` | Real model import | [51610029483](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029483) | passed on x86-64 and native ARM64 |

Read in the logs, not only the green marks:

- x86-64 and native ARM64: `memory_model.rs` "4 passed", with the names
  `bdd_m04_model_bytes`, `bdd_m05_model_refused`, `bdd_m06_context_bounds`
  and `bdd_m07_model_plan_admission`; `bdd.rs` 17 and `gguf.rs` 9 as before;
  `bdd_g01` and `bdd_m08_pinned_model_bytes` reported as ignored. "Memory
  figures reproduced: 11 lines identical." and the script's test on both.
- WASM32 under WASI, Node.js 22.23.5: the same four tests pass with a 32-bit
  `usize`, with the 17 and the 9, and the doctest.
- Real model import, on each runner: "Reference manifest reproduced: 348
  lines identical.", G01 fails without the file and passes on it, "Memory
  figures reproduced: 11 lines identical.", then M08 fails without the file
  with "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" and
  passes on it, in 0.10 s on x86-64 and 0.09 s on ARM64.
- "Reference runtime" did not start: none of its files changes.

## Limits

- Every figure is arithmetic on the directory. No process was measured.
- M04 to M07 run on x86-64, ARM64 and WASM32. M08 runs on x86-64 and ARM64
  only: it needs the file.
- M08 compares two computations on one model, both from the same file.
- The step "M08 asked to run without the file must fail" accepts any failure
  of the command. The step after it runs the same test with the file, so a
  build failure cannot hide there.
- Nothing here is evidence of a tokenizer, of inference or of any device.
