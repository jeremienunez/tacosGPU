# Reference files of the pinned Bonsai 1.7B Q1_0 model

Five small text files describe the [pinned model](../../docs/MODEL.md). Three
hold what other programs see in it; the last two are computed from the first.
None of them holds weights.

| File | What it holds | Written by |
|---|---|---|
| `reference_directory.tsv` | the directory of the GGUF file: names, shapes, positions, checksums | the reader of llama.cpp |
| `prompts.json` | the fixed prompts given to the reference runtime | hand |
| `reference_outputs.tsv` | the token ids and the logits that llama.cpp computes on these prompts | the runtime of llama.cpp |
| `memory_plan.tsv` | the bytes that the file fixes: weights, scales, stored tokenizer, one row of logits, KV cache | a script of this repository, from `reference_directory.tsv` |
| `configuration.tsv` | what the file fixes about the computation: the keys that are read, the sorts of tensors, the figures and the two plans | a script of this repository, from `reference_directory.tsv` |

## Reference directory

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

## Prompts and reference outputs

[prompts.json](prompts.json) lists the prompts of the [reference run](../../docs/REFERENCE.md).
Each has a name, a text, and `special`: whether markers such as
`<|im_start|>` are read as the model's special tokens or as ordinary text. A
prompt with `new_tokens` is evaluated, then continued greedily for that many
tokens, or until the model ends its answer. The number is chosen so that
the continuation stops before its first close choice. The others are only
cut into tokens. The texts were written for this
project.

`reference_outputs.tsv` is what the reference runtime computes on them.

- Written by [reference_outputs.py](../../scripts/reference_outputs.py), which runs the program built from
  [reference/](../../reference/) against llama.cpp at the pinned revision. No code of the engine is involved.
- Nothing in Rust reads it yet. The tokenizer of the engine (TG-005) will be
  compared with its token ids. For the logits, the 0.5 and 0.06 of the
  [reference page](../../docs/REFERENCE.md) serve only the comparison of the
  runtime with itself between architectures: the thresholds of the engine
  are defined apart, in TG-006, against an independent scalar oracle in
  32-bit floats.
- A row with a NaN or an infinity is never written.
- Do not edit it by hand. After a change of `prompts.json`, write it again
  on an x86-64 machine, as the [reference page](../../docs/REFERENCE.md)
  explains. The "Reference runtime" workflow then wants the same lines on
  its x86-64 runner, and the same token ids with logits within 0.5 on ARM64.

| First field | Then |
|---|---|
| `model` | file name, size in bytes, SHA-256, size of the vocabulary |
| `runtime` | processor architecture and instruction sets of the build that wrote the file |
| `tokens` | prompt name, `plain` or `special`, number of tokens, token ids |
| `added` | prompt name, why the continuation stopped (`limit`, or `end token` and its id), number of added tokens, their ids |
| `row` | prompt name, position, token id at that position, then the summary of the logits computed after that token |
| `digest` | prompt name, number of rows, SHA-256 of all the rows of that prompt as 32-bit floats |

A row of logits has one value per token of the vocabulary, 151,669 here. Its
summary has four fields: the eight highest logits, written `token id:value`
from the highest down; the logit of every 10,000th token id, in the same
form; the mean of the whole row; its standard deviation. Values have nine
significant digits, enough to give back the same 32-bit float.

The first pair of a `row` is the token that a greedy continuation would
choose next. A file is written only if every choice actually made leads the
second pair by 1.0 or more: the reference runtime itself differs by up to
0.15 on a logit between x86-64 and ARM64, so a closer choice could go the
other way on another processor. The rows of the other positions are
recorded as they are, close or not.

## Memory figures

`memory_plan.tsv` holds the bytes that the pinned file fixes, as the
[memory page](../../docs/MEMORY.md) explains them. They are arithmetic on
`reference_directory.tsv`, not a measure of any program.

- Written by [model_memory.py](../../scripts/model_memory.py), in Python, with
  no Rust code and without the model file.
- Read by the Rust test of scenario M08, [tests/model_memory.rs](../../crates/tacosgpu-core/tests/model_memory.rs),
  which must compute the same lines from the directory of the real file.
- Do not edit it by hand. Write it again with `--write` after a change of
  `reference_directory.tsv`; the usual CI compares it with `--check`.

| First field | Then |
|---|---|
| `shape` | what the directory declares, as `name=value`: blocks, width of the embedding, KV heads, key length, value length, vocabulary, trained context |
| `item` | `weights`, `scales`, `tokenizer` or `logits`, then its bytes |
| `kv` | how a value is stored (`F32` or `F16`), the context, then the bytes of the KV cache |

The contexts are 512 and 2,048, which the PO names, and the context the
model was trained for.

## Configuration

`configuration.tsv` holds what the pinned file fixes about the computation, as the
[configuration page](../../docs/CONFIGURATION.md) explains it: the keys that are read, the sorts
of tensors, the figures and the words of the two plans. It follows from
`reference_directory.tsv` and is not a measure of any program.

- Written by [model_configuration.py](../../scripts/model_configuration.py), in Python, with no Rust code and
  without the model file.
- Read by the Rust tests of scenarios R02 and R05: [tests/configuration.rs](../../crates/tacosgpu-core/tests/configuration.rs)
  builds a directory from its keys and tensors, and [tests/model_configuration.rs](../../crates/tacosgpu-core/tests/model_configuration.rs)
  reads the directory of the real file. Both must find the other lines.
- Its lines are described with the [records of configuration](../configuration/README.md).
- Do not edit it by hand. Write it again with `--write` after a change of
  `reference_directory.tsv`; the usual CI compares it with `--check`.
