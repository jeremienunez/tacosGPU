# Record of the weights of the small model

`small_weights.tsv` says what the views of the weights of the [small model](../configuration/README.md) must hold.
It is a small text file, written by [model_weights.py](../../scripts/model_weights.py). The script shares no code with
the engine. The [weights page](../../docs/WEIGHTS.md) explains what is read and what is refused.

This folder holds no weight. The small model has no file in the repository: its file is
190 KB of drawn bytes, and the record only states how to draw them. The script and the
Rust tests each build the file, and must agree on its length and on a fingerprint of all
its bytes.

## How the file is built

1. The [manifest of the small model](../configuration/small_manifest.tsv) goes through the [script of the configuration](../../scripts/model_configuration.py), which
   refuses what the engine would refuse. It gives the 15 keys that are read and the 13
   sorts of tensors.
2. [weights_file.py](../../scripts/weights_file.py) writes a GGUF v3 file from them: header, pairs, tensor entries, then
   the payload of each tensor at a multiple of 32 bytes. The tensors outside the blocks
   come first, then those of each block, in the order of the record of configuration.
3. Each payload is drawn from a seed of its own: the tensor at place `n` of the file,
   from 0, has the seed `9e3779b9 × (n + 1)`, kept to 32 bits. No two tensors hold the
   same bytes.

## Lines of the record

Fields are separated by tabs. Lines that start with `#` are comments.

| First field | Then |
|---|---|
| `file` | the length of the file in bytes, and the fingerprint of all its bytes |
| `payload` | a tensor and how its payload is drawn, in the order of the file |
| `table` | a 1-bit table: its tensor, its rows, its columns, and the fingerprint of all its weights, row after row |
| `gains` | the gains of a normalization: their tensor, how many, and the fingerprint of their values |
| `lookup` | the table of tokens, four tokens, and the fingerprint of the rows that the lookup gives for them |
| `norm` | gains, the row of values that is normalized with them, and the fingerprint of the result |
| `census` | how many tables and gains, the bytes of their payloads, and the blocks of 18 bytes of the tables |

The `table` and `gains` lines are in the order in which the engine gives its views: the
table of tokens, the gains of the last normalization, then each block in the order that
a block uses its weights.

How a payload is drawn:

- `bytes:<count>:<seed>` for a table: `count` drawn bytes, as in the
  [fixture of the positions](../positions/README.md). No scale is infinite or NaN; some are negative, some
  are smaller than the smallest normal half-float.
- `draw:<count>:<seed>:<low>:<high>` for gains: `count` values drawn in [low, high), as
  in the [fixture of the operators](../operators/README.md), each stored as four bytes, low byte first. The
  gains are drawn between -2 and 2.

The fingerprint of the file is 64 bits over its bytes: FNV-1a, one step per byte. The
fingerprint of weights or of values is 64 bits over their 32-bit words, in order, as in
the [fixture of the operators](../operators/README.md).

A `norm` line normalizes as many values as a block gives to these gains: one row of the
width of the model, or one row per head for the gains of queries and of keys. Its epsilon
is the one of the configuration. The row is drawn between -1 and 1.

## Who reads the record

- The script itself, with `--check`: it builds the file again and compares. Each weight
  that it decodes must be, word for word, the scale of its block or its opposite, as its
  bit says; the scale is then read from its bits, another way than the decoding reads it.
  The lookup and the normalization go through the exact checks of the oracles of the
  [positions](../positions/README.md) and of the [operators](../operators/README.md). The normalization is held to the distance that its
  page states, not to the word.
- The Rust tests of scenarios V01 to V03, [tests/weights.rs](../../crates/tacosgpu-core/tests/weights.rs): they build the file from
  the `payload` lines, read its weights with the crate, and must find every other line.

Do not edit the record by hand. Write it again with `--write`, or compare it with `--check`:

```sh
python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv
```

The pinned model needs no record here: what its views must hold is in its
[reference manifest](../bonsai-1.7b/README.md), from the reader of llama.cpp. The script would not write one: it
holds every value as a Python number, and refuses a model of more than 2,000,000 values
before it draws one weight. The pinned model holds 1,720,028,160.
