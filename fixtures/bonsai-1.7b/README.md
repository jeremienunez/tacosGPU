# Reference directory of the pinned Bonsai 1.7B Q1_0 file

`reference_directory.tsv` describes the [pinned model](../../docs/MODEL.md)
as another project's reader sees it. It holds names, shapes, positions and
checksums. It holds no weights.

- Written by [model_reference.py](../../scripts/model_reference.py), which
  uses `gguf-py` from llama.cpp and NumPy, and no code of this repository.
- Read by the Rust test of scenario G01, [tests/model.rs](../../crates/tacosgpu-core/tests/model.rs),
  which must find the same figures with the project's own reader.
- Do not edit it by hand. Rebuild it with `--write`, or compare it with
  `--check`, as the [model page](../../docs/MODEL.md) shows.

## Lines

Fields are separated by tabs. Lines that start with `#` are comments.

| First field | Then |
|---|---|
| `file` | file name, size in bytes, SHA-256 |
| `header` | version, alignment, number of pairs and tensors, start of tensor data, tensor bytes, length the file must have |
| `tokenizer` | number of tokens and merges and size of the chat template, written only after they were found equal to the pinned tokenizer files |
| `meta` | key, type, value |
| `tensor` | name, type, shape, position in the file, size, checksum of the payload |

A `meta` value is written in full for numbers and booleans. A float is the
hexadecimal form of its stored bits, so that nothing is rounded. A string is
its length and checksum. An array is its element type, its number of
elements, the size of its stored bytes and their checksum.

A Q1_0 `tensor` line has three more fields: the number of blocks, the
checksum of all the scales, and the checksum of the first row once decoded to
32-bit floats.

Checksums are CRC-32, as in zlib. They detect a difference; they are not a
protection against tampering. The SHA-256 of the `file` line plays that role.
