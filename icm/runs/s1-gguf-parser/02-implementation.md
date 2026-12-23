# TG-001 implementation

## Changed

- [gguf/](../../../crates/tacosgpu-core/src/gguf/), re-exported from
  [lib.rs](../../../crates/tacosgpu-core/src/lib.rs): `Gguf::parse` for a whole
  file, `Gguf::parse_directory` for a prefix, `GgufLimits`, `GgufError`, typed
  metadata values and arrays, tensor entries with `payload(kind)` and
  `q1_matrix()`. No dependency, no `unsafe`, no allocation.
- [tests/gguf.rs](../../../crates/tacosgpu-core/tests/gguf.rs): nine tests for
  [G02 to G10](../../../features/gguf.feature) on fixtures built in memory.
  G02 moved from the roadmap file with the same ID. G01 stays planned.
- [check_oracle.py](../../../scripts/check_oracle.py): a second GGUF writer and
  reader that share no code with the Rust tests. They pin the reference fixture:
  896 bytes, FNV-1a-64 `0x7edb0b4e14ca72fc`, directory end 712, data offset 736,
  three payload ranges, the Q1_0 projection and a variant aligned on 64.
- [check_bdd.py](../../../scripts/check_bdd.py) reads every file in `tests/`.
- [Reader contract](../../../docs/GGUF.md), plus the README, context map,
  format and development notes.

## Design

- Layout and rules were read in `gguf.h`, `gguf.cpp`, `ggml.h` and `ggml.c` of
  llama.cpp at `868803eb50d0c014f8c68a6ab94a877e90920416` before coding: field
  widths, booleans stored as one byte, `general.alignment`, names under 64
  bytes, at most 4 dimensions, Q1_0 as type 41 with 18 bytes per 128 weights,
  and tensor offsets that must equal the running sum of padded sizes.
- The caller lends one `usize` per metadata pair and per tensor. The reader
  stores entry positions there and sorts them by key and by name. Duplicates
  are found in O(n log n) and lookups use binary search, with no hidden buffer.
- `GgufError` is separate from the kernel `Error`, which is unchanged and
  wrapped as `Payload` when the Q1_0 view refuses a payload.
- The accepted subset is narrower than upstream on purpose: version 3 only,
  UTF-8 strings, booleans 0 or 1, rank 1 to 4, dimensions of at least 1, and
  the F32, F16 and Q1_0 types. Everything else gets a typed error.
- The upstream offset rule covers the scope row on overlapping, unaligned and
  out-of-file ranges: an overlap, a gap or an unaligned offset is
  `InvalidOffset`, and a payload past the end is `DataOutOfBounds`.
- Stored offsets stay `u64` until compared, so 32-bit and 64-bit targets report
  the same error for the same file.
- `parse_directory` serves the US-02 dry run: sizes and offsets are known from
  the first bytes of a file, before the weights are fetched.

## Deviations

- [gguf_directory](../../../crates/tacosgpu-core/examples/gguf_directory.rs) is
  outside the scoped list. It is a development example that prints a file's
  directory from its first bytes, added to try the reader on the pinned model.
- [rustfmt.toml](../../../rustfmt.toml) is new. Only the three new Rust files
  follow it. The older files are left to TG-003.
- `check_oracle.py` used `int.bit_count`, which needs Python 3.10. It now
  counts bits with `bin(...).count("1")`, so the oracle also runs on 3.9.

## Review follow-up

The owner's [review](https://github.com/jeremienunez/tacosGPU/pull/1) of `3ad6c3d` asked for five changes.

- G02 expected `Truncated` for a string array cut after its header, but left
  the tensor entries behind it. The reader took those bytes for elements and
  the outcome depended on the width of `usize`: `StringTooLong` on WASM32.
  The three cut values now end a directory that has no tensor, and the
  assertion stays strict.
- `read_entry` now multiplies the validated dimensions in an `i64` with
  `checked_mul` and returns `SizeOverflow` when the count leaves it, as
  `gguf.cpp` does at the pinned revision. Before, a Q1_0 shape of 2^63
  elements or more passed `parse_directory`, because its packed bytes fit.
  G02 holds the regression cases on both sides of the bound.
- [check_bdd.py](../../../scripts/check_bdd.py) counts every test definition
  and refuses a name defined twice. Each test file is its own binary, so the
  compiler does not catch a name repeated across two files.
- The README counters read 26 passed, 13 planned, 39 in total.
- CI gains a `wasm-test` job: the core tests built for `wasm32-wasip1` and run
  under Node.js by [wasi_runner.mjs](../../../scripts/wasi_runner.mjs). The
  compilation check for `wasm32-unknown-unknown` is kept. The
  [validation contract](../../03_validation/CONTEXT.md) lists the new run.

A sixth item of the same review asked for a branch convention and a
correction cycle. [CONTRIBUTING.md](../../../CONTRIBUTING.md) and
[AGENTS.md](../../../AGENTS.md) now state them, and `check_icm.py` checks the
links of the new file. This change is the first to follow the cycle: branch
`correction/tg-001-gguf-reader/pr-1`, cut from the feature branch at
`83b850a`, merged as [pull request 2](https://github.com/jeremienunez/tacosGPU/pull/2) into the feature branch.
The five earlier fixes (`438b286`) were pushed to the feature branch directly,
before the convention was written, and stay as they are.

The owner then added a file and folder layout rule to the same convention:
plain names a reader who does not program can follow, and at most 200 lines
per code file, very long test files excepted. It is written in the same two
files, on the same correction branch. The reader of this run, `gguf.rs`, has
761 lines and `check_oracle.py` has 256: both are split on a second correction
branch, `correction/tg-001-gguf-reader/pr-1-02`, without a change of behavior.

That second correction is [pull request 3](https://github.com/jeremienunez/tacosGPU/pull/3). The reader is now the
folder [gguf/](../../../crates/tacosgpu-core/src/gguf/):

- `mod.rs` lists the files and holds the exports.
- `limits.rs`, `error.rs` and `byte_reader.rs`: ceilings, refusals, checked reads.
- `metadata_value.rs` and `metadata_array.rs`: one value, and lists left in place.
- `tensor_type.rs`, `tensor_entry.rs` and `tensor.rs`: storage sizes, one
  directory line, one validated tensor.
- `name_index.rs`: ordered names for duplicates and search.
- `directory.rs` and `lookup.rs`: the validation, then the questions it answers.

The lines moved unchanged; only visibility (`pub(super)`), imports and one
comment differ. The GGUF part of the oracle moved the same way to
[oracle_gguf_fixture.py](../../../scripts/oracle_gguf_fixture.py) and
[oracle_gguf.py](../../../scripts/oracle_gguf.py). [check_layout.py](../../../scripts/check_layout.py)
is the regression check: it was committed first and failed on both files.

## Known limitations

No big-endian file, GGUF v2, split file or other tensor type. F32 and F16
payloads are returned as stored bytes, without a typed view. `q1_matrix` takes
rank 1 or 2. Reading a string array walks its elements each time. Nothing here
loads a real model: G01, the tokenizer and inference are later work.

## Validation commands

```sh
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline
cargo build --workspace --release --locked --offline
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
CARGO_TARGET_WASM32_WASIP1_RUNNER="node $PWD/scripts/wasi_runner.mjs" \
  cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
cargo run --release --locked --offline -p tacosgpu-core --example gguf_directory -- model.gguf
```
