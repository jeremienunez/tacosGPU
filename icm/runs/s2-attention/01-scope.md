# TG-004 — third slice: grouped-query attention

## Requirements and baseline

The [TODO](../../../TODO.md) lists TG-004 as "embedding, RMSNorm, RoPE, GQA, SwiGLU,
softmax and residuals; deterministic operator differential fixtures", and its third
slice as "grouped-query attention (GQA)". The [PO](../../../docs/PO.md) asks for calculations
that can be trusted (US-04: norm, RoPE, SwiGLU and attention tested against an oracle,
limit dimensions), for tolerances documented operator by operator and no NaN or infinity
(NFR-01), and for a simple scalar reference in 32-bit floats (ADR-005). Its table of
kernels names for the attention a reference with a stable softmax.

Baseline `a8f4606`, `main` after [pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16), green CI
([51775021335](https://github.com/jeremienunez/tacosGPU/actions/runs/51775021335)). The crate has the [four operators](../../../docs/OPERATORS.md) that act on one row of
values, the [embedding lookup and the rotary positions](../../../docs/POSITIONS.md). Nothing lets a token
read the tokens before it.

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md), [operators page](../../../docs/OPERATORS.md), [positions page](../../../docs/POSITIONS.md),
  [model page](../../../docs/MODEL.md), [reference page](../../../docs/REFERENCE.md).
- Read on 2026-12-25 in the pinned source of llama.cpp (`868803e`), the reference runtime:
  - `src/models/qwen3.cpp`: in each block the queries and the keys are normalized head
    by head and rotated by the position of their token; the attention then gets a scale
    of `1.0f / sqrtf(float(n_embd_head))`, and its result goes through the output
    projection and is added to the state.
  - `src/llama-graph.cpp`, `build_attn_mha`, the path without the fused attention, which
    is the one that the [reference program](../../../docs/REFERENCE.md) asks for with 32-bit keys and
    values: a matrix product of the keys by the queries, a softmax with the scale and
    the mask, a matrix product of the values by the result. The heads are side by side
    in the row of a token.
  - `ggml/src/ggml-cpu/ggml-cpu.c`, the matrix product: a head of keys or values is
    shared in order, head `h` of the queries reads head `h / (heads / KV heads)`.
  - `ggml/src/ggml-cpu/vec.cpp`, `ggml_vec_dot_f32`, scalar code: 32-bit products added
    in order in a 64-bit sum, stored once in 32 bits.
  - `ggml/src/ggml-cpu/ops.cpp`, `ggml_compute_forward_soft_max_f32`: the scores are
    multiplied by the scale in 32 bits, the mask is added, then `e^(score - max)`
    divided by their 64-bit sum: the definition of [`softmax_f32`](../../../docs/OPERATORS.md).
  - `src/llama-kv-cache.cpp`: the mask is minus infinity for a token after the one that
    reads, zero otherwise. A masked token gets a share of exactly zero and adds a zero
    to each sum: computing on the visible tokens only gives the same words.
- [Reference manifest](../../../fixtures/bonsai-1.7b/reference_directory.tsv) of the pinned model: 16 heads, 8 heads of keys and values,
  128 values in a head.
- The builds of the reference runtime use vector code for the two products, with another
  order of additions on each architecture. The definition taken here is the scalar code,
  as for the [first slice](../s2-row-operators/01-scope.md).

## Scope

One slice: the attention of one token over the tokens that it sees. `no_std`, without
allocation, dependency or `unsafe`.

1. **Shape**, built once from what a model declares: the number of heads of queries,
   the number of heads of keys and values that they share, the number of values in a
   head. It holds the scale of the scores: 1 divided by the square root of the size of
   a head, both in 32 bits, with the square root of the first slice.
2. **Shares of one head**: for each visible token, the 32-bit products of its key by
   the query, added in order in a 64-bit sum that is rounded once to 32 bits; that
   score times the scale; then the softmax of the first slice. A share says how much of
   a token the head takes; the shares of a head add up to 1.
3. **Attention**: for each head of queries, its shares, then for each value of its head
   of values the 32-bit products of that value in each visible token by the share of the
   token, added in order in a 64-bit sum that is rounded once to 32 bits.
4. **Rows that the caller owns.** The queries are one row of all the heads of one
   token. The keys and the values are one row per visible token, each of all the heads
   of keys or values: the layout of a cache. The shares are written into a row of one
   value per visible token, and the result into a row of the size of the queries.
   A token sees what the caller gives: the causal mask is the choice of the rows.
5. Each step follows the scalar definition read in the reference runtime, operation for
   operation. Only additions, products and divisions of IEEE 754 floats and whole number
   operations are used, in a fixed order, with the square root and the exponential of
   the first slice. The same input words must then give the same output words on every
   target. The expected words are recorded.
6. **Independent oracle**: all of this written a second time in Python, from the
   definitions, with no Rust code. It writes the expected words to
   `fixtures/attention/grouped_attention.tsv` and checks each of them before writing,
   word for word, against the same operations done on fractions and rounded on whole
   numbers to 32 or to 64 bits. `--check` and `--write` cannot be combined.
7. **The chain of a block**, as two cases of the oracle and one scenario: queries and
   keys normalized head by head, turned by the position of their token, then the
   attention, with the shape and the positions of the pinned model. Each step goes
   through its own exact check.
8. A page `docs/ATTENTION.md` gives each definition, what is stated about the distance
   to exact arithmetic, the results that are fixed exactly and the refusals, in plain
   words.

## Expected results

Computed by the oracle on 2026-12-25, before any Rust code. 32-bit words in hexadecimal.

| What | Input | Expected |
|---|---|---|
| scale | head of 1, 4, 16, 64, 256 | exactly 1, 1/2, 1/4, 1/8, 1/16 |
| scale | head of 128, the pinned model | `3db504f3` (0.088388346) |
| scale | head of 2, 3, 100 | `3f3504f3`, `3f13cd3a`, `3dcccccd` |
| shares | one visible token | exactly 1 |
| shares | 3 tokens with the same key, then 7 | `3eaaaaab` three times, `3e124925` seven times: the floats nearest to 1/3 and 1/7 |
| shares | scaled scores of 0, 1 and 2 | `3db861f3`, `3e7a9a1a`, `3f2a4d3b` (0.0900306, 0.2447285, 0.6652409) |
| shares | products 2^24, 1 and -2^24 against a score of zero | `3f1f597f`, `3ec14d03`: the 1 is kept by the 64-bit sum, the score is 1 |
| shares | products 2^60, 1 and -2^60 against a score of zero | 1/2 and 1/2: added in order, the 1 is lost |
| shares | scores 181 apart | exactly 1 and exactly 0 |
| shares | 4 heads on 2 heads of keys, same query in each | heads 0 and 1: `3e65ff34`, `3ea3c57f`, `3ee93ae6`; heads 2 and 3: `3f1eb758`, `3d9834e5`, `3e9c8416` |
| attention | one visible token, 2 heads on 1 | the values of that token, twice |
| attention | one visible token, values -0 and 0 | two positive zeros |
| attention | 2 tokens with equal scores, values 1, 2 and 3, 4 | 2, 3 |
| attention | 3 tokens with equal scores, values 1, 2 then 3, 4 then 5, 7 | `40400000`, `408aaaab` (3, 4.3333335) |
| attention | 4 equal shares, values 2^26, 4, -2^26, 0 | exactly 1: the 64-bit sum keeps it |
| attention | 4 equal shares, values 2^62, 4, -2^62, 0 | zero: added in order, the 1 is lost |
| attention | 2 equal shares of the largest float | the largest float |
| attention | 4 heads on 2, 3 tokens | `405d8ed3`, `409d5b18` twice, then `41bdb6af`, `421315a9`, then `41c7376f`, `420bae57` |
| chain of a block | shape and positions of the pinned model, 5 tokens from position 0 | fingerprint `c89ebef064128e40` |
| chain of a block | the same, 3 tokens from position 32765 | fingerprint `1fa070c4066bde50` |

The fixture holds 46 lines: 10 scales; 18 cases of the shares of one head; 16 cases of
the attention; 2 chains. Rows of more than 16 values are recorded as a 64-bit
fingerprint, and wide rows are drawn by the small generator of the first slice, which
the tests repeat. Three cases of the shares and two of the attention have the shape of
the pinned model, with 5, 9 and 33 visible tokens.

Stated about the distance to exact arithmetic, and checked by the oracle on its values;
the largest it measured is in brackets. A step is the last 32-bit digit of the exact
value (ulp).

| What | Stated | Where |
|---|---|---|
| scale | 1.5 steps from 1 / √head (0.203) | heads of up to 16,777,216 values |
| score, before the scale | 3 × 2^-24 × Σ\|key × query\| + (n + 1) × 2^-149 from the exact sum of products, for a head of n values (0.415 of it) | every finite score |
| share | what the [first slice](../../../docs/OPERATORS.md) states of a softmax, on the 32-bit scaled scores (0.659 of it) | as stated there |
| mixed value | 3 × 2^-24 × Σ\|value × share\| + (n + 1) × 2^-149 from the exact sum of the values times the 32-bit shares, for n visible tokens (0.601 of it) | every finite result |
| mixed value | between the smallest and the largest value that it mixes, within 2^-21 of the largest of them in size and (n + 1) × 2^-149 | every finite result |

Fixed exactly, and required as such by the oracle:

- the scale is the word that a correctly rounded root, then its inverse, give;
- each score, each share and each mixed value is the word that the same operations give
  on fractions, each rounded on whole numbers to 32 or to 64 bits; the exponentials are
  those of the first slice, each within its own check;
- a head of queries reads the head of keys and values `h × KV heads / heads`, rounded
  down;
- with one visible token the share is 1 and the result is the values of that token,
  except that a negative zero comes back positive.

Refused, with the caller's rows left as they were:

- a shape with a count of zero, or heads of queries that the heads of keys do not
  divide: `InvalidShape`; a row of heads longer than the machine can count:
  `SizeOverflow`;
- for the shares of one head: a head that is not one of the heads of queries:
  `RowOutOfRange`; queries that are not one row of all the heads, no key, keys that are
  not whole rows, or a row of shares that has not one value per visible token:
  `InvalidLength`; a query or a key that is infinite or NaN: `NonFiniteInput`;
- for the attention: the same lengths, values that are not as many as the keys, or a
  result that is not as long as the queries: `InvalidLength`; a query, a key or a value
  that is infinite or NaN: `NonFiniteInput`.

Refused once computing has started; the rows of shares and of results may then be
partly written and are to be discarded:

- a score, or a mixed value, that leaves the 32-bit range: `NonFiniteOutput`.

## Acceptance

New scenarios in `features/attention.feature`, each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| C01 | scale: the 10 words; exactly 1, 1/2, 1/4, 1/8 and 1/16 for heads of 1, 4, 16, 64 and 256 |
| C02 | shares of one head: the 18 cases, word for word; each share between 0 and 1; exactly 1 for one token; the float nearest to 1/n for n equal keys; the 64-bit sum and its order |
| C03 | attention: the 16 cases, word for word; one token gives its values; a negative zero comes back positive |
| C04 | shared heads: two heads of one group with the same query give the same words; changing the keys and the values of the other head of keys changes nothing for them, and changes the heads that read it |
| C05 | chain of a block with the shape and the positions of the pinned model: the 2 cases, by their fingerprint, through `rms_norm_f32`, `rope_f32` and the attention |
| C06 | every refusal above, in the stated order, with the rows unchanged where that is stated, the bad value placed after valid ones |

Each test counts the lines it has compared and fails on another count. The scenarios run
in the default test run on x86-64, ARM64 and WASM32, and with the minimum Rust version.
The oracle runs in CI on both Linux runners and must reproduce the committed fixture; its
own test alters the fixture and expects a refusal, and gives each exact check wrong
values that it must refuse. The validation record will hold deliberate faults put in the
Rust code, in the second writing and in the exact checks, each part of a compound
control removed alone, and the test that catches each.

The words of the two earlier slices must not change: their fixtures must still be found
word for word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy, the WASM32 targets.

## Out of scope

- The projections that make the queries, the keys and the values, and the output
  projection: they are products with 1-bit tables, which the crate already has. A whole
  block and the 28 of the model: TG-005 and TG-006.
- The cache of keys and values, its bound and its eviction: TG-005. This slice reads
  rows that the caller gives.
- Reading the shape from the metadata of a model file: TG-005.
- A comparison with llama.cpp on the real model, and the thresholds of the engine:
  TG-006. No model file is read in this slice.
- Attention biases, sinks, a soft cap of the scores, sliding windows, 16-bit keys and
  values, the fused attention: the pinned model has none of the first four, and the
  [reference program](../../../docs/REFERENCE.md) turns the last two off.
- Speed. Nothing is vectorized, a query reads every visible key again, and no figure of
  speed is claimed or measured.
- No change to the 1-bit products, the reader, the memory accounting, the operators of
  the two earlier slices or the reference runtime.

## Dependencies

None added. Python 3.9 for the oracle, as for the other scripts.
