# The formats of the KV cache

The keys and values of a text are kept in one format, chosen by the setting `kv-format`.

| Word | What is kept |
|---|---|
| `f32` | 32-bit floats, in the row of floats of the session. The default of the command line |
| `f16` | 16-bit floats, in half the room |
| `h4` | pages of 128 tokens in a code of 4 bits, an eighth of the room and a little more. The comfortable mode |
| `h2` | the same in a code of 2 bits, a fourteenth of the room. The aggressive mode |

## What is known of them

- `f32` gives the outputs that the engine gave before the setting existed, to the bit.
- `f16` is offered, not proposed as the default: its trial, K1 and K2 of the
  [conjectures](../research/conjectures/ARBRE.fr.md), has not run.
- `h4` was judged on one text, with the 9B at 32,768 positions: 98.29 % of the first choices of `f32` over the
  4,096 positions compared. That is under the 98.5 % that the trial asked for. The format is offered with this
  loss known, on a choice and not on that rule.
- `h2` has no measure of its quality. The 2 bits that were tried had matrices calibrated for the model, and
  `h2` has none.
- No format was judged at 262,144 positions, nor on the 27B. No speed was measured.
- The processor of the command line has `f16`, `h4` and `h2`. A graphics card has `h4` and `h2` for the hybrid
  files alone, [as pages](WEBGPU.md#keys-and-values-in-pages): it refuses `f16` by the name of the setting, and the
  1.7B takes `f32` there. The processor of the web module takes `f32` alone.

## The bytes

For one head of `d` numbers, the keys or the values alone, a context of `N` tokens, `P = (N - 1) div 128` pages
that close, and a code of `b` bits:

| Format | Bytes |
|---|---|
| `f32` | `4 d N` |
| `f16` | `2 d N` |
| `h4`, `h2` | `2 d min(N, 128)`; and when `P > 0`, `8 d + P (2 d + 128 (2 + d b / 8))` |

At the whole context that each file declares:

| File | `f32` | `f16` | `h4` | `h2` |
|---|---:|---:|---:|---:|
| 1.7B, 32,768 tokens | 7,516,192,768 | 3,758,096,384 | 1,009,483,776 | 541,556,736 |
| 2B, 262,144 | 6,442,450,944 | 3,221,225,472 | 844,265,472 | 441,808,896 |
| 4B and 9B, 262,144 | 17,179,869,184 | 8,589,934,592 | 2,251,374,592 | 1,178,157,056 |
| 27B, 262,144 | 34,359,738,368 | 17,179,869,184 | 4,502,749,184 | 2,356,314,112 |

`KvLayout::bytes` is this count, and the memory plan uses it. A token needs a desk beside the cache, counted with
the working rows: its keys and values before they are rounded, and in pages three lines of a head.

## One number of 16 bits

To the nearest, ties to even, in whole numbers. A number that rounds under 2^-14 is stored as zero, without a sign;
one above 65,504 is stored as 65,504. An infinite number or one that is not a number is refused
(`NonFiniteInput`) before it is rounded, as in 32 bits. The means and the scales of a page follow the same rule.

## One page

The keys, or the values, of one head for 128 tokens.

1. The mean of each number of the head over the page, in 16 bits.
2. Each row less the mean, mixed: each number takes a fixed sign, then the normalized matrix of Walsh-Hadamard
   turns the head. No file gives anything for it, and the size of the head alone decides.
3. The code of each number: its sign in the high bit, then the rank of its size among 8 levels, or 2. The size is
   divided by the quadratic mean of its row. The levels are those of Lloyd and Max for a normal law:
   [levels.tsv](../fixtures/kv/levels.tsv).
4. One scale for each row, by least squares, in 16 bits.

The attention never decodes a page. It mixes the query once for each head, and multiplies it by the codes. For the
values, it adds the codes by their shares, brings the sum back once, and adds each mean with the share of its page.
The first four tokens of a text are also kept in 16 bits, and read there.

A page closes once: when the token that fills it has gone through every block, and if the context has room for
another token. So a text of at most 128 tokens is kept in 16 bits. When a number of a page leaves the 32-bit range,
the token is refused (`NonFiniteOutput`): a dense cache still holds the tokens before it, a hybrid session is spoiled.

The core also has `m4` and `m2`: the same pages, mixed by a matrix calibrated for each head, which the caller lends.
No file of matrices is read yet, so the setting does not take these words.

## Where the words are

The formats other than `f32` take words of 32 bits, as a buffer of a graphics card does. Two 16-bit numbers share a
word, the first in the low bits, as `unpack2x16float` reads them. The blocks that keep keys and values follow one
another. In each block:

| Order | `f16` | `h4`, `h2` |
|---|---|---|
| 1 | the keys of each token of the context, a row after the other | the page that fills: the keys of `min(N, 128)` tokens, then their values, in 16 bits |
| 2 | the values, in the same way | when `P > 0`, the keys of the first four tokens, then their values, in 16 bits |
| 3 | | the `P` closed pages, in the order of the text |

A closed page has the keys of every head, then the values of every head. Each of these has the mean, `d` numbers of 16
bits; the scales, 128 of them; then the codes, row by row, the first number in the low bits.

## In the core

| Name | What it is |
|---|---|
| `KvStorage` | a format, and its word |
| `KvLayout`, from `kv_layout` of a configuration | how many words, numbers of desk and mixes a context takes in a format |
| `KvRoom::new`, `KvRoom::mixed` | the rows that the caller lends, for `f16`, `h4` and `h2`; or for `m4` and `m2`, with a mix for the keys and for the values of each head |
| `KvCache::stored`, `HybridSession::stored` | a session in this room |
| `KvMix`, `HadamardMix`, `MatrixMix` | what mixes a row, brings it back and turns a query: with signs and Walsh-Hadamard, or with a matrix and its inverse |
| `KvPage`, `ClosedPages`, `KvLevels` | a page alone, and its levels |
| `Half` | one number in 16 bits |

The core allocates nothing for them. The expected words come from [Python programs](../fixtures/kv/README.md) that share
no code with it.
