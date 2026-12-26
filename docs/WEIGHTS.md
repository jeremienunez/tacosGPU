# Weights of a model

The second slice of TG-005. The [configuration](CONFIGURATION.md) says which tensors a file must hold.
This page says how the engine gives each of them to the [operators](OPERATORS.md) that compute
with it, and what it checks before it does.

| Function | What it does |
|---|---|
| `ModelWeights::read` | reads the configuration, looks for every payload, then checks every scale and every gain |
| `configuration` | the configuration of the file, kept with its weights |
| `tokens`, `output_gains` | the two tensors outside the blocks |
| `block` | the 7 tables and the 4 gains of one block, as a `BlockWeights` |
| `Gains::len`, `Gains::write` | how many gains, and their writing into a row of the caller |

They are in [model/](../crates/tacosgpu-core/src/model/). Nothing here computes with a table: the
product of a table by a row through these views, and the block on one token, are on the
[block page](BLOCK.md), the next slice.

## In plain words

After its directory, a model file holds the payload of each tensor: the bytes of its
weights. The [pinned model](MODEL.md) has 310 of them, in 242,357,152 bytes.

The engine does not copy these bytes. It gives a *view* of each tensor: a small value
that says where the bytes are and how to read them. Two sorts of views are enough:

- **A table**, for a matrix stored in 1 bit per weight. It is the `Q1Matrix` of the
  [format page](FORMAT.md), which the lookup of tokens already takes.
- **Gains**, for the row of 32-bit floats of a normalization. The file stores them low
  byte first, at a place that need not suit a float in memory. So they are not read in
  place: they are written into a row of the caller, which the normalization then reads.

Reading the weights answers three questions, in this order:

1. **Is this a file that the engine computes with?** The configuration is read first,
   with all its refusals.
2. **Are all the bytes there?** Each payload must be whole in the bytes given.
3. **Is each weight a number?** Each scale of each table and each gain must be finite.

A file that fails one of them gives no weight, and the refusal names the tensor.

Weights cannot be written by hand: their fields are private, and the only way to get
them is to read a file. They keep the configuration that was read with them, so the
figures and the weights that drive a computation are always those of one checked file.

## Names in the file and in the engine

| In the file | In the engine | View | Rows × columns, or values |
|---|---|---|---|
| `token_embd.weight` | `tokens()` | table | tokens × width |
| `output_norm.weight` | `output_gains()` | gains | width |
| `blk.N.attn_norm.weight` | `block(N)`, `attention_gains()` | gains | width |
| `blk.N.attn_q.weight` | `queries()` | table | queries × width |
| `blk.N.attn_k.weight` | `keys()` | table | keys × width |
| `blk.N.attn_v.weight` | `values()` | table | keys × width |
| `blk.N.attn_q_norm.weight` | `query_gains()` | gains | size of a head |
| `blk.N.attn_k_norm.weight` | `key_gains()` | gains | size of a head |
| `blk.N.attn_output.weight` | `attention_output()` | table | width × queries |
| `blk.N.ffn_norm.weight` | `feed_forward_gains()` | gains | width |
| `blk.N.ffn_gate.weight` | `gate()` | table | feed-forward × width |
| `blk.N.ffn_up.weight` | `up()` | table | feed-forward × width |
| `blk.N.ffn_down.weight` | `down()` | table | width × feed-forward |

The order is the one in which a block uses its weights. It is also the order in which
faults are looked for.

A table has one row per value that it gives and one column per value that it takes. The
file states the columns first: the table of tokens of the pinned model is written
`2048 × 151669` in its directory, and is a view of 151,669 rows of 2,048 weights.

The table of tokens is also the output table: the file has no other, and the
configuration refuses a file that has one.

`block(N)` counts from 0. Past the last block it gives nothing.

## What a view borrows

A view borrows the bytes of the file and nothing else. It stays valid as long as these
bytes do. The directory and its index can be dropped: a block asked before is still
readable. V01 holds it.

The caller holds the bytes: the engine opens no file. With the [reader](GGUF.md) that takes a
whole file, every payload is there. With the reader that takes a directory alone, the
configuration can be read, and the weights are refused as cut short.

## What is checked at reading

`ModelWeights::read` walks the tensors twice, each time in the order of the table above:
the two outside the blocks, then block 0, block 1, and so on.

1. **First walk: every payload is whole.** Nothing of a payload is read. A file cut short
   is refused before a single weight is looked at.
2. **Second walk: every value is a number.** For a table, the scale in front of each
   block of 128 weights: 2 bytes out of 18. The 16 bytes of signs that follow need no
   check: every bit is a weight. For gains, each value.

For the pinned model that is 13,436,752 scales and 123,904 gains. V04 counts them.

After that, asking for a view checks nothing again. `block(N)` finds its eleven tensors
by their names in the index of the directory. No weight is read.

One measure, on the x86-64 machine of the development, in release mode, the file already
in memory: reading the weights of the pinned model took 61 milliseconds, and asking for
its 28 blocks 0.2 millisecond. With a second walk of the scales each time a table is
asked, the 28 blocks took 32 milliseconds: that is why a view is built without it.

**Accepted**, because the format allows them and the operators compute with them:

- a scale that is negative, zero, or smaller than the smallest normal half-float, and
  the largest finite scale;
- a gain that is negative, zero, the largest or the smallest float.

The pinned file has none of these scales: each of its 13,436,752 scales is finite and
over zero. That was measured once, on 2026-12-25.

## Refusals

`ModelWeights::read` returns a `ModelRefusal` and no weight. A file with several faults
gets the first one in this order.

| Order | Fault | Refusal |
|---|---|---|
| 1 | anything that the configuration refuses | [its refusals](CONFIGURATION.md#refusals), in their own order |
| 2 | the bytes given end before a payload does | `TensorTruncated`, with the block and the tensor |
| 3 | a scale of a table, or a gain, is infinite or not a number | `TensorNotFinite`, with the block and the tensor |

At steps 2 and 3 the tensor that is named is the first at fault in the order of the
table of names, not the first in the file. V03 reads a file whose tensors are stored in
the opposite order and must get the same name.

Step 2 comes whole before step 3: a file whose first table holds a scale that is no
number, and whose last payload is cut, is refused as cut.

A payload that ends exactly with the bytes given is whole. One byte less and it is cut.

`Gains::write` refuses a row of another length with `InvalidLength`, and leaves the row
as it was.

## The independent computation

[model_weights.py](../scripts/model_weights.py) and [weights_file.py](../scripts/weights_file.py) write all of this a second time in
Python, with no code of the crate.

The small model of the [configuration](../fixtures/configuration/README.md) gets a file: its directory, then a payload
for each of its 24 tensors, drawn from a seed of its own. Its sizes all differ, so a
table taken for another is seen. The file is 192,768 bytes and is not kept in the
repository: the [record](../fixtures/weights/README.md) states how to draw it, and its length and fingerprint.

The script then reads the file back with the [independent reader](../scripts/oracle_gguf.py) of the first slice,
and records:

- for each of the 15 tables, its rows, its columns and a fingerprint of all its weights;
  for each of the 9 gains, how many values and their fingerprint. No two of the 24
  fingerprints are equal: the script refuses to write a record otherwise;
- the rows that the lookup of tokens gives for tokens 4, 0, 2, 2;
- what the normalization gives with each of the 9 gains, on a drawn row.

Before a weight is recorded, it must be word for word the scale of its block or its
opposite, as its bit says. The scale is read from its bits in another way than the
decoding reads it. The lookup and the normalization go through the exact checks of the
oracles of the [positions](POSITIONS.md) and of the [operators](OPERATORS.md).

The script refuses what this page refuses, in the same order: a manifest that the
script of the configuration refuses, then a file cut short, then a value that is no
number. It opens the manifest once and the record once.

The script reads small models only. It holds every value of a model as a Python number,
so it first counts the values that the tensors of the manifest hold. A model of more
than 2,000,000 values is refused before one weight is drawn, and no record is written:
`model exceeds oracle limit of 2000000 values`. The small model holds 1,313,536 values.
The pinned model holds 1,720,028,160: the script refuses its manifest, and what its
views must hold comes from another source, on the real file (next section). This limit
is of the script alone: the engine reads the pinned file.

The limit counts values, not bytes of memory. Measured once, on one machine: a model of
exactly 2,000,000 values is recorded in 10 to 13 seconds and takes up to 74 MiB, the
small model up to 58 MiB, and the manifest of the pinned model is refused in about one
second. Before the limit, that manifest made the script draw weights until the memory
was exhausted.

The Rust tests build the same file from the record and must find its length and its
fingerprint, then every line: the 24 views, the lookup, the 9 normalizations, word for
word.

The test of the script cuts the file before each payload ends, puts each value that is
no number in each tensor, alters each line of the record and each draw, and puts a wrong
value in each mirror to see the exact check refuse it. It gives the script a model of
exactly 2,000,000 values, models of 128 values less and more, the limit moved to one
value under the count of a model, and the manifests of the pinned model and of a far
larger one with 48 MiB of memory: over the limit nothing is drawn and nothing is written.

```sh
python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv
python3 scripts/tests/test_model_weights.py
```

## On the real file

Scenario V04 reads the weights of the real pinned file. It must find 197 tables and 113
gains with the sizes of the [reference manifest](../fixtures/bonsai-1.7b/README.md), which the reader of llama.cpp wrote.

Then it holds every weight against that manifest. Each table is decoded row by row
through its view, packed again as the format packs it, and must have the checksum that
the reference reader recorded for the payload. Each gain is written into a row and
must have the checksum of its tensor. The first row of each table has its own recorded
checksum.

The test needs the file of 248 megabytes, so a default test run reports it as ignored.
The [workflow of the real model](../.github/workflows/model.yml) runs it on x86-64 and ARM64.

```sh
bash scripts/fetch_pinned_model.sh /path/to/bonsai
TACOSGPU_BONSAI_GGUF=/path/to/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_weights -- --ignored
```

## What this page does not say

- This slice computed nothing with a table through its view, apart from the lookup of
  four tokens in the small model. The product, the block and the output scores came
  with the next slice: the [block page](BLOCK.md).
- A view says which weights the file holds. It does not say that these weights make a
  good model.
- The times above are one measure on one machine. Nothing was measured on a phone or
  in a browser.
- The row that receives the gains is not in the [memory plan](MEMORY.md). It is part of the
  working row of a block, whose length the [block page](BLOCK.md) gives.
- The Python check of the normalization holds a result within the distance that the
  [operators page](OPERATORS.md) states, not to the word. A result one step away from the right one
  would pass that check. The Rust test and the script must still give the same words.
- The Python script never wrote the weights of the pinned model a second time: it
  refuses a model of more than 2,000,000 values. With less memory than a model under
  that limit needs, it still stops with the memory error of Python, not with words.
- V04 packs a table again from scales over zero, which is what the pinned file holds. A
  file with a negative scale would fail that test without being wrong.
- Only the pinned file was read. The caller holds the whole file, 248 megabytes for
  the pinned model: how a phone or a browser does that is not decided here.
