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

## Review of pull request 18

The owner reviewed the slice at `618ab92` and asked for three corrections before merging,
one P2 and two P3. They are on `correction/tg-004-attention/pr-18`, cut from the feature
at that commit, proposed as [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19).

- **The test of the mask added another way.** The test writes the attention with the
  mask of the reference runtime, and took the inverse of `sum(powers)`. From Python 3.12
  on, `sum()` keeps what each addition loses: it is not the sum that the crate and the
  second writing make, one addition after the other. With the five keys of the review
  the test's own writing gave `3f1fa01e`, where the visible rows give `3f1fa01f`: the
  test could report a difference that does not exist. The exponentials are now added
  one by one, as the review writes it.
- **The second writing rounded the size of a head twice.** `to_f32(float(head))` rounds
  to a 64-bit float, then to a 32-bit one. For 2^53 + 2^29 + 1 values the first rounding
  gives 2^53 + 2^29, half way between two 32-bit floats, and the second 2^53: the scale
  was `323504f3`, where one rounding gives 2^53 + 2^30 and `323504f2`. The size is now
  rounded once, on whole numbers, as the review writes it. The exact check rounds on
  fractions and stopped on such a size, so no wrong line could be written.
- **The page did not say what the mask supposes.** The [attention page](../../../docs/ATTENTION.md)
  now says that the words are those of the visible rows only if every score is finite
  before the mask: a hidden score of plus infinity, which finite values give when a
  product leaves the 32-bit range, is NaN once minus infinity is added.

Additions of the same kind, each in a commit of its own:

- **The sentence of the page, in the test.** With the largest 32-bit float as query and
  as hidden key, the hidden score is plus infinity; with minus infinity added it is NaN,
  and so is every share of the writing with the mask, where the visible token alone
  takes a share of exactly 1. A hidden score that is finite, however large, takes
  exactly 0. To show the shares, the test's writing with the mask is in two functions.
- **Each part of the rounding.** The regression test of the review holds one head. Ten
  heads now hold each part, on the neighbouring sizes 2^53, 2^53 + 2^30 and 2^53 + 2^31,
  of scales `323504f3`, `323504f2` and `323504f1`: half way between two sizes, falling
  under and falling over; one value less and one more; the largest size of a 64-bit
  machine and the last one that stays under 2^64. For three of them two roundings give
  another word, one in the other direction than the head of the review, and the test
  requires that they do. The exact check accepts each scale and refuses its neighbouring
  words; it also accepts 480 heads around half way, for every count of bits from 25 to
  64.
- **The regression of the mask on every Python.** With `sum(powers)` put back, the
  regression of the review fails from Python 3.12 on and passes before. The same case
  is also run under `math.fsum`, which keeps what each addition loses whatever the
  Python: the writing with the mask gives the same word because it does not call
  `sum()`.
- **The head of the review, in the Rust tests.** The fixture cannot hold it: a size of
  WASM32 stops under 2^32. C01 requires on 64-bit machines the two scales above and the
  scale 2^-32 of the largest size, so the two writings are compared at the place of the
  defect. The page says that the size is rounded once.
- **The version of Python in the logs of CI**, since a result depended on it.

The source of the crate and the fixture, 54 lines, are unchanged.

**Why it was not seen.** The slice was written with Python 3.9, whose `sum()` adds one
by one; CI runs 3.12, and none of the 6,247 values of the test of the mask showed a
difference. The sweep of sizes past 16,777,216 drew 2,001 sizes: two roundings give
another float only past 2^53 and within one value of half way between two 32-bit
floats, which a draw does not find. The Python oracles and their tests are now run
under both Pythons, and the sweep holds the sizes next to half way up to 64 bits.

**Looked for and left as it is.**

- The other uses of `sum()` in the Python files are on fractions or whole numbers, which
  are exact; on two floats, where every way of adding gives the rounded sum; or compared
  at 1e-7. None depends on the Python that runs it.
- The second writing of the positions, [position_mirror.py](../../../scripts/position_mirror.py), rounds the
  size of a head the same way in three places. It belongs to the second slice, merged
  through pull request 16, and is not changed here. A head of the positions is even, so
  its size must be past 2^54 for two roundings to give another float. For 319 such sizes
  and 9 plans each, the 957 plans without an extension get the same words, and the 1,914
  with an extension get other words for the two pairs where the speed changes. No table
  can be written for a head of that size, and the exact check of the positions already
  stops on such plans with an extension, for the reason recorded with pull request 17.
  Nothing that the oracle writes or that a test reads changes. Whether to write the same
  three lines there is left to the owner.

Figures in the [validation record](03-validation.md), section "Review of pull request 18".

## Commands

```sh
python3 scripts/attention_oracle.py --check fixtures/attention/grouped_attention.tsv
python3 scripts/tests/test_attention_oracle.py
cargo test --locked --offline -p tacosgpu-core --test attention
```
