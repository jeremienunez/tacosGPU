# TG-015 · The format of the KV cache

On `feature/tg-015-kv-formats` from `1b22fee`. The owner, on 1 January 2027: start the work on the
KV cache, with an independent review. Processor only: the kernels of the graphics card come later.

## What is asked

One setting, `kv-format`, the same name on every path:

| Format | Rule |
| --- | --- |
| `f32` | The one of today, the same outputs to the bit. It stays the default |
| `f16` | The approved plan, node K1: whole-number rounding, to the nearest, ties to even |
| 4 bits | Keys and values, the format judged as `m4/m4`, which the owner calls comfortable |
| 2 bits | Keys and values, the format judged as `m2/m2`, which the owner calls aggressive |

The work comes in three slices: the frame and `f16`; the pages of 4 and 2 bits; the cache made of
these pages. This run records the three.

## Expected, first slice

| Check | Expected |
| --- | --- |
| Values at the limits: too small, midway, too large | The bits of a Python reference |
| `kv-format=f32`, the 1.7B and the hybrid files | The outputs of before, to the bit |
| `kv-format=f16`, small models of both families | The keys, the values and the tokens of a Python reference |
| Memory plan | The cache counted at half; a budget between the two formats admits one and refuses the other |
| A word that the table does not offer | Refused by the name of the setting |

## Conjectures

K1 and K2 of the [tree](../../../research/conjectures/tree.json) say that a 16-bit cache is
invisible on the 1.7B and on the hybrid files. Their rule is written and their trial has not run:
this work does not run it, and `f16` is offered, not proposed as the default.

## Known before the work

For 4 and 2 bits, word by word at 32,768 positions: 4 bits pass on the 9B (98.87 %) and miss the
threshold on the 4B (98.42 % for 98.5 %). 2 bits were not judged word by word. Neither was judged
at 262,144 positions, nor on the 27B. No speed was measured.

## Out of scope

- The kernels of the graphics card. The web module and its pages came in on the same day, for the
  setting alone: no request passes without it.
- A change of default: the owner decides on evidence.
- Any campaign, and any long context on the processor.

## Second slice: 4 and 2 bits without a file

Decided on 2027-01-02. The pages of 4 and of 2 bits first asked for matrices calibrated for each model, and no
file has some. Signs and the matrix of Walsh-Hadamard mix a head with nothing to fetch: `h4` and `h2`, for every
model whose heads are a power of 2.

| Format | What was known when it was chosen |
| --- | --- |
| `h4`, the comfortable mode | One text on the 9B, 32,768 positions: 98.29 % of the first choices of `f32`, 4,026 of 4,096, for 98.5 % asked by the trial. Loss 0.00098. The trial does not pass. The format is taken with that figure known, and the threshold does not move |
| `h2`, the aggressive mode | Nothing without matrices. It is kept for who accepts that |

The formats with matrices, `m4` and `m2`, stay in the core for a caller that lends them. Acceptance: Q30 to Q37,
M18, N14 and N15. Outside: the kernels of the graphics card, the page, the default, and any campaign.

## Third slice: the same pages on a graphics card

A hybrid file opened on a graphics card takes `h4` or `h2`, with the pages of the processor: 128 tokens that fill in
16 bits, then close in 4 or in 2. The format is the one of the [second slice](#second-slice-4-and-2-bits-without-a-file);
only where it is computed changes.

- `f32` keeps its plan and its calls.
- A page closes in the submission of the token that fills it, and a batch stops at the end of a page.
- Acceptance: N16, on a real card, held to the processor in the same format.

Outside: the 1.7B, `f16`, `m4` and `m2` on a card, each refused by `kv-format`; the page of the site, which comes next;
the default; any campaign and any speed.
