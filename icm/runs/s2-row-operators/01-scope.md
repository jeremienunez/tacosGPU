# TG-004 — first slice: the operators that act on one row of values

## Requirements and baseline

The [TODO](../../../TODO.md) lists TG-004 as "embedding, RMSNorm, RoPE, GQA, SwiGLU,
softmax and residuals; deterministic operator differential fixtures". The
[PO](../../../docs/PO.md) asks for calculations that can be trusted (US-04: norm, RoPE,
SwiGLU and attention tested against an oracle, limit dimensions), for tolerances
documented operator by operator and no NaN or infinity (NFR-01), and for a simple scalar
reference in 32-bit floats (ADR-005). Its table of kernels names RMSNorm, SiLU / SwiGLU
and the residual as 32-bit float baselines.

Baseline `6eb91b7`, `main` after [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13), green CI
([51638560853](https://github.com/jeremienunez/tacosGPU/actions/runs/51638560853)). The crate reads a model file, counts its bytes and multiplies
a row of values by 1-bit weights. It has no other operator of the model: nothing
normalizes, activates or turns scores into probabilities.

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md), [reference page](../../../docs/REFERENCE.md).
- Read on 2026-12-24 in the pinned source of llama.cpp (`868803e`), the reference runtime:
  - `src/models/qwen3.cpp`: a block normalizes, projects to queries, keys and values,
    normalizes queries and keys head by head, rotates them, attends, adds the result to
    its input, normalizes again, applies the gated feed-forward and adds again. One
    last normalization precedes the output.
  - `ggml/src/ggml-cpu/ops.cpp`, RMS normalization: the squares are 32-bit products
    added in a 64-bit sum; `mean = sum / n` and `scale = 1 / sqrt(mean + eps)` in 32
    bits; each value is multiplied by the scale, then by its gain.
  - `ggml/src/ggml-cpu/vec.h` and `vec.cpp`: SiLU is `x / (1 + exp(-x))`, and the gated
    activation multiplies it by the other projection. Softmax subtracts the largest
    score, takes exponentials, adds them in a 64-bit sum and multiplies by its inverse.
    On x86-64 and ARM64 the exponential used is a vector approximation that differs
    between the two; the scalar formula is the same.
- [Reference manifest](../../../fixtures/bonsai-1.7b/reference_directory.tsv) of the pinned model: width 2048, 16 heads
  of 128 values, feed-forward width 6144, `layer_norm_rms_epsilon` = 1e-6
  (word `358637bd`).
- Tried on the owner's VM the same day: a `no_std` library that calls `f32::sqrt` or
  `f32::exp` does not compile, with Rust 1.81.0 or 1.95.0 ("no method named `sqrt` found
  for type `f32`"). Both functions belong to the standard library.

## Scope

One slice: the four operators of the model that act on one row of values, and the two
elementary functions they need. `no_std`, without allocation, dependency or `unsafe`.

1. **Square root** of a 32-bit float, correctly rounded, computed on whole numbers.
2. **Exponential** of a 32-bit float: `x = k ln 2 + r`, a sum of 14 terms in `r` in
   64-bit floats, one rounding to 32 bits.
3. **RMS normalization**, in place: the values are consecutive rows of as many values
   as the gain; each row is divided by the root of its mean square plus epsilon and
   multiplied by the gain. One row of 2048 for a block, 16 rows of 128 for the heads.
4. **Gated activation** (SwiGLU), in place: `gate / (1 + exp(-gate)) * up`.
5. **Softmax**, in place: `exp(score - max)` divided by their sum.
6. **Residual addition**, in place: `state + update`.
7. Each operator follows the scalar definition read in the reference runtime,
   operation for operation, with the exponential of point 2.
8. Only additions, subtractions, products and divisions of IEEE 754 floats and whole
   number operations are used, in a fixed order. The same input words must then give
   the same output words on every target. The expected words are recorded.
9. **Independent oracle**: the operators written a second time in Python, from their
   definition, with no Rust code. It writes the expected words to
   `fixtures/operators/row_operators.tsv` and checks each of them against exact
   arithmetic on fractions before writing. `--check` and `--write` cannot be combined.
10. A page `docs/OPERATORS.md` gives each definition, the distance to exact arithmetic
    that is stated and the refusals, in plain words.

## Expected results

Computed by the oracle on 2026-12-24, before any Rust code. 32-bit words in hexadecimal.

| Operator | Input | Expected |
|---|---|---|
| square root | 2 (`40000000`) | `3fb504f3`, the nearest float to √2 |
| square root | smallest positive float (`00000001`) | `1a3504f3` |
| square root | -1 | NaN |
| exponential | 1 (`3f800000`) | `402df854`, the nearest float to e |
| exponential | `42b17217`, then the next float `42b17218` | `7f7fff84`, then infinity |
| exponential | `c2cff1b4`, then the next float `c2cff1b5` | smallest positive float, then zero |
| RMS normalization | row 3, 4; gain 1, 1; epsilon 0 | `3f593924`, `3f90d0c3` (0.8485281, 1.1313709) |
| gated activation | gate -100, up -2 | zero |
| softmax | scores 0 and ln 2 | `3eaaaaab`, `3f2aaaab` (one third, two thirds) |
| softmax | scores -1000, 0, 1000 | 0, 0, 1 |
| addition | 1 + 2^-24 | 1 (tie, to the even neighbour) |

The fixture holds 123 lines: 38 single values and one sweep of 261,152 words for the
square root; 50 single values and two sweeps of 136,318 and 136,557 words for the
exponential; 11 cases of normalization, 5 of gated activation, 10 of softmax and 6 of
addition. Wide rows (128, 2048 and 6144 values, 512 and 4096 scores) are drawn by a
small generator that the tests repeat, and recorded as a 64-bit fingerprint.

Distance to exact arithmetic, in steps of the last 32-bit digit (ulp), stated and
checked by the oracle on its values; the largest it measured is in brackets:

| Operator | Stated | Where |
|---|---|---|
| square root | the nearest float (0.5) | every positive float |
| exponential | one of the two nearest floats, under 1 step (0.500) | every float |
| RMS normalization | 6 steps (2.397) | mean square plus epsilon at least 2^-100, result not subnormal |
| gated activation | 5 steps (2.210) | gate at least -88, result not subnormal |
| softmax | relative distance (6 + \|score - max\| + ln n) × 2^-24 (0.708 of it) | score at most 87 under the largest, result not subnormal |
| addition | the nearest float (0.5) | every finite sum |

Corrected after the review of pull request 14: "result not subnormal" was not the right
range for the normalization and the gated activation. The range that holds is on the
[operators page](../../../docs/OPERATORS.md) and in the [review follow-up](02-implementation.md#review-follow-up). This table is
kept as it was gated.

Outside these ranges the words are still recorded and must still be found; only the
distance is not stated. A gate under -88 gives a result closer to zero than 2^-120 times
the other value; a score more than 87 under the largest gives a probability under 2^-125.

Refused, with the slice of values left as it was:

- no value, lengths that do not match, values that are not whole rows: `InvalidLength`;
- an epsilon that is negative, infinite or NaN: `InvalidEpsilon`, a new error;
- a gain that is infinite or NaN: `InvalidScale`;
- a value that is infinite or NaN: `NonFiniteInput`.

Refused once computing has started; the slice may then be partly written and is to be
discarded:

- a result that is infinite or NaN, or a mean square that leaves the 32-bit range:
  `NonFiniteOutput`. A row of zeros with an epsilon of zero is such a case.

## Acceptance

New scenarios in `features/operators.feature`, each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| O01 | square root: the 38 words and the fingerprint of the sweep; the same word as the processor's own square root on 1,049,091 floats |
| O02 | exponential: the 50 words and the two fingerprints |
| O03 | RMS normalization: the 11 cases, word for word |
| O04 | gated activation: the 5 cases, word for word; zero at -88.73 and under |
| O05 | softmax: the 10 cases, word for word; each row adds up to 1 within 2^-22 |
| O06 | addition: the 6 cases, word for word |
| O07 | every refusal above, with the slice unchanged where that is stated |

Each test counts the lines it has compared and fails on another count: an empty or
shortened fixture cannot pass. The scenarios run in the default test run on x86-64,
ARM64 and WASM32, and with the minimum Rust version. The oracle runs in CI on both
Linux runners and must reproduce the committed fixture; its own test alters the fixture
and expects a refusal. The validation record will hold deliberate faults put in each
function and the test that catches each.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy, the WASM32 targets.

## Out of scope

- Embedding lookup, rotary positions (they need a sine and a cosine) and grouped-query
  attention: the next slices of TG-004.
- A comparison with llama.cpp on the real model, and the thresholds of the engine:
  TG-006. No model file is read in this slice.
- Tokenizer, model configuration, KV cache, session, sampler: TG-005.
- Speed. The square root works bit by bit and the exponential divides 13 times: this
  is the reference path, and no figure of speed is claimed or measured.
- Vector code (NEON, WASM SIMD), fused operators, 16-bit or 8-bit values.
- No change to the 1-bit products, the reader, the memory accounting or the reference
  runtime.

## Dependencies

None added. Python 3.9 for the oracle, as for the other scripts.
