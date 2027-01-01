# The formats of the KV cache

The keys and values of a text are kept in one format, chosen by the setting `kv-format`.

| Word | What is kept |
|---|---|
| `f32` | 32-bit floats, in the row of floats of the session. The default of the command line |
| `f16` | 16-bit floats, in half the room |

## What is known of them

- `f32` gives the outputs that the engine gave before the setting existed, to the bit.
- `f16` is offered, not proposed as the default: its trial, K1 and K2 of the
  [conjectures](../research/conjectures/ARBRE.fr.md), has not run.
- No speed was measured.
- Only the processor of the command line has `f16`. `--backend gpu` refuses it by the name of the setting: the
  kernels of the card take `f32`. So does the web module, on the card and on the processor.

## The bytes

The keys and the values of a context of `N` tokens take `8 B H d N` bytes in `f32` and `4 B H d N` in `f16`, for `B`
blocks that keep some, `H` heads of keys and heads of `d` numbers. `KvLayout::bytes` is this count, and the memory
plan uses it. In `f16`, a token also needs a desk beside the cache: its keys and values before they are rounded,
`2 H d` floats, counted with the working rows.

## One number of 16 bits

To the nearest, ties to even, in whole numbers. A number that rounds under 2^-14 is stored as zero, without a sign;
one above 65,504 is stored as 65,504. An infinite number or one that is not a number is refused
(`NonFiniteInput`) before it is rounded, as in 32 bits.

## Where the words are

`f16` takes words of 32 bits, as a buffer of a graphics card does. Two numbers share a word, the first in the low
bits, as `unpack2x16float` reads them. The blocks that keep keys and values follow one another. Each has the keys of
every token of the context, a row after the other in the order of the text, then the values in the same way.

## In the core

| Name | What it is |
|---|---|
| `KvStorage` | a format, and its word |
| `KvLayout`, from `kv_layout` of a configuration | how many words and numbers of desk a context takes in a format |
| `KvRoom::new` | the rows that the caller lends, in `f16` |
| `KvCache::stored`, `HybridSession::stored` | a session in this room |
| `Half` | one number in 16 bits |

The core allocates nothing for them. The expected words come from [Python programs](../fixtures/kv/README.md) that share
no code with it.
