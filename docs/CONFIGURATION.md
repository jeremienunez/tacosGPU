# Configuration of a model

The first slice of TG-005. The [operators](OPERATORS.md), the [positions](POSITIONS.md) and the
[attention](ATTENTION.md) take their figures from their caller: 16 heads, 128 values in a head, an
epsilon. This page says how these figures are read in the file of a model, and what a
file must hold for the engine to compute with it.

| Function | What it does |
|---|---|
| `ModelConfiguration::read` | reads the keys of a directory, builds the two plans, then checks every tensor |
| `shape`, `feed_forward`, `rms_epsilon`, `freq_base`, `scaling` | what was read |
| `attention`, `positions` | the two plans, built from what was read |

They are in [model/](../crates/tacosgpu-core/src/model/). Nothing here reads a weight: the views
of the tables of a block, and the block itself, come with the next slice.

## In plain words

A model file starts with a directory: a list of keys with their values, then a list of
tensors with their names, how they are stored and their dimensions. The weights come
after. The [reader](GGUF.md) validates that directory.

The configuration is read from the directory alone. For the [pinned model](MODEL.md) that
is the first 5,945,120 bytes of a file of 248 megabytes. A file is refused before any of
its weights is read.

Reading a configuration answers three questions:

1. **What does the model declare?** Its figures, each under one key.
2. **Is there anything in the file that the engine does not read?** A key or a tensor
   that would change the result, and that the engine would silently ignore.
3. **Does the file hold what a block needs?** Each tensor, stored as the engine reads
   it, with the dimensions that the figures give.

A file that fails one of them gives no configuration, and the refusal names the key or
the tensor.

A configuration cannot be written by hand: its figures are private, and the only way
to get one is to read a directory. The two plans that drive the computation are then
always those of a file that was checked.

## The keys that are read

Every key is required, with one accepted type. The reference runtime gives a value of
its own to an absent key: these defaults are not reproduced, as for the [memory plan](MEMORY.md).

| Key | Type | What it is | Pinned model |
|---|---|---|---|
| `general.architecture` | text | must be `qwen3` | `qwen3` |
| `qwen3.block_count` | `UINT32`, not zero | blocks | 28 |
| `qwen3.embedding_length` | `UINT32`, not zero | width: values per token between two blocks | 2048 |
| `qwen3.attention.head_count_kv` | `UINT32`, not zero | heads of keys and values | 8 |
| `qwen3.attention.key_length` | `UINT32`, not zero | values in a head of keys | 128 |
| `qwen3.attention.value_length` | `UINT32`, not zero | values in a head of values | 128 |
| `tokenizer.ggml.tokens` | list of texts, not empty | its length is the number of tokens | 151,669 |
| `qwen3.context_length` | `UINT32`, not zero | trained context | 32,768 |
| `qwen3.feed_forward_length` | `UINT32`, not zero | width of the feed-forward layer | 6144 |
| `qwen3.attention.head_count` | `UINT32`, not zero | heads of queries | 16 |
| `qwen3.attention.layer_norm_rms_epsilon` | `FLOAT32`, zero or more | epsilon of every normalization | 0.000001 |
| `qwen3.rope.freq_base` | `FLOAT32` | frequency base of the positions | 1,000,000 |
| `qwen3.rope.scaling.type` | text | how the positions are extended: must be `yarn` | `yarn` |
| `qwen3.rope.scaling.factor` | `FLOAT32` | factor of the extension | 4 |
| `qwen3.rope.scaling.original_context_length` | `UINT32`, not zero | trained context of the extension | 8192 |

The first seven figures after the architecture are those of the memory plan, read in its
order. `ModelShape::read` gives them alone, with a lighter check.

## The keys that are not read

A key that is not in the table gives no configuration when it belongs to one of two
families:

- **`qwen3.`**: the family of the architecture. The reference runtime reads other keys
  of it, and several change what it computes: other factors and thresholds for the
  extension of the positions, a number of turned values that differs from the head.
- **`prism.`**: the reference runtime reads there how Hadamard rotations were folded into
  the weights, and rotates the inputs of the tables that these keys name. The [PO](PO.md)
  names such a model as its second target. The pinned file has none of these keys.

The engine cannot tell a key that changes the result from one that does not, so none
passes. The refusal gives the place of the pair in the file: the first such pair of the
file, whatever its name. The keys are looked up in the index that the reader keeps, so
no value is read for this search, and the lists of the tokenizer are not walked again.

The keys of the other families are not judged here, the list of tokens apart: `general.`
describes the file, and `tokenizer.` belongs to the tokenizer.

## The two plans

Keys and values must have the same number of values in a head: the reference runtime
stops otherwise. That number is the size of a head, 128 for the pinned model.

| Plan | Built from | Pinned model |
|---|---|---|
| [attention](ATTENTION.md) | heads of queries, heads of keys and values, size of a head | 16 on 8, scale `3db504f3`, queries of 2048 values, keys of 1024 |
| [positions](POSITIONS.md) | size of a head, frequency base, factor and trained context of the extension | step `3f4e4bac`, magnitude `3f91be9c`, the tables of the positions page |

The two constructors of the earlier slices decide what they accept. This slice adds no
rule of its own: it names the key at fault.

## The tensors that the file must hold

They are the ones that the reference runtime creates for this architecture. A matrix
must be a 1-bit table (Q1_0) and gains must be 32-bit floats (F32). The dimensions are in
the order of the file: the first is the length of a row.

| Tensor | Stored as | Dimensions | Pinned model |
|---|---|---|---|
| `token_embd.weight` | Q1_0 | width × tokens | 2048 × 151669 |
| `output_norm.weight` | F32 | width | 2048 |
| `blk.N.attn_norm.weight` | F32 | width | 2048 |
| `blk.N.attn_q.weight` | Q1_0 | width × queries | 2048 × 2048 |
| `blk.N.attn_k.weight` | Q1_0 | width × keys | 2048 × 1024 |
| `blk.N.attn_v.weight` | Q1_0 | width × keys | 2048 × 1024 |
| `blk.N.attn_q_norm.weight` | F32 | size of a head | 128 |
| `blk.N.attn_k_norm.weight` | F32 | size of a head | 128 |
| `blk.N.attn_output.weight` | Q1_0 | queries × width | 2048 × 2048 |
| `blk.N.ffn_norm.weight` | F32 | width | 2048 |
| `blk.N.ffn_gate.weight` | Q1_0 | width × feed-forward | 2048 × 6144 |
| `blk.N.ffn_up.weight` | Q1_0 | width × feed-forward | 2048 × 6144 |
| `blk.N.ffn_down.weight` | Q1_0 | feed-forward × width | 6144 × 2048 |

`N` is each block from 0. "Queries" is heads of queries × size of a head, and "keys" is
heads of keys × size of a head. The queries need not be as wide as the model: the small
model of the tests is 256 wide, with queries of 384.

The table of tokens is also the output table: the reference runtime uses it for both
when the file has no `output.weight`, and the pinned file has none.

**No other tensor.** A file with a tensor that is not in the table gives no
configuration: a bias, a separate output table, a fused projection, a block after the
last one, a block number written with a zero in front. A bias would change the result
and the engine would not add it.

The pinned file holds 2 + 11 × 28 = 310 tensors, and each one is of a sort above.

**Rows of whole blocks.** A 1-bit table stores 128 values of a row in one block, and the
[reader](GGUF.md) refuses a table whose rows are not a multiple of 128 values, before any
configuration is read. A row is the width for six tables, the queries for the output
projection and the feed-forward for its last table. So the width, the queries and the
feed-forward of a model that a file can hold are multiples of 128: a feed-forward of 513
values has no file. R04 holds it for each of the three.

## Refusals

`ModelConfiguration::read` returns a `ModelRefusal` and no configuration. A file with
several faults gets the first one in this order.

| Order | Fault | Refusal |
|---|---|---|
| 1 | the architecture is absent, is not a text, or is not `qwen3` | `UnsupportedArchitecture` |
| 2 | a key of the table is absent | `MissingKey`, with the key |
| 2 | a key of the table has another type, is zero, is an empty list, or is an epsilon that is not a number of zero or more | `InvalidKey`, with the key |
| 2 | the extension is a text that is not `yarn` | `UnsupportedScaling` |
| 3 | a key of the `qwen3.` or of the `prism.` family that is not read | `UnknownKey`, with the place of the pair in the file |
| 4 | keys and values of different lengths; heads of queries that the heads of keys do not divide | `KeysDisagree`, with the two keys |
| 4 | a row of heads longer than the machine can count | `SizeOverflow` |
| 5 | a head of an odd number of values; a frequency base that is not a number over 1; a factor that is not a number of 1 or more, or is one of the three largest floats | `InvalidKey`, with the key |
| 6 | a tensor of the table is absent, or has other dimensions | `TensorMismatch`, with the block and the tensor |
| 6 | a tensor of the table is stored otherwise | `TensorStorage`, with the block and the tensor |
| 7 | a tensor that is not in the table | `UnknownTensor`, with its place in the file |

At step 2 the keys are read in the order of the table above, and each is judged when it
is read. At step 6 the two tensors outside the blocks come first, then each block in
turn, in the order of the table of tensors; for one tensor, its absence, then how it is
stored, then its dimensions.

The walk through the blocks stops at the first absent tensor. It looks up at most one
name more than the directory holds tensors, whatever number of blocks the keys declare:
a file that declares 4,294,967,295 blocks and holds two is refused at the third.

## The independent computation

[model_configuration.py](../scripts/model_configuration.py) and [model_census.py](../scripts/model_census.py) write all of this a second time in
Python, with no code of the crate. They read a manifest instead of a file: the list of
keys and tensors that the reader of llama.cpp wrote for the pinned file. They refuse
what this page refuses, and write a [record](../fixtures/configuration/README.md): the keys read, the 13
sorts of tensors, the figures and the words of the two plans. Before a word of a plan is
written, the exact checks of the oracles of the attention and of the positions require
it.

Two records are kept: the one of the pinned model, and the one of a small model whose
sizes all differ, so that a dimension taken for another is seen.

**A manifest must describe a file that the reader accepts.** A manifest states more than
the keys and the dimensions: the bytes of each tensor, the blocks of each 1-bit table,
the bytes of the list of tokens and, in its header line, the version of the file and
three counts. The script gives no record when one of them cannot be, or when the header
line and the other lines disagree:

| What a manifest states | What the script requires |
|---|---|
| the dimensions of a tensor | fewer than 2^63 values: the reader counts them in a signed 64-bit number, as the reference does |
| the rows of a 1-bit table | a multiple of 128 values, as the reader requires |
| the blocks of a 1-bit table | its values divided by 128 |
| the bytes of a tensor | 18 for each block of a 1-bit table, 4 for each value of a gain |
| the type, the bytes, the dimensions and each later field of a tensor | given once: a second one is not read in place of the first |
| the list of tokens | four fields: `STRING`, how many texts, their bytes, a checksum of 8 hexadecimal digits; at least 8 bytes for each text, the length that is stored before it |
| the header line | given once, each of its fields once; version 3, the only one that the reader accepts; the pairs, the tensors and the bytes of the tensors that the other lines hold, counted |

The script opens the manifest once. The header line and the other lines that it holds
against each other come from the same reading: a file replaced while the script runs
cannot give the lines of one version the header of another. The test replaces the file
as soon as it is opened, counts the openings, and requires the answer that the first
version gets alone.

The test of the script writes the manifest of a model from its figures, apart from the
script, and holds it equal to the small manifest that is kept. It gives the keys, the
plans and the census of the script 216 models whose rows are whole blocks, which are
accepted, and the same 216 with one row moved off a multiple of 128, every size
following: each is refused by naming the first such row.

The Rust tests then go both ways. They build a directory from the keys and the tensors
of a record, read its configuration and must find the lines of the record. And they
take each tensor of a record in turn, remove it, store it otherwise or change one
dimension, and must be refused.

```sh
python3 scripts/model_configuration.py --check fixtures/bonsai-1.7b/configuration.tsv
python3 scripts/model_configuration.py --manifest fixtures/configuration/small_manifest.tsv \
  --check fixtures/configuration/small_model.tsv
python3 scripts/tests/test_model_configuration.py
```

## On the real file

Scenario R05 reads the directory of the real pinned file, up to its first tensor, and
must find the lines of its record. It needs the file of 248 megabytes, so a default test
run reports it as ignored. The [workflow of the real model](../.github/workflows/model.yml) runs it on x86-64 and
ARM64.

```sh
bash scripts/fetch_pinned_model.sh /path/to/bonsai
TACOSGPU_BONSAI_GGUF=/path/to/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_configuration -- --ignored
```

## What this page does not say

- Nothing was computed with these figures yet. A configuration says that a file has
  the keys and the tensors of a dense Qwen3. It does not say that its weights are right.
- Only the pinned file was read. No file of another size of Qwen3 was fetched, and
  nothing is claimed about one.
- A model without extension of the positions is refused, though the positions know that
  case: no pinned file declares it, and none was run by the reference runtime.
- Matrices in 32 or 16 bits and gains in 16 bits are refused: the engine has one
  product, with 1-bit tables.
- The Python script writes no record for a frequency base so close to 1 that the oracle
  of the positions refuses its plan: a [limit of that oracle](POSITIONS.md#limits). The engine reads such a
  file. The tests hold one such base on both sides, the float after 1.
- The Python script writes no record for a head of over 256 values, twice the head of
  the pinned model. Its exact checks of the tables of the positions cost a time that
  grows fast with a head: about 1 second for 128 values, 4 for 256, 23 for 512 and over
  2 minutes for 1024, with Python 3.9 on one x86-64 virtual machine. The script refuses
  at once past its limit. The engine has no such limit.
- A manifest holds the position of each tensor in the file, and its header line the
  alignment, the place of the data and the length of the file. The script reads none of
  them: the small manifest, which describes no file, has zeros for the positions and
  neither of the last two. The bytes and the dimensions of a tensor are read as Python
  reads a whole number: `+180` and `0180` are 180.
- The sampling keys of the pinned file (`general.sampling.`) are not read here.
