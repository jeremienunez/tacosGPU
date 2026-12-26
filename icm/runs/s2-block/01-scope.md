# TG-005 — third slice: one block on one token

## Requirements and baseline

The [TODO](../../../TODO.md) lists the third slice of TG-005 as "one block on one token, with these
weights: the product of a table through its view, then the operators put together". The
[PO](../../../docs/PO.md) asks that the calculations can be trusted (US-04) and that memory is known
before loading (US-02, NFR-03): nothing is allocated, and the rows that a block computes
in are counted.

Baseline `3a43ec7`, `main` after [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22), green CI
([51947846318](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846318), and [51947846316](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846316) on the real model). The crate has every part of a
block and nothing that puts them together:

- the [weights](../../../docs/WEIGHTS.md) of a block, as 7 tables and 4 gains, each checked once at reading;
- the [operators](../../../docs/OPERATORS.md) on a row, the [positions](../../../docs/POSITIONS.md) and the [attention](../../../docs/ATTENTION.md), each with
  its words fixed by a second writing in Python;
- a product of a 1-bit table by a row, `Q1Matrix::gemv_f32`, from the first slice of the
  format. It adds its products in a 32-bit sum. Scenarios Q11 to Q14 hold it on values
  where every sum is exact: no expected value says how the additions are made. No second
  writing exists for it.

The previous delivery record named this slice as its [next action](../s2-model-weights/04-delivery.md).

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md), the pages of the [format](../../../docs/FORMAT.md), the [operators](../../../docs/OPERATORS.md), the
  [positions](../../../docs/POSITIONS.md), the [attention](../../../docs/ATTENTION.md), the [configuration](../../../docs/CONFIGURATION.md), the [weights](../../../docs/WEIGHTS.md), the
  [memory plan](../../../docs/MEMORY.md) and the [reference run](../../../docs/REFERENCE.md).
- The reference runtime at its pinned commit `868803e`, read in its source on
  2026-12-26: `src/models/qwen3.cpp` gives the order of a block, `build_ffn` in
  `src/llama-graph.cpp` the feed-forward layer with its gate beside its widening.
- The [record of the small model](../../../fixtures/configuration/small_model.tsv) and the [record of its weights](../../../fixtures/weights/small_weights.tsv): 2 blocks, a
  width of 256, 6 heads of queries on 2 heads of keys of 64 values, a feed-forward of
  512, 5 tokens; a file of 192,768 bytes that the script and the tests each build. One
  block multiplies 655,360 weights by a value, in 7 products.
- Tried once on 2026-12-26 with a throwaway script made of the Python mirrors of the
  earlier slices: tokens 4, 0 and 2 at positions 0, 3 and 11 go through the two blocks of
  the small model without a refusal, and no state passes 4,200 in size. The six steps
  took 7.0 seconds under Python 3.9.25 and 4.9 under 3.12.16, on two cores at the lowest
  priority, and gave the same words under both.
- Measured the same day: the exact check that the attention uses for a sum of products
  (`attention_exact.dot_again`, on fractions) takes 166 microseconds per term under
  Python 3.9.25 and 96 under 3.12.16. For the 655,360 terms of one block of the small
  model that is 109 seconds and 63 seconds.

## Scope

One slice: what one block does to one token, and the scores that come out of the last
state. `no_std`, without allocation, dependency or `unsafe`.

1. **The product of a table by a row**, through the view of the table. For each row of
   the table, each weight times its value is a 32-bit product; the products are added in
   order in a 64-bit sum, and the sum is rounded once to 32 bits. It is the sum of
   products of the [attention](../../../docs/ATTENTION.md), which is the scalar code of the reference runtime.
   `Q1Matrix::gemv_f32` becomes that product: one product in the crate, not two.
2. **One token through one block.** The weights of a block take the state of one token,
   its position, and the keys and the values of the tokens that it sees, and give its new
   state. In the order of the reference runtime:
   1. the state is normalized with the attention gains;
   2. three products give the queries, the key and the value of the token;
   3. queries and key are normalized head by head with their gains, then turned by the
      position of the token;
   4. the key and the value join those of the tokens seen before; the attention gives
      what the token takes from all of them;
   5. a product brings it back to the width of the model, and it is added to the state;
   6. that state is normalized with the feed-forward gains; two products give the gate
      and the widened row; the gated activation, one product, and an addition give the
      new state.
3. **The output scores.** The last state is normalized with the output gains, and its
   product by the table of tokens gives one score per token.
4. **The caller owns every row.** The state, one row of keys and one of values per
   visible token, and one working row. The last row of keys and of values is the place
   of the token: the block writes it. The rows before are those of the tokens seen
   before: the block reads them. How these rows are kept and bounded is the next slice.
5. **The working row is counted.** The configuration says how many values a block needs
   for a count of visible tokens. A longer row is taken and the rest is left alone. It
   may hold anything before a call.

A block computes with the weights and the figures of one file: the weights of a block
carry the configuration that was read with them, and the caller gives no size.

## Expected results

**Refusals of the product**, as today: a row or a result of another length
(`InvalidLength`), then a value that is infinite or not a number (`NonFiniteInput`),
both before anything is written; a result that leaves the 32-bit range
(`NonFiniteOutput`), after which what was written is to be discarded.

**Refusals of a block**, looked for in this order:

1. a length (`InvalidLength`): a state that is not one row of the width; no row of keys,
   or keys that are not whole rows; values that are not as many as the keys; a working
   row shorter than the count that the configuration gives;
2. a value that is infinite or not a number (`NonFiniteInput`): in the state, or in the
   keys and the values of the tokens seen before.

   Up to here nothing is written. The place of the token in the keys and the values,
   and the working row, are not read: they may hold anything.
3. a result that leaves the 32-bit range, at any step (`NonFiniteOutput`): the state,
   the place of the token and the working row may be partly written, and are to be
   discarded.

**Refusals of the scores**: a state, a row of scores or a working row of a wrong length
(`InvalidLength`), a state that holds no number (`NonFiniteInput`), both before anything
is written; a result out of range (`NonFiniteOutput`). The state is never written.

**Accepted**: any position that 32 bits hold; a position that is not the count of the
tokens seen before; a state of zeros when the epsilon is over zero.

**The working row**, as planned: three rows of the width, two rows of queries, two heads,
two rows of the feed-forward, and one value per visible token. For the pinned model that
is 22,784 values and one per visible token; for the small model 2,688 and one per
visible token. The scores need two rows of the width, which is less.

**A second writing in Python**, with no code of the crate, writes a record for the small
model. It builds the same file as the [script of the weights](../../../scripts/model_weights.py), through the same
reading of the manifest and under the same limit of 2,000,000 values, and records:

- the length and the fingerprint of the file: the same as in the record of the weights;
- the product of each of the 15 tables by a drawn row;
- three products with their row written out, each made to tell the definition from
  another way to add: a sum kept in 32 bits, products that are not rounded to 32 bits,
  additions in the opposite order or two by two. The script computes each other way
  and refuses to write a record where one of them gives the same words;
- three tokens through the two blocks, at positions that are not their places: after
  each of the six steps, the state, the key and the value of the token;
- the five scores of each of the three tokens, every word written out;
- the length of the working row.

Each step of the second writing is a mirror of an earlier slice, and each result goes
through the exact check of its slice. The product is the one new mirror. Its exact check
is new too, written on whole numbers: each product rounded to 32 bits, each addition
rounded to 64 bits, the sum rounded to 32 bits — the word itself — then the distance to
the exact sum that the attention page states for a sum of products. It must give, on
sums that both can do, the words of the check on fractions of the attention.

## Acceptance

New scenarios in `features/block.feature`, each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| B01 | the product of each of the 15 tables of the small model by a drawn row, and the three written-out rows: word for word against the script |
| B02 | the refusals of the product: each length; a value that is no number, late in the row; a result out of range in a late row, by an overflow and by two infinities of opposite signs |
| B03 | three tokens through the two blocks: state, key and value after each of the six steps, word for word against the script; the same words when the working row and the place of the token hold values that are no number before the call; the rows of the tokens seen before are left as they were |
| B04 | the refusals of a block in the stated order, each part of each control alone, the bad value late; nothing written by the first two; a result out of range refused |
| B05 | the working row: its length for the small model against the script, and for the pinned configuration from its record; one value short refused; a longer row taken and its rest untouched |
| B06 | the five scores of each of the three tokens, word for word; the state left as it was; the refusals of the scores |

The Python script runs in CI on both Linux runners and must reproduce the committed
record. Its own test alters each line of the record, puts a wrong value in the new
mirror and in each step of a block to see an exact check refuse it, gives the exact
check of the product wrong words late in a table, and holds the new check against the
one on fractions. It gives the script the manifest of the pinned model with 48 MiB of
memory and expects the refusal in words, with no record written. It runs under Python
3.9 and 3.12. The script reads the manifest once and the record once, and takes no
manifest from its command line.

The validation record will hold deliberate faults put in the Rust code and in the
script, each part of a compound control removed alone, and the test that catches each.

B01 to B06 run in the default test run on x86-64, ARM64 and WASM32, and with the minimum
Rust version. Q11 to Q14, the lines of the configuration and of the weights, the words of
the three slices of TG-004 and the figures of the memory plan must not change: their
fixtures must still be found word for word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy, the WASM32 targets.

## Out of scope

- A block on the pinned file. The second writing refuses that model, and no other source
  says what a block must give there: the reference runtime rounds to 8 bits before each
  product. The comparison belongs to TG-006, with its own thresholds.
- A text through the model as one call: the chain of the blocks, the rows of keys and
  values kept and bounded for each block, the session. The tests chain two blocks by
  hand. The next slices: the tokenizer, then the bounded cache, the session and the
  sampler.
- Keys and values stored in 16 bits. The rows are 32-bit floats.
- Speed. The product multiplies one weight at a time; nothing is measured on a device.
  The kernels are TG-008.
- The synthetic packed formats and their products (`PackedMatrix`), unchanged.
- No change to the reader, the operators, the positions, the attention, the
  configuration, or what the weights read and refuse.

## Dependencies

None added. Python 3.9 for the script, as for the others.
