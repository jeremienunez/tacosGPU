# Grouped-query attention

The third slice of TG-004. In each block of a model, a token reads the tokens that it
sees: the ones before it, and itself. This is the attention. This page defines it for
one token, with heads of queries that share heads of keys and values, as the pinned
model has. Like the [row operators](OPERATORS.md) and the [rotary positions](POSITIONS.md), this
is the simple and slow path: nothing is vectorized, and no speed is claimed.

| Function | What it does |
|---|---|
| `GroupedAttention::new` | the shape: what a model fixes about its heads, and the scale of the scores |
| `GroupedAttention::write_shares` | for one head, how much of each visible token it takes |
| `GroupedAttention::attend` | for every head, the values of the visible tokens mixed by those shares |

They are in [attention/](../crates/tacosgpu-core/src/attention/). The projections that make the
queries, the keys and the values, a whole block and the cache of keys and values come
with TG-005.

## In plain words

Each token carries three rows of numbers in a block: its queries, its keys and its
values. A row is cut in heads of the same size, 128 numbers for the pinned model, and
each head works on its own.

For one head, the token that reads compares its query with the key of each token that
it sees. The comparison gives a score: the larger it is, the more that token matters to
this head. The scores are turned into shares between 0 and 1 that add up to 1. The
result of the head is the values of the visible tokens, each multiplied by the share of
its token, added together. With one visible token the share is 1 and the result is the
values of that token.

The pinned model has 16 heads of queries and only 8 heads of keys and values: two heads
of queries read the same head of keys and of values. That halves the rows that must be
kept for every token of the text.

## The shape of the pinned model

Its [metadata](MODEL.md) give 16 heads, 8 heads of keys and values, and a width of 2048,
so 128 values in a head.

| Part | Value |
|---|---|
| queries of one token, and result | 16 heads × 128 = 2048 values |
| keys of one token, values of one token | 8 heads × 128 = 1024 values each |
| scale of the scores | 0.088388346, word `3db504f3` |
| head of keys and values read by head `h` of the queries | `h / 2`, rounded down |

## Definitions

Written so that a second person can compute the same words. `f32` is a 32-bit float,
`f64` a 64-bit one.

**Rows.** The caller owns every row; nothing is allocated.

- `queries`: one row, the heads of queries of the token that reads, side by side.
- `keys`: one row per visible token, one after the other, in the order of the text.
  Each row is the heads of keys of that token, side by side.
- `values`: laid out as the keys.
- `shares`: one value per visible token.
- `output`: one row as long as the queries.

A token sees the rows that the caller gives, and nothing else. Leaving out the rows of
the later tokens is how a token is kept from reading what comes after it.

**Shape.** From the number of heads of queries, the number of heads of keys and values,
and the number of values of a head:

1. `size` is the number of values of a head, rounded to `f32`.
2. The scale is `1 / sqrt_f32(size)`, in `f32`, with the [square root](OPERATORS.md) of the
   first slice.
3. Head `h` of the queries reads head `h / (heads / KV heads)` of the keys and of the
   values, rounded down: the heads are shared in order.

**Sum of products.** Used for a score and for a value of the result. `sum` is an `f64`
that starts at zero. For each pair in order, the product `x * y` is computed in `f32`
and added to `sum`. The result is `sum`, rounded once to `f32`.

**Shares of one head.** For head `h` of the queries, with `query` its head of the
queries:

1. For each visible token in order, `key` is the head of its keys that `h` reads. Its
   score is the sum of the products `key[i] * query[i]`, for `i` in order.
2. The score is multiplied by the scale, in `f32`.
3. The shares are the [softmax](OPERATORS.md) of these scaled scores. In it, the inverse
   of the sum of the exponentials is computed in `f64`, then rounded to `f32`: two
   roundings.

**Attention.** For each head `h` of the queries in order:

1. Its shares are computed as above.
2. For each `i` under the number of values of a head, value `i` of the result of that
   head is the sum of the products `value[i] * share`, over the visible tokens in
   order, where `value` is the head of the values of the token that `h` reads.

The results of the heads are side by side in `output`. On return `shares` holds the
shares of the last head.

## Where the definition comes from

These are the operations of the reference runtime, llama.cpp at its pinned commit, for
this family of models, read in its source:

- the attention gets a scale of `1.0f / sqrtf(float(n_embd_head))`;
- on the path that the [reference program](REFERENCE.md) asks for, with keys and values in
  32-bit floats and without the fused attention, it is a matrix product of the keys by
  the queries, a softmax with the scale, then a matrix product of the values by the
  result;
- a head of keys or values is shared in order by the heads of queries;
- the scalar code of its sum of products adds 32-bit products in a 64-bit sum, in
  order, and stores it once in 32 bits;
- its softmax multiplies the scores by the scale in 32 bits, then is the softmax of the
  first slice.

The reference runtime reads every token that its cache holds and adds minus infinity to
the score of a token that must not be seen. Such a token gets a share of exactly zero
and adds a zero to each sum: the words are those of the visible rows alone. The test of
the oracle computes it both ways on 6,247 values.

This supposes that every score is finite before the mask is added. Finite values can
give a hidden token a score of plus infinity, when a product leaves the 32-bit range.
Plus infinity with minus infinity added is not minus infinity: it is not a number (NaN),
and the shares that the reference computes with its mask can then be NaN, where the
visible rows alone give a result. The crate never reads a hidden token, and it refuses
a visible token whose score is not finite (`NonFiniteOutput`). The test of the oracle
shows such a token.

## How close to exact arithmetic

A step is the gap between two neighbouring 32-bit floats at the size of the exact
result (ulp). The [oracle](../scripts/attention_oracle.py) stops if one of its values is further
than stated. The third column is the largest distance it measured.

| Result | Stated | Measured | Where it holds |
|---|---|---|---|
| scale | 1.5 steps of 1 / √head | 0.792 step | a head of up to 16,777,216 values |
| score, before the scale | 3 × 2^-24 × Σ\|key × query\| + (n + 1) × 2^-149 of the exact sum of products, for a head of n values | 0.415 of it | every finite score, n up to 16,777,216 |
| share | what the [first slice](OPERATORS.md) states of a softmax: relative distance (6 + \|score - max\| + ln n) × 2^-24, n visible tokens | 0.659 of it | as stated there |
| value of the result | 3 × 2^-24 × Σ\|value × share\| + (n + 1) × 2^-149 of the exact sum of the values times the shares, n visible tokens | 0.601 of it | every finite result, n up to 16,777,216 |
| value of the result | between the smallest and the largest value that it mixes, give or take 2^-21 of the largest of them in size and (n + 1) × 2^-149 | | every finite result |

2^-149 is the smallest 32-bit float. Each distance is measured from the step before:
the shares are compared with the exact softmax of the scaled scores that were computed,
not of the exact scores, and a value of the result with the exact sum of the values
times the shares that were computed. From the queries, the keys and the values to the
result, no single distance is stated: a share depends on the difference of two scores,
which can each be large.

These distances are checked on the values of the oracle. They are not proved for every
input. The oracle compares 13 scales, the 101 shares of 21 cases, the 4,154 values of 18
cases and the 4,096 values of the 2 chains, with every score and every share that they
are built from.

Past 16,777,216 values the size of a head is not a 32-bit float any more and is rounded
first: no distance is stated for the scale there. For a head of 17,236,289 values it is
1.817 steps from the exact one. The same word still comes on every machine, and the
oracle still requires it. The size is rounded once, to the nearest 32-bit float, and
half way between two of them to the one whose last bit is zero. Rounded to a 64-bit
float first, a size past 2^53 can fall on another one: 2^53 + 2^29 + 1 values have the
scale of 2^53 + 2^30, `323504f2`, where two roundings give the `323504f3` of 2^53.

A value of the result can be a little outside the values that it mixes, because the
shares of a head add up to 1 within 2^-22 and not exactly. Two shares of `3f017ffc` and
`3efd000a` add up to 1.00000006: mixing the largest float twice with them leaves the
32-bit range, and is refused.

Where the definitions fix a result exactly, the oracle requires that value and no
distance is allowed:

- the scale is the word that a correctly rounded root, then its inverse, give: exactly
  1, 1/2, 1/4, 1/8 and 1/16 for heads of 1, 4, 16, 64 and 256 values;
- every score, every share and every value of the result is the word that the same
  operations give on fractions, each one rounded on whole numbers, to 32 bits for a
  product and to 64 bits for a sum;
- each exponential that the shares are built from is the one of the first slice, and
  goes through its check;
- head `h` of the queries has read head `h × KV heads / heads` of the keys and of the
  values, rounded down;
- with one visible token the share is 1 and the result is the values of that token,
  except that a negative zero comes back as a positive zero: the sum starts at a
  positive zero.

A second writing that is one word off on any of these is stopped before the fixture is
written.

## What is refused

A shape, in this order:

| Error | Cause |
|---|---|
| `InvalidShape` | a number of heads of queries, of heads of keys and values, or of values of a head that is zero; heads of queries that the heads of keys and values do not divide |
| `SizeOverflow` | a row of queries longer than the machine can count |

The shares of one head, before anything is written and with the shares left as they
were, also when the bad value comes after valid ones or is in a head that the call does
not read:

| Error | Cause |
|---|---|
| `RowOutOfRange` | a head that is not one of the heads of queries |
| `InvalidLength` | queries that are not one row; no key; keys that are not whole rows; shares that are not one value per visible token |
| `NonFiniteInput` | a query or a key that is infinite or NaN |

The attention, before anything is written and with the shares and the output left as
they were:

| Error | Cause |
|---|---|
| `InvalidLength` | the lengths above; values that are not as many as the keys; an output that is not as long as the queries |
| `NonFiniteInput` | a query, a key or a value that is infinite or NaN |

They are looked for in that order. Once computing has started:

| Error | Cause |
|---|---|
| `NonFiniteOutput` | a score, or a value of the result, that is infinite or NaN: a product or a sum has left the 32-bit range |

The shares and the output may then be partly written and are to be discarded.

## How it is checked

- Scenarios C01 to C06 of [attention.feature](../features/attention.feature), in
  [tests/attention.rs](../crates/tacosgpu-core/tests/attention.rs): every word of the
  [fixture](../fixtures/attention/README.md), the heads that share, every refusal.
- Scenario C05 is the chain of a block before its attention, with the shape, the
  positions and the epsilon of the pinned model: the keys and the queries are
  normalized head by head with `rms_norm_f32`, turned by the position of their token
  with `rope_f32`, then given to the attention. One case has 5 tokens from position 0,
  the other 3 tokens that end at position 32767. In the oracle each step goes through
  its own exact check; the normalization is at most 2.399 steps away, for 6 stated, and
  the rotation uses 0.632 of its stated distance.
- The Python oracle writes all of it a second time from this page, with no Rust code,
  and checks each result against exact arithmetic on fractions, with its own rounding
  to 32 and to 64 bits. It finds the head of keys and values of a head of queries by
  another formula than the second writing.
- [Its test](../scripts/tests/test_attention_oracle.py) gives the exact checks wrong values that
  they must refuse: a scale, a share or a value moved by one word, shares in another
  order or of another head, a result whose heads are exchanged, an infinity, a NaN, a
  zero of the wrong sign, a result of the wrong length. It puts faults in the second
  writing, which the oracle must stop: a sum kept in 32 bits, additions from the last
  one on or two by two, heads shared another way, no scale or the scale twice, scores
  that are not turned into shares. It compares the second writing with a third one in
  64-bit floats, on 4,146 values.
- Some values are in the fixture because one choice of the definitions decides their
  words. For heads of 6 and 7 values the root of the inverse is one word away from the
  inverse of the root, which is the scale. Products of 2^24, 1 and -2^24 lose the 1 if
  the sum is kept in 32 bits. Products of 2^60, 1 and -2^60 keep the 1 if the large
  ones are cancelled first.
  Products of 2^60, -2^60 and 1 lose the 1 if the additions start from the last one,
  and products of 1, 2^60, -2^60 and 1 lose both if they are added two by two. For the
  scaled scores 0, -0.5045885 and -15.71312, one rounding of the exact inverse of the
  sum gives another word than the two roundings of the definition. Such sums are
  rare: with two visible tokens, one sum in 444,596,224 is like that, and no score
  gives it; a search over 8,589,934,592 pairs of scores found the 11 that this one is
  taken from.

```sh
python3 scripts/attention_oracle.py --check fixtures/attention/grouped_attention.tsv
python3 scripts/tests/test_attention_oracle.py
cargo test --locked --offline -p tacosgpu-core --test attention
```

## Limits

- No model file is read here, and no value of the reference runtime is compared. Whether
  these functions, put together, give the logits of the pinned model is the subject of
  TG-006, with its own thresholds.
- The builds of the reference runtime compute the two sums of products with vector
  code, which adds in another order on each architecture. The definition taken here is
  its scalar code: a score or a value can differ from a build of the runtime in its
  last digits.
- One token reads at a time. For a text of n tokens the attention is called n times,
  and each call reads every visible key and every visible value again. Every call also
  looks at every given number to refuse an infinity or a NaN. That is slow, on purpose
  simple, and not measured.
- The caller holds the keys and the values of every visible token. Their size is
  counted on the [memory page](MEMORY.md); how they are kept and bounded is the subject of
  TG-005.
- Nothing is added to the scores: no bias, no window, no cap. The pinned model has
  none.
- The distances above are stated step by step, not from the given rows to the result.
