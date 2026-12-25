# Records of configuration

A record says what the file of a model fixes about the computation. It is a small
text file, written by [model_configuration.py](../../scripts/model_configuration.py) from a manifest: the list of the keys
and of the tensors of a model file. The script shares no code with the engine. The
[configuration page](../../docs/CONFIGURATION.md) explains what is read and what is refused.

| File | What it holds | Written from |
|---|---|---|
| `small_manifest.tsv` | the manifest of a small model that exists only as these lines | kept by hand |
| `small_model.tsv` | the record of that small model | `small_manifest.tsv` |
| [`../bonsai-1.7b/configuration.tsv`](../bonsai-1.7b/configuration.tsv) | the record of the [pinned model](../../docs/MODEL.md) | its [reference manifest](../bonsai-1.7b/reference_directory.tsv), which the reader of llama.cpp wrote |

None of these files holds a weight.

## The small model

The pinned model has the same size, 2048, in four places: its width, its queries, its
output projection and its normalizations. A reader that takes one of these for another
would still read it right. The small model has a different size in each place:

| Blocks | Width | Heads of queries | Heads of keys | Values in a head | Queries | Keys | Feed-forward | Tokens | Trained context |
|---|---|---|---|---|---|---|---|---|---|
| 2 | 256 | 6 | 2 | 64 | 384 | 128 | 512 | 5 | 4096 |

Its epsilon is 0.00001, its frequency base 10000, and its positions are extended by a
factor of 2 past a trained context of 1024.

`small_manifest.tsv` has the lines of the [reference manifest](../bonsai-1.7b/README.md): `header`, `meta`
and `tensor`. No file stands behind it, so the positions and the checksums are zero.
Its sizes are those that a file would have, and the script requires them: 18 bytes for
each block of 128 values of a 1-bit table, whose rows are whole blocks; 4 bytes for each
value of a gain; for the list of tokens, at least the 8 bytes of length of each text.
Its header line counts its pairs, its tensors and the bytes of its tensors.
The [test of the script](../../scripts/tests/test_model_configuration.py) writes this manifest again from its figures and must
find these lines. Change it by hand, then write the record again:

```sh
python3 scripts/model_configuration.py --manifest fixtures/configuration/small_manifest.tsv \
  --write fixtures/configuration/small_model.tsv
```

## Lines of a record

Fields are separated by tabs. Lines that start with `#` are comments. The first two
kinds of lines say what the file holds; the others say what its configuration must give.

| First field | Then |
|---|---|
| `key` | a key that is read, its type and its value, in the order of the file. A float is the hexadecimal form of its stored bits. A text is written in full, after the script has found its length and checksum in the manifest. `STRINGS` is a list of texts: only their number counts |
| `tensor` | a sort of tensor, how it is stored and its dimensions in the order of the file. `blk.N.` stands for each block in turn |
| `figures` | blocks, width, heads of queries, heads of keys and values, values in a head, width of the feed-forward layer, tokens, trained context |
| `epsilon` | the word of the epsilon of the normalizations |
| `attention` | the word of the scale of the scores, the length of the queries of one token and of its keys |
| `positions` | the words of the frequency base and of the factor of the extension, and its trained context |
| `table` | a position, and the fingerprint of its table of cosines and sines |
| `census` | how many tensors the file holds: each one is of a sort above |

The tables are those of five positions: the first two, both sides of the trained context
of the extension, and the last position of the context of the model. A fingerprint is 64
bits over the 32-bit words of a table, in order, as in the [fixture of the positions](../positions/README.md).

## Who reads a record

- The script itself, with `--check`: it computes the lines again from the manifest and
  compares. Before it writes a word of the two plans, it requires that word from the exact
  checks of the oracles of the [attention](../attention/README.md) and of the [positions](../positions/README.md).
- The Rust tests of scenarios R01 and R02, [tests/configuration.rs](../../crates/tacosgpu-core/tests/configuration.rs): they build
  a directory from the `key` and `tensor` lines, without any payload, read its
  configuration with the crate, and must find every other line.
- The Rust test of scenario R05, [tests/model_configuration.rs](../../crates/tacosgpu-core/tests/model_configuration.rs): it reads the
  directory of the real pinned file and must find the same lines.

Do not edit a record by hand. Write it again with `--write`, or compare it with `--check`.
