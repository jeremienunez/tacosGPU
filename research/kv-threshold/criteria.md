# The acceptable threshold of a KV cache, and how it is judged

Written on 1 January 2027, before this study ran any cache shorter than 16 bits on its
texts. The owner asked for the conjectures on the KV cache to be tested and for an
acceptable threshold to be set. A rule is not edited after a run: if it turns out badly
chosen, a new trial with a new name replaces it and this page keeps both. An inspection
changed it once, on the same day and before the first run:
[what changed](#changed-before-the-first-run).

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
- **Ten texts of about 8,180 tokens with 32 numbers each.** Lines such as "The access code of
  the red fox is 4829137" are spread over a novel, and the text ends with the list of the
  codes in another order. A number is found when its seven digits are, one after the
  other, the first choice of the model.
- **Two texts of 32,768 tokens**, a French novel and programs, for the 1.7B and the 4B. They
  only serve the second stage.

## The threshold

The reference is the same file with 32-bit activations and a 32-bit cache. *Agreement* is
the share of positions where both choose the same token. *Loss* is the mean divergence of
Kullback and Leibler, in nats.

**A cache is acceptable**, and the engine may offer it as a setting, when all of this holds:

1. Agreement of at least **98.5 %** and loss of at most **0.002**, in each band of
   positions: 0 to 2,047, then 2,048 to 8,191. A cache is not asked for more than what the
   product accepts already: where the lower bound of the agreement of the 8-bit activations is
   under 98.5 %, it is asked instead, and where the upper bound of their loss is over 0.002, it
   is allowed instead.
2. Both with their margin: the lower bound of the agreement and the upper bound of the
   loss are on the right side.
3. At most **1 %** of the numbers that the reference finds are lost, or as many as the 8-bit
   activations lose when that is more.

**A cache is unseen**, and it may be proposed as the default, when it is acceptable without the
exceptions of rule 1, and it also costs no more than the rounding that the browser already applies
to the activations of the 1.7B, and that the engine offers for the hybrid files. That rounding is
no default for the hybrid files: where it is seen, it excuses no default.

4. In each band, its loss is not above the loss of the 8-bit activations at the same
   positions, upper bound of the difference included.
5. It loses no more numbers than they do.

A form that is not shown to hold does not hold: when a bound falls on the wrong side, the
verdict is no, whatever the mean. A verdict is given for one model at a time.

The bounds are drawn by [intervals.py](intervals.py): texts at random, then blocks of 512
positions at random inside each text, 4,000 times. One draw in a hundred falls beyond a bound.
Ten texts are few, so a bound is worth less than that: on texts drawn from known laws it is on
the wrong side of the truth about once in twenty, and once in ten when a few texts lose far
more than the others. [judge.py](judge.py) applies the rule and holds the only copy of the
thresholds. When the reference finds no number at all, a form that fails in a band is refused
and the others get no verdict.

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
normal number to zero, a value too large to the largest finite one. `kv8_g32` has the scale of
the 8-bit cache of llama.cpp. `kv4_g32` has the groups and the cost of its 4-bit cache, not its
scale: here 15 levels on both sides of zero, there 16 levels and a scale that takes the sign of
the largest value, and the squared error is 1.28 times larger here. Above all, llama.cpp turns
the keys and the values before it rounds them, in 8 bits as in 4. So a refusal of `kv8_g32` or of
`kv4_g32` says nothing of the caches of llama.cpp.

Another session works on caches of 1 to 3 bits and on calibrated keys. Its forms will be
judged by this same page.

## What a verdict changes

1. The smallest form that is acceptable for the four files is the one that the engine
   takes after the 16 bits. Between two forms of one cost, the upper bounds of the loss are
   read, one for each file and each band: the form whose highest one is the lower is taken.
2. It is then tried on two texts of 32,768 tokens, on the 1.7B and on the 4B, with the
   same thresholds on the positions from 8,192 on. Two texts give no margin: each one has to
   hold by itself, on its own means, and the 8-bit activations are read on that same text. No
   number is asked there. If it fails, the next one is tried.
3. Becoming the default asks for the verdict "unseen" on the four files, and for the
   owner's word.
4. If a form shorter than 16 bits is retained before the 16-bit cache is written, the plan
   of the engine is revised first.

**For the tree of conjectures.** M8 (a scale per channel and page does at least as well as
one for 16 values) is refuted if `k8p_v8p` gives fewer agreements or a higher loss than
`kv8_g16` on two pairs of texts or more, of the five kinds. M1 and M3 are read on the five
pairs in the same way, against the two thresholds ([pairs.py](pairs.py)). M7 speaks of 512 positions and of the recipes of HorizonKV: it is
judged by its own program, run again under the control below. M8 says at least as well, and it is
taken to the letter: two forms of one worth would refute it nine times in ten, by a position or
two, so the size of the gaps is given with the verdict.

**Control.** On the four texts of the edge study, this study must give again the mean
losses that were recorded: `kv8_g32` 0.00155 and 0.00122 and `kv4_g32` 0.188 within 5 %,
`a8` 0.000381 and `kv8_g16` 0.000887 and 0.000676 within 15 %. The recorded program, rerun
five times with other kernels of its library ([control.csv](data/control.csv)), moves the first
two by 3 % at most and `a8` by 5.7 %; `kv8_g16` was never rerun. A form with other steps or
other groups is 28 % away or more. One that leaves the values exact is only 5.3 and 6.7 % away:
`kv8_g32` shows it, at 5 %, and the other forms are rounded by the same code. A loss that is no
number misses the control. The agreements are reported and decide nothing.
[control.py](control.py) makes the four texts again and compares. The same control replaces
rule 1 of the tiers probe for its next run.

## Changed before the first run

An inspection read this page and its programs twice on 1 January 2027, before this study had run
any condition on its texts, the 8-bit activations included. The author had read some figures that
another session gives for its own caches. The thresholds kept their values, and the loss got the
exception that the agreement had.

| What | Before | Now |
|---|---|---|
| Rule 1, when the activations are under 98.5 % | The page spoke of their agreement, the program read its lower bound | Both speak of the lower bound, as rule 2 does |
| Rule 1, when the activations lose more than 0.002 | The exception was written for the agreement alone: a cache cheaper than the activations was refused where they are accepted | The same exception for the loss, in the second stage too |
| The verdict "unseen" | A cache could take the exception of rule 1, and be proposed as a default because the activations are worse | 98.5 % and 0.002 for every file, without exception |
| Two forms of one cost | The lower loss, without saying on which file and in which band | The highest of the eight bounds decides |
| Margins | Bounds at 5 and 95 %, said to be wrong once in twenty. With ten texts the upper bound of the loss was wrong up to once in five | Bounds at 1 and 99 %, and the page says what they are worth |
| Rule 3 | A flat 1 %: with fewer than 100 numbers found, one lost number refused any cache, even where the activations lose more | Or as many as the activations lose |
| No number found by the reference | Said "numbers not asked" | Said apart, no verdict |
| Second stage | The program also judged the first 8,192 positions of the two long texts, and gave no verdict without numbers | From 8,192 on, each text by itself |
| `kv8_g32`, `kv4_g32` | Said to be the 8-bit and 4-bit caches of llama.cpp | The same groups and cost. llama.cpp turns the keys and the values first |
| Control, and the reading by pairs | Described here, without a program | [control.py](control.py), [pairs.py](pairs.py) |
| Tolerance of the control | 5 % for every loss: two of the five reruns of the recorded program missed it on `a8`. A loss that was no number passed | 15 % for `a8` and `kv8_g16`, 5 % for the two others. It misses |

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
