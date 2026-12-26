# Record of one block of the small model

`small_block.tsv` says what the [small model](../configuration/README.md) must give when each of its tables multiplies a
row, when three tokens go through its two blocks, and for the output scores of each token.
It is a small text file, written by [model_block.py](../../scripts/model_block.py). The script shares no code with
the engine. The [block page](../../docs/BLOCK.md) explains each step.

This folder holds no weight. The file of the small model is the one of the
[record of the weights](../weights/README.md): the script and the Rust tests each build it, and the `file`
line here is the `file` line there.

## Lines of the record

Fields are separated by tabs. Lines that start with `#` are comments.

| First field | Then |
|---|---|
| `file` | the length of the file of the small model in bytes, and the fingerprint of all its bytes |
| `product` | a table, the row that it multiplies, and the fingerprint of the result: one value per row of the table |
| `written` | a name, the table of tokens, a row written word for word, and the result word for word |
| `text` | the tokens of a text, and the position of each |
| `step` | one token through one block: the block, the token, its position, how many tokens it sees, itself among them, and the fingerprints of its state after the block, of its key and of its value |
| `alone` | the second token of the text in front of block 0 again, at its position, seeing no token: the block, the token, its position, the one token that it sees, itself, and the fingerprint of its state after the block |
| `edge` | a name, then one more token in front of block 0, which sees the three of the text: its position, how many tokens it sees, and the fingerprints of its state after the block, of its key and of its value |
| `scores` | a token, its position, and its five output scores, word for word |
| `direct` | a token, and the five output scores of its row as the table of tokens holds it, with no block between |
| `working` | a count of visible tokens, and how many values the working row of a block holds for it |

The `product` lines are in the order in which the engine gives its tables. The row of
the table at place `n`, from 0, is drawn between -1 and 1 from the seed
`c2b2ae35 × (n + 1)`, kept to 32 bits: `draw:<count>:<seed>:<low>:<high>`, as in the
[fixture of the operators](../operators/README.md). A fingerprint is 64 bits over the 32-bit words of the
values, in order, as in that fixture.

## The five written rows

The product of a table adds 32-bit products, in order, in a 64-bit sum that is rounded
once. A drawn row gives nearly the same result however its products are added. Each
written row gives another word with another way to add:

| Name | The products | Told apart from |
|---|---|---|
| `order` | large, small, minus large, small | the products added from the last to the first, or two by two |
| `sum` | large, small, minus large | the products added in a 32-bit sum |
| `rounding` | a product that 32 bits round, less the weight | products kept in 64 bits, or the values added first and multiplied once by the scale |
| `lanes` | large, small, then sixteen columns further minus large, small | the products added in 2, 4, 8 or 16 sums kept apart, then the sums added |
| `groups` | small in the first group of 128 weights; large, minus large, small in the second | the products of each group added in a sum of their own, then the groups added |

The script refuses to write a row that does not tell these apart, and
[its test](../../scripts/tests/test_model_block.py) gives it a mirror that adds each other way.

## The text

Three tokens, 4, 0 and 2, at the positions 0, 3 and 11: a position is not the place of
a token among the rows. Each token starts from its row of the table of tokens and goes
through block 0, then block 1. In a block, it sees the tokens before it: the keys and
the values that this block made for them. The scores of a token are computed from its
state after the last block.

One `alone` line follows the six steps: token 0 at position 3 through block 0, from the
same row, with no token before it. Its state is another one than in its step, where it
sees token 4; its key and its value are the same, so the line does not repeat them. The
script refuses to write a record where two results hold the same values: a second token
that saw nothing of the first would give that state twice. Nothing else of what a token
saw is held that way: the comparison with this record holds it.

Two `edge` lines follow it. Each is one more token in front of block 0, which
sees the three of the text:

| Name | The state that goes in | Position |
|---|---|---|
| `last-position` | the row of token 1 | 4,294,967,295, the largest that 32 bits hold |
| `zeros` | 256 zeros | 12 |

One `direct` line follows the scores of the three tokens: the scores of the row of
token 0, taken from the table of tokens as it is. The states after the blocks are large,
and the epsilon of the output normalization is lost in them. That row is small: its
scores depend on the epsilon.

## Who reads the record

- The script itself, with `--check`: it builds the file again and compares. Each value
  of a product must be, word for word, the one that the same additions give on whole
  numbers. Every other step goes through the exact check of the slice that it comes
  from: the [operators](../operators/README.md), the [positions](../positions/README.md), the [attention](../attention/README.md). The
  normalization and the gated activation are held to the distance that their page
  states, not to the word. The script takes a little under two minutes.
- The Rust tests of scenarios B01 to B06, [tests/block.rs](../../crates/tacosgpu-core/tests/block.rs): they build the file, read
  its weights with the crate, and must find every line.

Do not edit the record by hand. Write it again with `--write`, or compare it with `--check`:

```sh
python3 scripts/model_block.py --check fixtures/block/small_block.tsv
```

The script takes no manifest: it computes on the small model only. It holds every value
as a Python number and goes through the reading of the [script of the weights](../../scripts/model_weights.py), which
refuses a model of more than 2,000,000 values before it draws one weight.
