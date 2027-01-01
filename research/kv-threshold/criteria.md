# The acceptable threshold of a KV cache, and how it is judged

Written on 1 January 2027, before this study ran any cache shorter than 16 bits on its
texts. The owner asked for the conjectures on the KV cache to be tested and for an
acceptable threshold to be set. A rule is not edited after a run: if it turns out badly
chosen, a new trial with a new name replaces it and this page keeps both.

**Question.** Which form of KV cache may the engine offer, and which one may become its
default, for the 1.7B and for the hybrid files, on long texts too?

## What was known when this page was written

These figures come from other trials, on other texts. They did not choose the thresholds,
but the author had read them.

- The [edge study](../edge/RESULTS.fr.md), 512 positions, 1.7B: 8 bits with one scale for
  16 values passes the two thresholds of NFR-02 by one position, 8 bits with one scale for
  32 values misses them, 4 bits fails by far.
- The [tiers probe](../horizonkv/criteria.md), run by another agent on 1 January 2027 on
  the same four texts: one scale per channel and per page of 16 positions keeps 1,021 and
  1,023 of 1,024 first choices on 8 bits, 1,009 and 1,012 on 6 bits. The 4-bit forms of
  HorizonKV, turned or centred, keep 849 to 998. That run missed the control of its own
  rule: see the next section.
- On the hybrid files, nothing was known.

## What the product already accepts

The threshold of NFR-02 is "inspired by BitGPU, to recalibrate per model". So this page
starts from calculations that the product already accepts, and measures what they move.

**Another processor.** The recorded program of the edge study, with the same weights and
the same tokens, was run unchanged under four kernels of the same matrix library and with
one, three and six threads ([control.csv](data/control.csv)):

| Cache of the recorded program | Recorded, of 1,024 | Here, of 1,024 | Mean loss recorded | Mean loss here |
|---|---:|---:|---:|---:|
| 16 bits | 1,024 | 1,024 | 1.72e-7 | 1.71e-7 to 1.80e-7 |
| 8-bit activations, exact cache | 1,009 | 1,009 to 1,013 | 3.81e-4 | 3.61e-4 to 4.03e-4 |
| 8 bits, one scale for 32 values | 1,005 | 1,003 to 1,006 | 1.55e-3 | 1.52e-3 to 1.58e-3 |
| 4 bits, one scale for 32 values | 789 | 769 to 780 | 0.188 | 0.185 to 0.194 |

A count of first choices moves by 4 to 14 positions of 1,024 for no reason but the order
of the additions. The mean loss moves by 2 to 6 %. Two things follow. The tiers probe
asked its control to give 789 again within one position: no machine of ours does, and the
rule was badly chosen. And a form that passes or misses by a few positions of 1,024 has
proved nothing: this study counts tens of thousands.

**Added on the same day, before any run of this study.** A second machine has the AVX-512
kernels of that library (`skylakex-4` in the table). It gives the whole record again, digit
for digit, 789 included. So one sentence above is wrong: a machine of ours does give 789
again, and the record was made under that family of kernels. The rest stands. The same
calculation under another family moves by 4 to 14 positions, and no rule of this page
changes. M7 is judged on that machine, where the first control of the tiers probe can also
be read as it was written.

**16-bit cache and 8-bit activations**, on the texts of this study. Not measured yet. This
paragraph is completed, and committed, before the first shorter cache runs. The rule below
does not change then: where it depends on these measures, it says how.

## The texts

Tokens that are imposed: the text goes on whatever the model would have chosen. The
sources and the hash of every text are in [texts.csv](data/texts.csv).

- **Ten texts of 8,192 tokens** for each model, two of each kind: French novels, English
  novels, documents, programs, and conversations that the tested model wrote itself.
- **Ten texts of 8,192 tokens with 32 numbers each.** Lines such as "The access code of
  the red fox is 4829137" are spread over a novel, and the text ends with the list of the
  codes in another order. A number is found when its seven digits are, one after the
  other, the first choice of the model.

## The threshold

The reference is the same file with 32-bit activations and a 32-bit cache. *Agreement* is
the share of positions where both choose the same token. *Loss* is the mean divergence of
Kullback and Leibler, in nats.

**A cache is acceptable**, and the engine may offer it as a setting, when all of this holds:

1. Agreement of at least **98.5 %** and loss of at most **0.002**, in each band of
   positions: 0 to 2,047, then 2,048 to 8,191. Where the 8-bit activations themselves do
   not reach 98.5 %, their own lower bound is asked instead: a cache is not asked for more
   than what the product accepts already.
2. Both with their margin: the lower bound of the agreement and the upper bound of the
   loss are on the right side. One draw in twenty falls beyond a bound.
3. At most **1 %** of the numbers that the reference finds are lost.

**A cache is unseen**, and it may be proposed as the default, when it is acceptable and it
also costs no more than the rounding that the browser already applies to the activations
of the 1.7B, and that the engine offers for the hybrid files:

4. In each band, its loss is not above the loss of the 8-bit activations at the same
   positions, upper bound of the difference included.
5. It loses no more numbers than they do.

A form that is not shown to hold does not hold: when a bound falls on the wrong side, the
verdict is no, whatever the mean. A verdict is given for one model at a time.

The bounds are drawn by [intervals.py](intervals.py): texts at random, then blocks of 512
positions at random inside each text, 4,000 times. [judge.py](judge.py) applies the rule
and holds the only copy of the thresholds.

## What is tried

The page of positions that is being written is read exact, and it is rounded once it is
full. A cache without pages is rounded at once. Every position is read, none is dropped.

| Name | Keys | Values | Bits for a value, scale included |
|---|---|---|---:|
| `a8` | exact | exact, activations on 8 bits by 32 | 32 |
| `kv16` | 16 bits | 16 bits | 16 |
| `kv8_g32` | 8 bits, one scale for 32 channels | the same | 8.5 |
| `kv8_g16` | 8 bits, one scale for 16 channels | the same | 9 |
| `kv4_g32` | 4 bits, one scale for 32 channels | the same | 4.5 |
| `k8p_v8p` | 8 bits, one scale per channel and page of 16 | the same | 9 |
| `k8p64_v8p64` | 8 bits, one scale per channel and page of 64 | the same | 8.25 |
| `k6p_v6p` | 6 bits by page of 16 | the same | 7 |
| `k6p_v6g` | 6 bits by page of 16 | 6 bits, one scale for 16 channels | 7 |
| `k6p_v4g` | 6 bits by page of 16 | 4 bits, one scale for 16 channels | 6 |
| `k4p_v4g` | 4 bits by page of 16 | 4 bits, one scale for 16 channels | 5 |

`kv16` rounds as the engine will: to the nearest, ties to even, a value too small for a
normal number to zero, a value too large to the largest finite one. `kv8_g32` and
`kv4_g32` have the scale of the 8-bit and 4-bit caches of llama.cpp, without the rotation
that its PrismML version adds on 4 bits.

Another session works on caches of 1 to 3 bits and on calibrated keys. Its forms will be
judged by this same page.

## What a verdict changes

1. The smallest form that is acceptable for the four files is the one that the engine
   takes after the 16 bits. Ties go to the lower loss.
2. It is then tried on two texts of 32,768 tokens, on the 1.7B and on the 4B, with the
   same thresholds on the positions from 8,192 on. If it fails there, the next one is tried.
3. Becoming the default asks for the verdict "unseen" on the four files, and for the
   owner's word.
4. If a form shorter than 16 bits is retained before the 16-bit cache is written, the plan
   of the engine is revised first.

**For the tree of conjectures.** M8 (a scale per channel and page does at least as well as
one for 16 values) is refuted if `k8p_v8p` gives fewer agreements or a higher loss than
`kv8_g16` on two pairs of texts or more, of the five kinds. M1 and M3 are read on the five
pairs in the same way. M7 speaks of 512 positions and of the recipes of HorizonKV: it is
judged by its own program, run again under the control below.

**Control.** On the four texts of the edge study, this study must give again the mean
losses that were recorded, within 5 %: `kv8_g16` 0.000887 and 0.000676, `kv8_g32` 0.00155
and 0.00122, `a8` 0.000381, `kv4_g32` 0.188. The agreements are reported and decide
nothing. The same control replaces rule 1 of the tiers probe for its next run.

## Predictions, recorded before the run

- `kv16` is unseen on the four files.
- `k8p_v8p` is unseen on the four files, with a tenth of the loss of `a8` or less.
- `kv8_g32` is refused on the 1.7B, for its agreement, and acceptable on the hybrid files:
  they hold a cache in one block of four only.
- `kv8_g16` passes on the hybrid files. On the 1.7B: no prediction, it stands on the edge.
- `k6p_v6p` and `k6p_v6g` are acceptable on the four files and unseen on the hybrid ones.
- `k6p_v4g`: acceptable on the hybrid files. On the 1.7B: no prediction.
- `k4p_v4g` and `kv4_g32` are refused on the 1.7B. On the hybrid files: no prediction.
- With pages, the loss of the second band is above the loss of the first one: the share of
  the cache that is rounded grows with the position.

## Discard a run and say so

If the control misses, if two conditions were not given the same tokens, or if the hash
of a text is not the one of [texts.csv](data/texts.csv).
