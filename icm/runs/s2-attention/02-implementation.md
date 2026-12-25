# TG-004 implementation — the grouped-query attention

Branch `feature/tg-004-attention`, cut from `main` at `a8f4606`.

## Changed

- [attention/](../../../crates/tacosgpu-core/src/attention/), a new folder of four files:
  `GroupedAttention`, the shape that a model fixes about its heads and the scale of its
  scores; `write_shares`, how much of each visible token one head takes; `attend`, the
  values of the visible tokens mixed by those shares, for every head.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) exports `GroupedAttention`. No error is
  added. In [operators/](../../../crates/tacosgpu-core/src/operators/) the helper `all_finite` becomes
  visible inside the crate; nothing else changes there. No dependency, no `unsafe`, no
  allocation; the core stays `no_std`.
- [tests/attention.rs](../../../crates/tacosgpu-core/tests/attention.rs): six tests for
  [C01 to C06](../../../features/attention.feature), and one on the fixture itself. The reader of the
  fixture is [attention_fixture.rs](../../../crates/tacosgpu-core/tests/support/attention_fixture.rs).
- The Python oracle, four files that share no code with the crate:
  [attention_mirror.py](../../../scripts/attention_mirror.py) (shape, shares and attention a second
  time), [attention_exact.py](../../../scripts/attention_exact.py) (the same operations on fractions,
  with a rounding to 64 bits of its own, and the distances),
  [attention_cases.py](../../../scripts/attention_cases.py) (the values) and
  [attention_oracle.py](../../../scripts/attention_oracle.py) (`--write` or `--check`). They reuse the
  32-bit arithmetic, the softmax, the normalization and the rotation of the two earlier
  oracles. [Its test](../../../scripts/tests/test_attention_oracle.py) tries each part on wrong
  values.
- [The fixture](../../../fixtures/attention/grouped_attention.tsv) and [its page](../../../fixtures/attention/README.md).
- [ci.yml](../../../.github/workflows/ci.yml): two steps in the `test` job, on both Linux
  runners. The oracle must reproduce the committed fixture, then its test runs.
- [Attention page](../../../docs/ATTENTION.md): definitions, distances, refusals, limits. The
  [operators page](../../../docs/OPERATORS.md) now says that the inverse of the sum of a softmax
  is rounded twice, which its code already did.

## Design

- **Read before coding.** The definitions come from the scalar code of llama.cpp at
  `868803eb50d0c014f8c68a6ab94a877e90920416`, as the [scope](01-scope.md) lists, on the path
  that the reference program asks for: keys and values in 32-bit floats, no fused
  attention. The shape comes from the metadata of the pinned model: 16 heads of
  queries, 8 heads of keys and values, 128 values in a head.
- **A shape, then two functions on rows.** `GroupedAttention::new` computes once what
  the model fixes: the three counts and the scale. `write_shares` and `attend` read rows
  that the caller owns and write into rows that the caller owns. `shares` is the only
  working space, one value per visible token.
- **One token reads at a time.** A token sees the rows that the caller gives. Leaving
  out the rows of the later tokens is the causal mask. The reference adds minus
  infinity to the score of a token that must not be seen: the test of the oracle
  computes it both ways and finds the same words.
- **One sum of products** for a score and for a value of the result: 32-bit products
  added in order in a 64-bit sum, rounded once. The softmax is the one of the first
  slice, called as it is.
- **Order of the refusals.** A shape: the counts, then the length of a row. The shares:
  the head, the lengths, the values. The attention: the lengths, the values. All of it
  is looked at before anything is written; a score or a result that leaves the 32-bit
  range is found while computing, and the rows are then to be discarded.
- **The fixture records words**, as in the two earlier slices, with the same drawn rows
  and fingerprints.
- **The oracle checks exactly.** The scale, every score, every share and every value of
  the result must be the word that the same operations give on fractions, each one
  rounded on whole numbers, to 32 bits for a product and to 64 bits for a sum. Each
  exponential goes through the check of the first slice. The head of keys and values
  that a head of queries reads is found by another formula than in the second writing.
  The distances of the attention page are then measured on top.
- **The chain of a block** (C05) goes through `rms_norm_f32`, `rope_f32` and the
  attention with the shape, the positions and the epsilon of the pinned model. In the
  oracle each step goes through its own exact check.

## Found while writing

The Rust code found every word of the first 46 lines on its first run, without a change
on either side. What follows was found afterwards, by reading each claim against a
test.

1. **The order of the additions was not pinned.** A fault put in the second writing by
   the test of the oracle, additions from the last product on, was not stopped. The
   case `additions_in_order` has the products 2^60, 1 and -2^60: from the first or from
   the last, the 1 is lost either way. Four cases were added, two for the shares and
   two for the attention: products 2^60, -2^60 and 1, where the 1 is kept only from the
   first on; products 1, 2^60, -2^60 and 1, where one 1 is kept one by one and both are
   lost two by two.
2. **Two heads that had to differ did not.** In `four_heads_share_one` two heads gave
   the same words by accident; the query of the last head was changed.
3. **A result can leave the 32-bit range although every value is finite.** A search
   with the second writing found that two shares of `3f017ffc` and `3efd000a` add up to
   1.00000006: mixing the largest float twice with them is refused. The same search
   found that seven equal shares of the largest float give the largest float. C06 has
   the refusal, also in the last value of the last head alone.
4. **The mask of the reference was only argued.** The page said that a share of zero
   adds nothing. A test now computes the attention with every token and minus infinity
   on the later ones, as the reference does, and requires the words of the visible rows
   alone, on 6,247 values.
5. **Parts of the exact checks had no refusal of their own.** Each was covered by the
   comparison of words on the values tried. The test of the oracle now gives each a
   wrong value that only it refuses: a mixed value that is the right word, refused
   when the slack of its range is set to zero; equal shares whatever the scores, in the
   second writing and in what the check computes again, stopped by the softmax check
   of the first slice.

Assertions written during the work that were wrong, and corrected before any commit:
two counts in the Rust tests (97 shares and 4,163 values, counted by hand, for 94 and
4,152 then); two assertions of the test of the oracle that expected an allowance used of
exactly 2/3 and of exactly 1, which the smallest steps of the allowance make a little
smaller; the word of the scale of a head of 17,236,289 values, guessed before it was
computed; a float quoted as 1.0000001 in the page that is 1.00000006. No word of the
fixture was involved.

## Found by the deliberate faults

Faults were then put one at a time in a throwaway copy of the Rust code, as for the two
earlier slices; the [validation record](03-validation.md) lists the final series. A first
run of 77 faults left 2 uncaught.

1. **The scale could be the root of the inverse.** `sqrt(1 / head)` in place of
   `1 / sqrt(head)` gave the same ten words. Heads of 6 and 7 values were added: the
   root of the inverse is one word over for 6 and one word under for 7. C01 asserts
   both, and the test of the oracle puts the same fault in the second writing.
2. **A fault that was not a fault.** Refusing a score after it is multiplied by the
   scale, and not before, changes no result: a scale is over 0 and at most 1, so the
   product is finite exactly when the score is. The seven tests pass with it, as they
   must. It was withdrawn from the list.

## Found by faults in the second writing

A second series was put in the Python files themselves: the second writing, the exact
checks and the program. A first run of 99 faults left 7 uncaught by the test of the
oracle.

1. **The inverse of the sum of a softmax is rounded twice**, to 64 bits and then to 32
   bits, in the crate and in the reference. An exact check that rounded the exact
   inverse once passed: no value of the fixture told the two apart. They are rare. A
   throwaway program went through the 444,596,224 sums of two exponentials, 1 + p: one
   of them differs, and no 32-bit score gives that p. With three visible tokens and
   close scores, 8,589,934,592 pairs of scores gave none; with the third score between
   -15 and -17, as many pairs gave 11. The first is the case
   `inverse_of_the_sum_rounded_twice`: scores 0, -0.5045885 and -15.71312, a first share
   of `3f1fa01e` where one rounding gives `3f1fa01f`. C02 asserts the 64-bit tie that
   makes it so.
2. **The 64-bit rounding of the oracle had no value under the normal floats.** Removing
   its handling of subnormal floats changed nothing. Its test now rounds such values.
3. **Two controls were implied by a later one.** In the exact checks, "the largest
   score gives 1" is implied by the check of the exponential, which requires e^0 = 1;
   "one share per token" is implied by the softmax check of the first slice, which
   refuses another count. Both were removed, and the test aims wrong values at the
   controls that remain: an exponential of zero that is not 1, a share too many and a
   share too few.
4. **Two controls still had no refusal of their own.** The check of the root inside
   the scale and the check of each exponential were each covered by a neighbour on the
   values tried. The test now gives each a wrong value that only it refuses: a root
   that is wrong in both writings; an exponential two words up, strictly between 0 and
   1, in both writings, which is written to the fixture when the check is taken away.
5. **A run without argument was only required to fail.** With the group of arguments
   made optional the program still failed, later and for another reason. The test now
   requires the refusal of the command line and its message.

The faults were also put in the second writing while the oracle was asked to write its
fixture: of 39, 15 were stopped by the exact checks and 24 changed no line, all of them
in the refusals, which the fixture does not hold and the test of the oracle tries. None
wrote a fixture with other lines.

## Found by edge inputs

The second writing was given inputs at the edges, and its results were given to the
exact checks: a right result that a check refuses is a fault of the check. Heads up to
4,096 and around each power of two, scores at the ends of the exponential, zeros of
both signs, the smallest and the largest floats, many equal tokens, rows of mixed
sizes.

- **A right scale was refused.** The page states 1.5 steps for a head of up to
  16,777,216 values; the check required it of every head. Past that size the head is
  rounded to a 32-bit float first, and a search found a head of 17,236,289 values whose
  scale is 1.817 steps from the exact one. The check now requires the distance up to
  16,777,216 only, and the word everywhere. That head is in the fixture, and C01
  asserts that its scale is the one of 17,236,288.
- No other right result was refused. The figures are in the
  [validation record](03-validation.md).

## Deviations from the scope

- **The fixture holds 54 lines, not 46**: 13 scales, not 10 (heads of 6, 7 and
  17,236,289 values); 21 cases of the shares, not 18, and 18 of the attention, not 16
  (the order of the additions, the inverse rounded twice). Of the 46 lines first
  computed, none changed.
- **The largest distance measured for the scale is 0.792 step**, not 0.203: it is the
  one of the head of 7 values. The stated distance is unchanged.
- **The oracle requires more than the scope's distances**: the word, as the sections
  above say.
- **C01, C02 and C03 say more** than the scope's rows: the inverse of the root and not
  the root of the inverse; a size past 16,777,216 rounded first; the order of the
  additions, from the first product and one by one; the inverse of the sum rounded
  twice.
- **A test more than the scope lists** in the test of the oracle: the mask of the
  reference, and faults in each step of a small chain.

## Commands

```sh
python3 scripts/attention_oracle.py --check fixtures/attention/grouped_attention.tsv
python3 scripts/tests/test_attention_oracle.py
cargo test --locked --offline -p tacosgpu-core --test attention
```
