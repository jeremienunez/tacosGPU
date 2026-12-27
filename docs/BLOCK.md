# One token through one block

The third slice of TG-005. The [weights](WEIGHTS.md) of a model are views of its file, and the
[operators](OPERATORS.md), the [positions](POSITIONS.md) and the [attention](ATTENTION.md) each work on rows of values. This
page says how a block puts them together for one token, and how the scores of the output
are made from the last state.

| Function | What it does |
|---|---|
| `Q1Matrix::gemv_f32` | the product of a 1-bit table by a row of values |
| `ModelConfiguration::block_working_len` | how many values the working row of a block holds, for a count of visible tokens |
| `BlockWeights::advance` | one token through one block |
| `BlockWeights::configuration` | the configuration that the weights of the block were read with |
| `ModelWeights::write_scores` | the scores of the output, from the state of a token after the last block |

They are in [block/](../crates/tacosgpu-core/src/block/) and in [q1.rs](../crates/tacosgpu-core/src/q1.rs). Nothing is allocated: the caller owns
every row.

## In plain words

A model is a pile of blocks. A token enters as one row of numbers, its *state*: the row
that the table of tokens holds for it. Each block changes that state in two moves:

1. **The token looks at the tokens before it.** The block makes three rows from the
   state: the *queries* of the token, its *key* and its *value*. The key and the value
   are kept for the tokens that come after. The queries are compared with the keys of
   every token seen so far, this one included, and the token takes a share of each of
   their values. That mix is added to the state.
2. **The token is worked on alone.** The state is widened, passed through a gate, brought
   back to its width, and added to the state again.

After the last block, the state is multiplied by the table of tokens: one *score* per
token of the vocabulary. The highest score names the token that the model finds the
most likely to come next.

Every step is an operator of an earlier slice. One operation is new here: the product of
a table by a row.

## The product of a table by a row

A table has one row per value that it gives and one column per value that it takes. Each
of its weights is the scale of its group of 128 weights, or the opposite of that scale:
one bit says which.

For each row of the table:

1. each weight is multiplied by its value, in 32 bits;
2. the products are added in the order of the columns, in a 64-bit sum;
3. the sum is rounded once to 32 bits.

It is the sum of products of the [attention](ATTENTION.md), and the scalar code of the reference
runtime for a sum of products. Before this slice, the product of a 1-bit table added its
products in a 32-bit sum, and no expected value said how the additions were made:
scenarios Q11 to Q14 give sums that are exact both ways, and still pass unchanged. The
crate now has one way to add, not two.

A sum may leave the 32-bit range on the way and come back: the 64-bit sum holds it, and
the result is a result like another. The largest finite 32-bit value is accepted as a
result. A sum that 32 bits round to infinity is refused: that starts at the largest
finite value plus 2^103.

## The steps of a block

`advance` takes the state of one token and its position. In order:

| Step | What is computed | With |
|---|---|---|
| 1 | the state is normalized | the attention gains |
| 2 | three products give the queries, the key and the value of the token | the tables of queries, of keys and of values |
| 3 | the queries are normalized head by head, then turned by the position of the token | the gains of the queries |
| 4 | the key is normalized head by head, then turned by the same position | the gains of the keys |
| 5 | the attention: what the token takes from the values of the tokens that it sees | the keys and the values of these tokens, its own last |
| 6 | one product brings the mix back to the width of the model; it is added to the state | the output table of the attention |
| 7 | the new state is normalized | the feed-forward gains |
| 8 | two products give the gate and the widened row | the tables of the gate and of the widening |
| 9 | the gated activation of the two | |
| 10 | one product brings the result back to the width; it is added to the state | the table that narrows |

The value of a token is neither normalized nor turned. The names of the tables and of
the gains in a file are on the [weights page](WEIGHTS.md).

A block needs the epsilon of the normalizations, the plan of the attention and the plan
of the positions. They come with its weights, from the one reading of the file: a caller
gives no size and cannot give the figures of another file.

## The rows of the caller

| Row | Values | Written by the block |
|---|---|---|
| state | the width of the model | yes: the state after the block |
| keys | one row of keys per visible token, the token itself last | the last row only |
| values | as many, in the same order | the last row only |
| working row | `block_working_len(visible)` or more | yes; what it holds afterwards means nothing |

*Visible* tokens are the tokens that this one sees, itself among them. The rows before
the last are those that the same block wrote for the tokens before: the block reads
them and leaves them as they are. How these rows are kept and bounded for a whole text
is on the [page of the cache](SESSION.md): here, the caller holds them.

The last row of keys and of values, and the working row, may hold anything before a
call: they are not read. A working row longer than needed is taken, and its end is left
alone.

The working row holds three rows of the width of the model, two rows of queries, two
heads, two rows of the feed-forward layer, and one value per visible token:

| Model | Values of the working row | Bytes |
|---|---|---|
| small model of the tests | 2,688 and one per visible token | 10,752 and 4 per visible token |
| [pinned model](MODEL.md) | 22,784 and one per visible token | 91,136 and 4 per visible token |

For the pinned model at its trained context of 32,768 tokens, that is at most 222,208
bytes. One working row serves every block and every token: a block leaves nothing in it.

`block_working_len` refuses a count of visible tokens that makes the sum pass the
largest number of the machine (`SizeOverflow`). The largest count that it accepts is
that number less the fixed part: 2,688 for the small model, 22,784 for the pinned one.
A block never meets that refusal: rows of keys for that many tokens cannot exist.

A position is any number that 32 bits hold: B03 takes a token through a block at the
largest one. It need not be the count of the tokens seen before.

With exact numbers, the rotations would let positions count only through their
differences. The engine promises less: what a test shows. On the real file, B07 moves
the 12 tokens of its record, at the positions 0 to 11, one place further: each recorded
value stays within 0.0001 of ours and the size of each state within 0.0002, the two
distances that it requires at their own places. Twice as far apart, the same tokens
leave those distances by more than a thousand times. No other move, no other text and
no closer distance is tested.

Far enough, a difference of one place is lost. A position becomes a 32-bit float before
its angles are computed, and from 16,777,216 on that float no longer tells every
position from the next: [the limits of the positions](POSITIONS.md#limits) say so. B03 gives the same
token to a block at 16,777,216 and at 16,777,217: the same words come out, and other
words one place before and one place after. The pinned model stops at 32,768 positions.

A state of zeros is a state like another, when the epsilon of the file is over zero:
B03 holds what it gives.

## The scores of the output

`write_scores` normalizes the last state with the gains of the output, then multiplies
it by the table of tokens, which is also the output table: one score per token of the
vocabulary. The state is only read. The working row holds twice the width of the model,
or more: 4,096 values for the pinned model. The row of scores is the row of logits of
the [memory plan](MEMORY.md): 151,669 values for the pinned model.

## Refusals

**The product** refuses a row or a result of another length (`InvalidLength`), then a
value that is infinite or not a number (`NonFiniteInput`). Both come before anything is
written. A result that leaves the 32-bit range is refused with `NonFiniteOutput`: the
result may then be partly written, and is to be discarded.

**A block** looks for its refusals in this order:

| Order | Fault | Refusal |
|---|---|---|
| 1 | a state that is not one row of the width; no row of keys, or keys that are not whole rows; values that are not as many as the keys; a working row that is too short | `InvalidLength` |
| 2 | a value that is infinite or not a number in the state, or in a row of keys or of values before the last | `NonFiniteInput` |
| 3 | a result that leaves the 32-bit range, at any step | `NonFiniteOutput` |

Up to step 2 nothing is written. At step 3 the state, the last row of keys and of
values and the working row may be partly written: discard them. The rows of the tokens
seen before are never written.

**The scores** refuse a state, a row of scores or a working row of a wrong length
(`InvalidLength`), then a state that holds a value that is no number (`NonFiniteInput`),
both before anything is written; then a result out of range (`NonFiniteOutput`).

## Where the definition comes from

The order of the steps was read in two sources that share no code. Both give the same
order:

- the reference runtime, llama.cpp at its pinned commit: the graph of this family of
  models in [qwen3.cpp](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/src/models/qwen3.cpp#L87-L159), and the feed-forward layer with its gate beside its widening
  in [build_ffn](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/src/llama-graph.cpp#L2218);
- the reference computation of BitGPU, a NumPy script: [tools/reference.py](https://github.com/stfurkan/bitgpu/blob/fb2d6c00a9a6800a1d92722b87af03007c59ab10/tools/reference.py#L128-L163) at the
  revision `fb2d6c0`.

Neither gives the words of this engine, and each for its own reason:

- **The reference runtime rounds to 8 bits** before each product with a 1-bit table.
  The engine multiplies 32-bit values. How far the two are is the subject of TG-006.
- **BitGPU multiplies 32-bit values too, and adds in another order.** Its products are
  matrix products of NumPy, whose additions are not made column after column. Its
  normalization, its activation and its cosines are written with other operations than
  the ones of the [operators](OPERATORS.md) and of the [positions](POSITIONS.md). So its results are near the
  ones of the engine, and not the same words: the section "On the real file" says how
  near.

## The independent computation

[model_block.py](../scripts/model_block.py) writes all of this a second time in Python, with no code of the
crate, for the small model of the [weights](../fixtures/weights/README.md): 2 blocks, a width of 256, 6 heads of
queries on 2 heads of keys of 64 values, a feed-forward layer of 512, 5 tokens. Its
[record](../fixtures/block/README.md) holds:

- the product of each of the 15 tables by a drawn row;
- five products whose row is written word for word, made to tell the definition from
  other ways to add (next section);
- three tokens, 4, 0 and 2, at the positions 0, 3 and 11, through the two blocks: after
  each of the six steps, a fingerprint of the state, of the key and of the value;
- the second of them again, token 0 at position 3, through the first block with no
  token before it: the fingerprint of its state, which is another one than in its step,
  where it sees token 4;
- two more tokens in front of the first block, each seeing these three: one at the
  largest position that 32 bits hold, 4,294,967,295, and one whose state is zeros;
- the five scores of each of the three tokens, word for word;
- the five scores of the row of token 0 as the table holds it, with no block between.
  That row is small, so the epsilon of the output normalization weighs in it: with a
  tenth of the epsilon, the test of the script sees its scores refused. The three
  states after the blocks are large. When a deliberate fault gave the output
  normalization of the crate an epsilon of 0.000001 for 0.00001, none of their scores
  changed by one word;
- the length of the working row for one, two and three visible tokens.

No two results of the record hold the same values: the script refuses to write a record
where two do. That holds one thing about what a token saw. The `alone` line is the state
of the second token when it sees none, so a second token that saw nothing of the first
would give that state twice. It shows nothing else of what a token saw, nor that each
block changed its state: a third token that saw the first one only gives a record of
distinct results. The committed record holds those: the script compares with it, and
the engine builds every line of it too.

Each step of the second writing is the mirror of an earlier slice, and each result goes
through the exact check of that slice before it is recorded:

- **A product** is computed again on whole numbers, without the arithmetic of the
  processor: each value must be that word. The check is new, because the one of the
  attention works on fractions and would take minutes for one block. The two are held
  against each other on 779 short sums, and 209 more that both find out of range.
- **An addition, a rotation, the shares and the mix of the attention** must be the word
  that exact arithmetic fixes, as in their slices.
- **A normalization and a gated activation** are held within the distance that the
  [operators page](OPERATORS.md) states, not to the word: at most 2.725 steps away for 6 stated, and
  2.152 for 5 stated.

The Rust tests build the same file from the record and must find every line, word for
word: B01 for the products, B03 for the six steps, the second token alone and the two
tokens at an edge, B06
for the four rows of scores, B05 for the length of the working row.

The test of the script puts a wrong value in each result of a step and in each product,
gives a step the weights, the rows, the position or the state of another, alters each
line of the record, and wants each refused. It gives the script the manifest of the
pinned model with 48 MiB of memory: refused in words, nothing written.

It also takes the second token through the first block twice, from the same state at
the same position: with the rows of the first token, and with none. The two states
differ, and each is the line of the record. The state of the token alone is held by
hand too: a token that sees none has one share, 1, so each head hears the value of its
group of keys, word for word. A record where the second token saw nothing is refused as
not distinct; one where the third token saw the first only is not, and the comparison
with the committed record refuses it.

```sh
python3 scripts/model_block.py --check fixtures/block/small_block.tsv
python3 scripts/tests/test_model_block.py
```

On the development machine, under Python 3.9, the script takes a little under two
minutes and its test about two and a half.

### Five rows that tell one way to add from another

A drawn row gives nearly the same result however its products are added: a wrong order
or a wrong rounding could pass. Five rows are made for the table of tokens of the small
model, and each gives another word with another way to add:

| Row | Told apart from |
|---|---|
| `order` | the products added from the last to the first, or two by two |
| `sum` | the products added in a 32-bit sum |
| `rounding` | products kept in 64 bits, or the values added first and multiplied once by the scale |
| `lanes` | the products added in 2, 4, 8 or 16 sums kept apart, one column after the other, then the sums added |
| `groups` | the products of each group of 128 weights added in a sum of their own, then the groups added |

The last two are what a faster product would do: several values at once, or one group
at a time. Such a product gives another word than the definition, and B01 says so.

The script computes each other way, ten in all, and refuses to write a row that does not
tell it apart. B01 must find the five results word for word.

The ten ways are code too, and could be wrong: a sum for each group of 64 weights also
differs from the definition on the row `groups`. The test of the script holds each way
to sums short enough to be made by hand, 29 in all: a group is 128 weights, and 2, 4, 8
and 16 sums kept apart each give their own results. No way passes for another on them:
for each of the ten, every other way and the definition give another word on one sum at
least. Large, minus large, small is such a sum: from the last it gives 0, two by two 1.

## On the real file

The Python script refuses the pinned model: it holds every value as a Python number.
What a block gives on the real file comes from another engine.

BitGPU keeps, for the same pinned file, the state of 12 tokens at several places of its
reference computation. [block_reference.py](../scripts/block_reference.py) reads three of its files at a pinned
revision, each held to its length and to its SHA-256, and writes a [small record](../fixtures/bonsai-1.7b/README.md): the
12 tokens, a fingerprint of the row of each in the table of tokens, and, for the state
of each after the first block, one value in 32 and the size of the row. The script
computes nothing.

Scenario B07 takes each of the 12 tokens through the first block of the whole pinned
file, each seeing those before it:

| What is compared | Required | Measured |
|---|---|---|
| the row of each token in the table of tokens | the recorded fingerprint, word for word | equal |
| each recorded value of the state after the block, 768 in all | within 0.0001 of the recorded one | at most 0.0000129, among values as large as 37 |
| the size of each state | within 0.0002 of the recorded one | at most 0.000046 |
| the same tokens, all one position further | within the same two distances | 0.0000127 and 0.000046 |
| the same tokens, twice as far apart | more than a thousand times further | 1.34 and 6.08 |

The last two lines show that the comparison sees the positions: a block that turned by
a wrong angle is as far as the last line. They show one move only, of one place, that
keeps these 12 tokens within the two distances: [the rows of the caller](#the-rows-of-the-caller) say what
that does not promise.

The test needs the file of 248 megabytes, so a default test run reports it as ignored.
The [workflow of the real model](../.github/workflows/model.yml) fetches the three files of BitGPU at the pinned revision,
wants the committed record rebuilt from them, then runs B07 on x86-64 and ARM64.

```sh
bash scripts/fetch_pinned_model.sh /path/to/bonsai
TACOSGPU_BONSAI_GGUF=/path/to/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_block -- --ignored
```

One measure more was made once on 2026-12-26 by a throwaway program: the 12 tokens
through the 28 blocks of the pinned file, then their scores, against the scores that
BitGPU recorded. It took 117 seconds on one core at the lowest priority: about 10
seconds for one token. Since the fifth slice it is a scenario, S08, with the blocks
chained in one call: the [page of the cache](SESSION.md#on-the-real-file) says what it holds.

## What this page does not say

- A block is not a model. The tests of this page chain two blocks by hand. One call that
  chains the blocks, and the cache that keeps and bounds the keys and the values of a
  text, are on the [page of the cache](SESSION.md).
- B07 holds one block of the real file, the first, on 12 tokens, one value in 32 and the
  size of each state, within a distance and not to the word. The 27 other blocks and
  the scores of the real file are held by S08, on the [page of the cache](SESSION.md#on-the-real-file).
- The distances of B07 are those of two engines that add in other orders. They say
  nothing of the distance to the reference runtime, which rounds to 8 bits: that
  comparison is TG-006.
- The workflow of the real model starts when a path of its two lists changes: the
  scripts that its steps run, the test of the reference script and the script of the
  weights are among them, and [a test](../scripts/tests/test_workflow_paths.py) holds the lists. So are, since the
  review of pull request 27, the two modules that the scripts of the two records of
  BitGPU import themselves, `operator_float32.py` and `operator_oracle.py`. The other
  modules that those scripts import in chain, 16 files of the earlier slices, are not
  listed, nor are two support files that the Rust tests on the real file take in, in
  chain: the test requires them of the workflow of the reference runtime, not of this
  one. A change limited to one of them runs its own checks in the core workflow, on
  every push, and not the steps on the real file.
- The record of B07 comes from the repository of another project. The workflow of the
  real model fetches three of its files at a pinned revision: if that repository goes,
  the step that rebuilds the record fails, and the committed record stays.
- The Python check holds the normalization and the gated activation within their stated
  distance, not to the word. A result one step away from the right one would pass that
  check. The Rust test and the script must still give the same words.
- The refusals of a block and of the scores are held by Rust tests. The Python mirror
  has two of them, held by its test: the refusals of a product, and a state of another
  length, refused before its values are looked at. The script computes what is
  accepted.
- Nothing was measured on a phone or in a browser. The product multiplies one weight at
  a time: about 10 seconds for one token of the pinned model on one core of the
  development machine. Speed is TG-008.
- A block writes the table of the position at each call: 28 times for one token of the
  pinned model, where once would do. The cost was not measured apart.
- Keys and values are rows of 32-bit floats. Storing them in 16 bits is not done.
