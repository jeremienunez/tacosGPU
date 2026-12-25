# TG-004 — second slice: the embedding lookup and the rotary positions

## Requirements and baseline

The [TODO](../../../TODO.md) lists TG-004 as "embedding, RMSNorm, RoPE, GQA, SwiGLU,
softmax and residuals; deterministic operator differential fixtures", and its second
slice as "embedding lookup and rotary positions (RoPE), which need a sine and a cosine".
The [PO](../../../docs/PO.md) asks for calculations that can be trusted (US-04: norm, RoPE,
SwiGLU and attention tested against an oracle, limit dimensions), for tolerances
documented operator by operator and no NaN or infinity (NFR-01), and for a simple scalar
reference in 32-bit floats (ADR-005). Its table of kernels names the embedding as a
reference by dequantization and RoPE as a 32-bit float baseline.

Baseline `f041b0b`, `main` after [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14), green CI
([51662075689](https://github.com/jeremienunez/tacosGPU/actions/runs/51662075689)). The crate reads a model file, decodes one row of a 1-bit table
(`Q1Matrix::decode_row`), and has the [four operators](../../../docs/OPERATORS.md) that act on one row of
values. Nothing turns a list of tokens into rows, and nothing gives a position to a
query or a key.

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md), [operators page](../../../docs/OPERATORS.md), [model page](../../../docs/MODEL.md).
- Read on 2026-12-24 in the pinned source of llama.cpp (`868803e`), the reference runtime:
  - `src/models/qwen3.cpp`: the state starts as the rows of `token_embd.weight` that
    the tokens name, with no scale. In each block the queries and the keys are
    normalized head by head, then rotated by the position of their token, before
    attention.
  - `ggml/src/ggml-cpu/ops.cpp` and `ggml-quants.c`: a row of a Q1_0 table is read
    block by block; a bit set gives the scale of the block, a bit clear its opposite.
    This is what `Q1Matrix::decode_row` already does.
  - `src/llama-model.cpp`: Qwen3 rotates pairs that are half a head apart (value `j`
    with value `j + 64`). The speed of the positions is `1 / factor` when the file
    declares an extension of type `yarn`, and the magnitude is corrected for it.
  - `src/llama-context.cpp`, `ggml/src/ggml.c` and `ops.cpp`, rotary positions with the
    YaRN extension: the angle of pair `j` at position `p` starts at `p` and is
    multiplied by `powf(base, -2 / head)` from one pair to the next. Pairs that turn
    fast keep that angle; pairs that turn slowly get it times `1 / factor`; between
    two pairs computed from the trained context, the two are mixed. The cosine and
    the sine of the angle are multiplied by a magnitude: with `w = 1 + 0.1 ln(factor)`,
    it is `w × (1 / w) × w`, the three steps that the runtime takes to reach `w`. Each
    pair is then turned: `x0 cos - x1 sin`, `x0 sin + x1 cos`.
- [Reference manifest](../../../fixtures/bonsai-1.7b/reference_directory.tsv) of the pinned model: `token_embd.weight` is a Q1_0
  table of 151,669 rows of 2048 values; heads of 128 values; `rope.freq_base` =
  1,000,000 (word `49742400`); `rope.scaling.type` is the 4 characters `yarn` (their
  checksum `c965c636` is the one of that word); `rope.scaling.factor` = 4 (word
  `40800000`); `rope.scaling.original_context_length` = 8192. No tensor of frequency
  factors.
- The reference runtime calls the C library for `powf`, `logf`, `cosf` and `sinf`. Rust
  has none of them without the standard library, as the [first slice](../s2-row-operators/01-scope.md)
  found for the square root and the exponential.

## Scope

One slice: the rows of the tokens, the table of one position, the rotation, and the
three elementary functions they need. `no_std`, without allocation, dependency or
`unsafe`.

1. **Logarithm** of a 32-bit float: `x = 2^e m` with `m` between √½ and √2, a sum of
   13 terms in `(m - 1) / (m + 1)` in 64-bit floats, one rounding to 32 bits.
2. **Sine and cosine** of a 32-bit float. The whole quarter turns are taken away on
   whole numbers, with 256 binary digits of 2/π: what is left is known to 100 binary
   digits whatever the size of the angle. Then a sum of 10 terms for the sine and of
   11 for the cosine in 64-bit floats, one rounding to 32 bits.
3. **Plan of the rotary positions**, built once from what a model declares: the size of
   a head, the frequency base, and either no extension or the YaRN extension with its
   factor and its trained context. It holds the step from one pair to the next, the
   slower speed, the two pairs between which the speed changes and the magnitude.
4. **Table of one position**: for each pair of a head, the cosine and the sine of its
   angle times the magnitude, written into a row that the caller owns. The same table
   serves every head and every block.
5. **Rotation**, in place: the values are consecutive rows of one head; in each, value
   `j` and value `j + half` turn together by the angle of pair `j`.
6. **Embedding lookup**: the rows of a 1-bit table that a list of tokens names, written
   one after the other into a row that the caller owns.
7. Each of them follows the scalar definition read in the reference runtime, operation
   for operation, with the functions of points 1 and 2 and the exponential of the
   first slice in place of the C library.
8. Only additions, subtractions, products and divisions of IEEE 754 floats and whole
   number operations are used, in a fixed order. The same input words must then give
   the same output words on every target. The expected words are recorded.
9. **Independent oracle**: all of this written a second time in Python, from the
   definitions, with no Rust code. It writes the expected words to
   `fixtures/positions/rotary_positions.tsv` and checks each of them before writing:
   the elementary functions against exact values to 60 digits and more; the plan, the
   angles, the entries of a table and the rotation word for word against the same
   operations done on fractions and rounded on whole numbers. `--check` and `--write`
   cannot be combined.
10. A page `docs/POSITIONS.md` gives each definition, what is stated about the distance
    to exact arithmetic, the results that are fixed exactly and the refusals, in plain
    words.

## Expected results

Computed by the oracle on 2026-12-24, before any Rust code. 32-bit words in hexadecimal.

| What | Input | Expected |
|---|---|---|
| logarithm | 1 | exactly zero |
| logarithm | 2 (`40000000`) | `3f317218`, the nearest float to ln 2 |
| logarithm | zero, then -1 | minus infinity, then NaN |
| sine, cosine | zero | the same zero, and exactly 1 |
| sine, cosine | 1 (`3f800000`) | `3f576aa4`, `3f0a5140` |
| sine | `40490fdb`, the float nearest to π | `b3bbbd2e` (-8.74e-8) |
| cosine | `6f79be45` (7.7e28), the float closest to a quarter turn | `b0ddeea9` (-1.6e-9) |
| sine, cosine | an infinity | NaN |
| plan of the pinned model | head 128, base 1,000,000, YaRN by 4 from 8192 | step `3f4e4bac` (0.8058422), speed 0.25, change between pairs 17 and 34, magnitude `3f91be9c` (1.1386294) |
| table of the pinned model | position 0 | every pair: the magnitude and a positive zero |
| table of the pinned model | position 1, pair 0 | `3f1d7e04`, `3f754797` (1.1386294 × cos 1 and sin 1) |
| table of the pinned model | position 1, pairs 17, 18, 33, 34, 63 | `3f91b27f,3cedaba1`, `3f91b76c,3cb71552`, `3f91be9c,398d7d34`, `3f91be9c,3941d493`, `3f91be9c,34bda51e` |
| rotation | head 4, base 10,000, no extension, position 1, values 1, 2, 3, 4 | `bffdf756`, `3ffade06`, `401d9799`, `4080a233` (-1.9841106, 1.9599006, 2.4623778, 4.0197997) |
| rotation | table 1, 0 (no turn), values 3, -4 | 3, -4 |
| rotation | table 0, 1 (quarter turn), values 3, -4 | 4, 3 |
| embedding | 5 rows of 128 values, tokens 4, 4, 0 | row 4 twice, then row 0: 384 values |

The fixture holds 250 lines: 42 single values and one sweep of 261,152 words for the
logarithm; for the sine, and again for the cosine, 74 single values and three sweeps of
232,934 words in all; 31 tables over 11 plans, and 6 pairs of the pinned model written
out at 2 positions; 16 rotations; 4 embedding lookups. Tables and rows of more than 16
values are recorded as a 64-bit fingerprint, and wide rows are drawn by the small
generator of the first slice, which the tests repeat.

Among the single angles are the eight 32-bit floats closest to a whole number of
quarter turns, found with the continued fractions of π/2 over every exponent: the
closest is 1.6e-9 away from one. Two of the largest floats, 2.3e-8 and 4.6e-8 away, are
there too. A reduction that keeps too few digits of π gives a wrong result there.

Stated about the distance to exact arithmetic, and checked by the oracle on its values;
the largest it measured is in brackets. A step is the last 32-bit digit of the exact
value (ulp).

| What | Stated | Where |
|---|---|---|
| logarithm | one of the two nearest floats, under 1 step (0.500) | every positive float |
| sine, cosine | one of the two nearest floats, under 1 step (0.500) | every finite float |
| step between pairs | under 1 step from the base to the power of the 32-bit float nearest to -2 / head (0.446) | every plan |
| magnitude | 4 steps from 1 + 0.1 ln(factor) (0.217) | every factor |
| pairs where the speed changes | the whole numbers under and over the exact values | plans whose exact values are 0.001 or more from a whole number |
| angle of pair `j` | relative distance (3 j + 8) × 2^-24 to the exact angle (0.229 of it) | every position, once rounded to 32 bits |
| entry of a table | 3 steps from the magnitude times the exact cosine or sine of the angle used (1.027) | every position |
| rotated value | 3 × 2^-24 × (\|x0 cos\| + \|x1 sin\|) + 2^-148 from the exact rotation by the table (0.586 of it) | every finite result |

The angle of a pair is a 32-bit float: at position 32767 two neighbouring floats are
0.002 radian apart. The table is therefore exact for the angle that is used, and that
angle is close to the exact one in relative terms only. The reference runtime has the
same limit.

Fixed exactly, and required as such by the oracle:

- ln 1 is a positive zero; the sine of a zero is that zero; the cosine of a zero is 1;
- a sine or a cosine is between -1 and 1 and is never a zero for another angle;
- at position 0 every pair of a table is the magnitude and a positive zero;
- without extension the speed and the magnitude are exactly 1, and with a factor of 1
  the magnitude is exactly 1;
- in the pinned model, pairs 0 to 17 keep the angle of the model without extension, and
  pairs 34 to 63 a quarter of it;
- each rotated word is the one that exact products, rounded one by one, give; with the
  table 1, 0 the values come back as they are, except that a negative zero can come
  back positive;
- each value of an embedding row is the scale of its block or its opposite.

Refused, with the caller's values left as they were:

- a plan for a head of zero or of an odd number of values: `InvalidShape`; a base that
  is not a number over 1: `InvalidFrequency`, a new error; a factor that is not a number
  of 1 or more: `InvalidScale`; a trained context of zero: `InvalidShape`;
- a table whose length is not the head: `InvalidLength`;
- a rotation with no value, with a table that is empty or of odd length, or with values
  that are not whole rows: `InvalidLength`; a table entry that is infinite or NaN:
  `InvalidScale`; a value that is infinite or NaN: `NonFiniteInput`;
- an embedding lookup with no token, or with a row that is not as long as the tokens
  ask: `InvalidLength`; a token that is not a row of the table: `RowOutOfRange`.

Refused once computing has started; the values may then be partly written and are to be
discarded:

- a rotated value that leaves the 32-bit range: `NonFiniteOutput`.

## Acceptance

New scenarios in `features/positions.feature`, each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| P01 | logarithm: the 42 words and the fingerprint of the sweep; exactly zero at 1 |
| P02 | sine and cosine: the 74 words of each and the six fingerprints; the same zero and exactly 1 at zero; NaN for an infinity |
| P03 | tables: the 31 tables, word for word; at position 0 the magnitude and a zero |
| P04 | pinned model: the 6 pairs written out at 2 positions; pairs 0 to 17 are those of the plan without extension times the magnitude; pairs 34 to 63 at position 4 p are those of the plan without extension at position p times the magnitude |
| P05 | rotation: the 16 cases, word for word; no turn, quarter turn, a negative zero that comes back positive |
| P06 | embedding lookup: the 4 cases, word for word |
| P07 | every refusal above, with the values unchanged where that is stated, the bad value placed after valid ones |

Each test counts the lines it has compared and fails on another count. The scenarios run
in the default test run on x86-64, ARM64 and WASM32, and with the minimum Rust version.
The oracle runs in CI on both Linux runners and must reproduce the committed fixture; its
own test alters the fixture and expects a refusal, gives each exact check wrong values
that it must refuse, and searches again for the floats closest to a quarter turn. The
validation record will hold deliberate faults put in each function and the test that
catches each.

The words of the first slice must not change: its exponential is split into a 64-bit
part that the plan also uses, and its fixture must still be found word for word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy, the WASM32 targets.

## Out of scope

- Grouped-query attention: the third slice of TG-004.
- Reading the plan from the metadata of a model file, and what to do with a file that
  declares another type of extension (`linear`, `longrope`) or frequency factors:
  TG-005, the model configuration. This slice takes the values as arguments.
- A comparison with llama.cpp on the real model, and the thresholds of the engine:
  TG-006. No model file is read in this slice; the lookup in the real table is the
  existing `decode_row`, already compared with the reference manifest (G01).
- Speed. A table costs 64 sines and cosines per position, the quarter turns are taken
  away with 128-bit whole numbers, and no figure of speed is claimed or measured.
- Vector code, fused operators, 16-bit or 8-bit values, a cache of tables.
- No change to the 1-bit products, the reader, the memory accounting, the four row
  operators or the reference runtime.

## Dependencies

None added. Python 3.9 for the oracle, as for the other scripts.
