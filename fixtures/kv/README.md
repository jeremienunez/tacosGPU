# What the formats of the KV cache must give

Written by [kv_oracle.py](../../scripts/kv_oracle.py), which shares no code with the Rust crate.
Do not edit these files by hand.

```sh
python3 scripts/kv_oracle.py --check fixtures/kv
python3 scripts/kv_oracle.py --write fixtures/kv
```

Fields are separated by tabs. A line that starts with `#` is a comment. A 32-bit value is its word,
eight hexadecimal digits; a 16-bit one has four.

## sixteen_bits.tsv

| Line | Fields |
|---|---|
| `value` | a 32-bit value, the 16 bits that store it, the 32-bit value read back |
| `sweep` | first word, last word, step, how many values, and the fingerprint of those read back |

The [script](../../scripts/kv_sixteen_bits.py) packs each number with the binary16 of Python, to the
nearest, ties to even. One that rounds to less than 2^-14, the smallest normal number, is stored as
zero, without a sign: every number under 2^-14 - 2^-25. Above 65,504 a number is stored as 65,504. The fingerprint is the one of the [operators](../operators/README.md#values).

## dense_sixteen_bits.tsv

Two texts through the two blocks of the small dense model, each key and value read back from its 16
bits, by the token itself as by those that follow. The lines `text`, `step` and `scores` are those of
the [session](../session/README.md#lines-of-the-record); `key` and `value` are the fingerprints of the
numbers read back. A `text` ends with the tokens that the model chose, the last one apart:

| Line | Fields |
|---|---|
| `generated` | the text, how many of its tokens were given, and the tokens chosen after them |

The [script](../../scripts/kv_sessions.py) computes in 32 bits as the engine does: the test wants the
same words.

## hybrid_sixteen_bits.tsv

The text of each [small hybrid model](../hybrid/README.md), then the tokens that it chooses, under the
rule `float`.

| Line | Fields |
|---|---|
| `text` | the model, the tokens given, the tokens chosen after them |
| `parted` | the model, a text whose next token is not the same in both formats, that token in 32 bits, then in 16 |
| `state` | the model, the name of a row, how many values it has, and the values |

| Row | What it holds |
|---|---|
| `kept` | for each token, each block of attention: its keys, then its values, before they are stored |
| `scores`, `last` | for each token: its scores, and its state after the last normalization |

This reference computes in 64 bits, so a value close to the middle of two 16-bit numbers may go to the
other one in the engine. `kept` is therefore written before the rounding: the test wants the 16-bit
number nearest to a value within the bound `states` of the
[tolerances](../hybrid/tolerances.tsv). The same bound holds the two other rows. The exact format
leaves it on model `b`.

## levels.tsv

The levels of a code of 4 and of 2 bits, for numbers of unit spread. One bit of the code is the sign.

| Line | Fields |
|---|---|
| `cuts` | the bits of the code, and the sizes where it changes, 32-bit words one after another |
| `sizes` | the bits of the code, and the sizes that it names, in the same order |

The [script](../../scripts/kv_levels.py) finds them as the trials that judged the formats did: the
levels of Lloyd and Max for a normal law, on a grid of 10^-4. No data of a model enters them.

## pages.tsv

Pages of 128 keys, or values, of one head, closed in a code of 4 and of 2 bits, then read. Words
follow one another without a mark between them.

| Line | Fields |
|---|---|
| `mix` | the numbers of a head, a matrix, and its inverse, by rows, in 32 bits |
| `signs` | the numbers of a head, a row, and the row mixed without a file, in 32 bits |
| `rows` | the name of a page, the numbers of its head, and its rows in 16 bits |
| `page` | the name, the bits of the code, and the 32-bit words of the closed page |
| `read` | the bits, the pages in the order of the text, how many of their first tokens are not read, then in 32 bits: a query, the same turned, a share for each token, a score for each token read, and the rows added together |

The words of a page hold the mean of each number of the head, then a scale for each row, both in 16
bits; then the codes of the rows. The first number of a word is in its low bits. The pages: numbers of
one size (`even`), one number of the head far from the others (`far`), one row again and again
(`same`), the largest numbers, whose scales are cut at 65,504 (`large`), and a longer head (`long`).

The [script](../../scripts/kv_pages.py) rounds each product to 32 bits and adds in 64, as the engine
does: the test wants the same words. The mix without a file, of `h4` and `h2`, is written in
[kv_mix.py](../../scripts/kv_mix.py), with the signs of the trial that judged the format.

## paged_texts.tsv

Texts longer than a page through the [small dense model](../session/README.md) and two
[small hybrid models](../hybrid/README.md), `a` and `b`, with their keys and values in pages.

| Line | Fields |
|---|---|
| `text` | the model, and the tokens given to it |
| `chosen` | the model, the bits of the code (`h4` or `h2`: mixed without a file), and the tokens that the model chooses after the text |
| `seen`, a token | the model, the bits, and the place of the token; then for the dense model the fingerprint of the state and the scores, for a hybrid one the state after its last normalization, in 32 bits |
| `seen`, `page` | the dense model, the bits, a block and a page; then how many words the closed pages take, the keys of every head, then their values, and the fingerprint of these words |

The matrix of each head is made of signs of Hadamard times powers of two, so that no product of it
is rounded, and differs from one head to the next. The tokens recorded are the one that fills a page
and the five after it.

The [script](../../scripts/kv_paged.py) computes the dense model in 32 bits, as the engine: the test
wants the same words. It computes the hybrid ones in 64 bits: until a page is read, the test holds the
engine to the bound `states` of [tolerances.tsv](../hybrid/tolerances.tsv). After that it allows
1e-3 of the largest value. The rows of the two writings differ by the rounding of their sums, so a few
numbers fall on the other side of a limit between two codes and move by a whole level. The states of the two
formats are more than ten times further apart. This file takes about half a minute on three
threads; `--only pages.tsv` checks or writes one file alone.
