# TG-002 implementation — memory accounting of the pinned model

Branch `feature/tg-002-memory-accounting`, cut from `main` at `e032301`.

## Changed

- Crate, `9f67c09`: the file `memory.rs` becomes the folder
  [memory/](../../../crates/tacosgpu-core/src/memory/) of nine files, each
  named after what it holds; [mod.rs](../../../crates/tacosgpu-core/src/memory/mod.rs)
  lists them. The ledger moved to `ledger.rs` with one line of documentation
  added and no other change. Six names are public: `MemoryPlan` as before,
  and `ModelShape`, `ModelBytes`, `WorkingBytes`, `KvStorage`, `ModelRefusal`.
- [model_memory.py](../../../scripts/model_memory.py), `97b3400`: the same
  figures in Python from the reference manifest, with `--write` and `--check`,
  and [its test](../../../scripts/tests/test_model_memory.py).
- [memory_plan.tsv](../../../fixtures/bonsai-1.7b/memory_plan.tsv): 11 lines
  of figures, described in the [fixtures note](../../../fixtures/bonsai-1.7b/README.md).
- Scenarios M04 to M08 in [memory.feature](../../../features/memory.feature), `8fcc27e`:
  [tests/memory_model.rs](../../../crates/tacosgpu-core/tests/memory_model.rs) for M04 to M07,
  [tests/model_memory.rs](../../../crates/tacosgpu-core/tests/model_memory.rs) for M08, and a
  [writer of synthetic directories](../../../crates/tacosgpu-core/tests/support/qwen3_directory.rs) for the tests.
- Workflows: [ci.yml](../../../.github/workflows/ci.yml) runs the script's check
  and its test; [model.yml](../../../.github/workflows/model.yml) starts on a
  change of the memory code and runs M08 without and with the file.
- [Memory page](../../../docs/MEMORY.md), and pointers to it from the context
  map, the model page, the development notes and the fixtures note.

No dependency is added and `Cargo.lock` is untouched. The GGUF reader, the
kernels and the benchmark do not change.

## Review correction for PR 10

The [correction](https://github.com/jeremienunez/tacosGPU/pull/11) starts at `8aaa569`.
Commit `30f7fad` adds the regression cases before the fixes.

- `170d63c` corrects `9f67c09`. M05 still looks up the required projections.
  One extra pass over the directory checks actual K/V indices, including
  those after gaps. The pass uses constant auxiliary space and no heap.
- `1919f67` corrects `97b3400`. Python independently checks the projection
  names and unsigned tokenizer lengths. It rejects combined `--write` and
  `--check` arguments before opening either file.
- `d649376` corrects `8fcc27e`. M08 uses the pinned manifest's `data_offset`
  for a single bounded read. It compares both file position and buffer size
  with the offset derived independently by the Rust parser.

## Design

- **The directory is enough.** `ModelBytes::count` takes a `Gguf` that may
  come from `parse_directory`: sizes are those of the complete file, and no
  payload is needed. The original M08 test supplied part of the payload.
  [PR 11](https://github.com/jeremienunez/tacosGPU/pull/11) limits the read to the directory.
- **Keys are checked against tensors.** `ModelShape::read` takes six `u32`
  keys and the length of the vocabulary list, then requires the embedding
  table and the key and value projections of every block to have the
  dimensions these keys imply, and no block beyond the declared count. A
  directory whose keys and tensors disagree gives no figure.
- **Refusals carry a name.** `ModelRefusal` names the key, or the tensor and
  its block. It is its own type: the errors of the kernels and of the reader
  are left as they were.
- **Nothing is assumed for the engine.** `WorkingBytes` has no `Default`. A
  plan needs scratch, staging and margin stated, even as zero.
- **Checked arithmetic in `usize`.** Every product and sum is checked. On a
  32-bit target the cache of the pinned model at its trained context does
  not fit: the answer is `SizeOverflow`.
- **Scales apart from weights.** A Q1_0 block is 18 bytes: 16 of signs and 2
  of scale. The reader already refuses a Q1_0 payload that is not whole
  blocks, so the division is exact.
- **Tokenizer as stored.** The bytes of the values under `tokenizer.*`,
  whatever their type: a floor for a tokenizer at work.
- **A second computation that shares nothing.** The Python script works from
  the manifest written by the reader of llama.cpp. The manifest stores a
  text as its length and CRC-32, so the script recognises the architecture
  by the CRC-32 of `qwen3`. It checks the sum of the tensors against the
  header and the Q1_0 block counts against the sizes before it writes.
- **Lessons of pull request 9 applied.** The script reads at most one byte
  more than the longest file it accepts, and its test runs it under a
  48 MiB limit against overlong files. It stops through its own `require`,
  never `assert`.
- **Tests that cannot pass by accident.** M05 alters the synthetic directory
  one place at a time and first requires the unaltered one to be accepted.
  M06 compares byte counts with exact arithmetic on 128-bit integers, so the
  same test is meaningful on 64-bit and 32-bit targets. M08 is `#[ignore]`,
  fails without `TACOSGPU_BONSAI_GGUF`, and alters its own copy of the
  recorded lines seven times.

## Deviations and decisions open to the owner

- The five decisions of the [scope gate](01-scope.check.md) stand: only what
  the file fixes is counted; keys must be present; the tokenizer item is its
  stored bytes; the context is counted exactly, without the rounding of
  llama.cpp; device metadata is left to a later slice.
- NFR-03 aims at a working overhead of at most 25 % of the weights at
  context 512. The KV cache alone is 48.5 % of the tensor bytes in 32-bit
  values and 24.2 % in 16-bit values. Whether the cache counts as working
  overhead is the owner's reading. The [memory page](../../../docs/MEMORY.md)
  states the arithmetic; the PO is not changed.
- `rustfmt` is applied to the new files only. The moved ledger keeps its
  formatting, which predates `rustfmt.toml` and waits for TG-003.
- The link to the old `memory.rs` in the scope record of run `s1-gguf-parser`
  now points to the moved file. Nothing else changes in an earlier record.

## Known limitations

- Every figure is arithmetic. No process was measured and no engine exists
  to measure.
- Only a dense Qwen3 directory is accepted.
- M08 compares Rust with Python on one model. Both read the same file, one
  through the project's reader and one through the reader of llama.cpp.
- The comparison with the log of llama.cpp was made by hand, once, on the
  owner's VM. It is not automated.

## Validation commands

```sh
python3 scripts/check_bdd.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv
python3 scripts/tests/test_model_memory.py
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets
cargo test --release --locked --offline -p tacosgpu-core --test model_memory -- --ignored   # must fail
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_memory -- --ignored
```
