# GGUF v3 directory reader

`tacosgpu_core::Gguf` validates the header, the metadata and the tensor directory of a little-endian GGUF version 3 file, then hands out borrowed views of the tensor payloads. It lives in the `no_std` core: no allocation, no `unsafe`, no file or network access. Tokenizer, model configuration and inference are later slices. Reading the pinned Bonsai file is scenario G01, described on the [model page](MODEL.md).

The code is the folder [src/gguf/](../crates/tacosgpu-core/src/gguf/), one file per role: limits, errors, reading bytes, metadata values and lists, tensor types, entries and payloads, the name index, the validation, and the questions a validated directory answers. Its entry file, `mod.rs`, lists them.

Layout and rules follow `gguf.h`, `gguf.cpp` and `ggml.c` of [llama.cpp at `868803eb`](https://github.com/ggml-org/llama.cpp/tree/868803eb50d0c014f8c68a6ab94a877e90920416/ggml), the revision already pinned for Q1_0 in [FORMAT.md](FORMAT.md).

## Use

```rust
use tacosgpu_core::{Gguf, GgufError, GgufLimits, GgufTensorType};

/// Decode the first row of the Q1_0 matrix called `name`, if the file has one.
fn first_row(file: &[u8], name: &str, row: &mut [f32]) -> Result<bool, GgufError> {
    let mut index = [0; 512]; // at least `Gguf::places` of them: see below
    let gguf = Gguf::parse(file, &GgufLimits::default(), &mut index)?;
    let Some(tensor) = gguf.tensor(name) else { return Ok(false) };
    let stored = tensor.payload(GgufTensorType::Q1)?; // borrowed from `file`, not copied
    debug_assert_eq!(stored.len(), tensor.byte_len());
    let matrix = tensor.q1_matrix()?; // rows = dimension 1, columns = dimension 0
    matrix.decode_row(0, row).map_err(GgufError::Payload)?;
    Ok(true)
}
```

- `Gguf::parse(bytes, limits, index)` validates a whole file.
- `Gguf::parse_directory(prefix, limits, index)` validates the directory alone, from any prefix that contains it. Offsets and sizes are those of the complete file, so `data_offset()`, `required_len()` and `tensor_bytes()` feed a memory plan before the weights are fetched. A payload the prefix does not hold yields `DataOutOfBounds` when requested.
- `index` is scratch owned by the caller: one `usize` per metadata pair and per tensor. `Gguf::places(start, limits)` counts them in the 24-byte header, so a caller that allocates needs no number of its own: the command line and the web module do so. Too short, the call returns `IndexTooSmall { required }` after reading that header and nothing else. The reader stores entry positions there, ordered by key and by name. Payload views borrow the file only and may outlive the index.
- `metadata(key)` and `tensor(name)` use binary search. `metadata_iter()` and `tensors()` follow file order, which for tensors is payload order.
- [`gguf_directory`](../crates/tacosgpu-core/examples/gguf_directory.rs) is a development example that reads the start of a file in growing steps and prints its directory.

## Accepted subset

Anything outside this table is refused with a typed error. Nothing is coerced.

| Field | Accepted | llama.cpp at the pinned revision |
|---|---|---|
| Magic, version | `GGUF`, version 3 | versions 2 and 3 |
| Byte order | little-endian. A big-endian v3 file reads as version `0x0300_0000` and is refused | host order |
| Counts | at most `max_tensors` and `max_metadata` | bounded by `SIZE_MAX` |
| Key | 1 to 65,535 bytes of UTF-8, no NUL, unique | non-empty, no NUL, unique |
| Value types | the 13 GGUF types; arrays of any type but array | same |
| String values and elements | UTF-8, at most `max_string_bytes` | not validated, at most 1 GiB |
| Arrays | at most `max_array_elements` | at most 2^30 elements |
| Booleans | byte 0 or 1 | any non-zero byte is true |
| `general.alignment` | `u32`, a power of two; 32 when absent | same |
| Tensor name | 1 to 63 bytes of UTF-8, no NUL, unique | under 64 bytes, no NUL, unique |
| Rank | 1 to 4 | 0 to 4 |
| Dimensions | 1 to `i64::MAX` each; their product, the element count, must fit `i64`; byte size must fit `usize` | 0 allowed; same `int64` bound on the element count |
| Tensor types | F32 (0), F16 (1), Q1_0 (41). Q1_0 needs dimension 0 to be a multiple of 128 | every GGML type |
| Offsets | each tensor starts where the previous one, padded to the alignment, ends; the first at 0 | same |
| Data section | starts at the directory end rounded up to the alignment. `parse` requires every payload to lie in the bytes given. Padding after the last tensor is optional and trailing bytes are ignored | reads the padded blob when asked to load data |

Payload sizes: F32 takes 4 bytes per element, F16 takes 2, Q1_0 takes 18 bytes per 128 elements of dimension 0. The reader does not interpret payloads. `q1_matrix()` builds the existing `Q1Matrix` view for rank 1 or 2, and that view rejects non-finite scales. F32 and F16 payloads are returned as stored little-endian bytes.

## Limits and bounded work

`GgufLimits` is chosen by the caller:

| Limit | Default | Bonsai 1.7B Q1_0 needs |
|---|---|---|
| `max_metadata` | 1,024 pairs | 32 |
| `max_tensors` | 8,192 entries | 310 |
| `max_string_bytes` | 1 MiB | 4,063 |
| `max_array_elements` | 2^20 | 151,669 |

The key and name ceilings (65,535 and 63 bytes) and the rank ceiling are fixed by the format.

- Memory: the caller's index, a few words of stack, and in-place sorts. The core has no allocator to call.
- Time: one forward pass over the directory, with UTF-8 validation of each string, then two sorts of at most `max_metadata` and `max_tensors` positions that compare keys and names. A stored count never drives a loop on its own: fixed-size arrays are bounds-checked in one step, and a string array stops as soon as the bytes run out, since each element takes at least 8 bytes.
- Arithmetic: every length, product, padding and file position is checked. A position in the file and a sum of its bytes are `u64` on every machine; a size held in memory, as the length of one tensor, is a `usize`. One that does not fit is `SizeOverflow`, and a payload past what the machine addresses is `DataOutOfBounds`. So is an element count that does not fit `i64`: packed Q1_0 bytes can fit `usize` when the count does not, and upstream refuses such a shape.
- Lookups: a binary search and one entry decode. Reading a string array again walks its elements again.

## Errors

`GgufError` is `Copy` and comparable. Validation reports the first problem in this order: `BadMagic`, `UnsupportedVersion`, `TooManyTensors`, `TooManyMetadata`, `IndexTooSmall`; then each pair in file order (`InvalidKey`, `InvalidUtf8`, `InvalidMetadataType`, `StringTooLong`, `ArrayTooLong`, `InvalidBool`, `InvalidAlignment`); then `DuplicateKey`; then each tensor in file order (`InvalidTensorName`, `InvalidRank`, `InvalidDimensions`, `UnsupportedTensorType`, `InvalidOffset`); then `DuplicateTensor`; and for `parse` only, `DataOutOfBounds`. `Truncated` means the directory itself ends early and `SizeOverflow` can arise at any size computation. `TypeMismatch`, `InvalidRank`, `DataOutOfBounds` and `Payload(Error)` come from tensor accessors.

A stored count or length that does not fit `usize` is above every limit. On a 32-bit target it gets the limit's error (`TooManyTensors`, `TooManyMetadata`, `StringTooLong`, `ArrayTooLong`) even when the caller set that limit to `usize::MAX`, where a 64-bit target reads on and reports `Truncated`. Under the default limits both report the same error.

## Evidence and limits of this slice

- Synthetic scenarios G02 to G10 in [gguf.feature](../features/gguf.feature), executed by [tests/gguf.rs](../crates/tacosgpu-core/tests/gguf.rs). The reference fixture is rebuilt by an independent [writer](../scripts/oracle_gguf_fixture.py) and [reader](../scripts/oracle_gguf.py), run by [check_oracle.py](../scripts/check_oracle.py), which pin its length, digest, ranges and projection.
- Status per platform is in the [BDD matrix](BDD.md). CI also runs the scenarios as 32-bit WebAssembly under WASI. The real file is covered separately by scenario G01, described on the [model page](MODEL.md).
- Not covered: big-endian files, GGUF v2, split files, other tensor types, memory mapping, and a tokenizer built from the metadata.
