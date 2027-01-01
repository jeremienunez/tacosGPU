# Decision rules of the trials

A trial is a measurement made for the tree after its first pass, to test a conjecture
that the recorded data left standing. Each rule below was written on 31 December 2026,
before the first run of its trial. A rule is never edited after a run: if it turns out
badly chosen, a new trial with a new name replaces it and this page keeps both.

Both trials run on the desk computer only (Intel Core Ultra 9 275HX, Linux x86-64).
They say nothing about ARM, the phone or a browser. They read no model.

## 1. `crossover` — where the 8-bit block table overtakes the 4-bit table

**Conjecture under test (N4).** The [edge study](../../edge/RESULTS.fr.md) counts
additions and finds that going from a 4-bit table to an 8-bit table pays from 450 rows
on, with equal unit costs, and caches, loads and decoding left out. Its measurements
only place the change between 16 and 1,024 rows, a factor of 64.

**Prediction that can fail.** On the desk computer the change falls within a factor of
two of the arithmetic: above 225 rows and below 900.

**Design.** The program of the edge study, [lab.rs](../../edge/lab.rs), compiled with
the flags of `research/edge/run.sh native`, unchanged except for its list of shapes:
112, 160, 225, 318, 450, 636 and 900 rows by 2,048 columns (steps of √2 around 450).
Its loop is kept: three warm-up rounds, then sixteen timed rounds in which the order of
the eight methods rotates. One thread. The whole program is run three times, one after
the other: three runs.

**Measure.** For each run and each shape, the median over the sixteen rounds of the
time of `lut8_k128` divided by the time of `lut4` in the same round. Under 1, the 8-bit
block table is the faster of the two at that shape.

**Rule.** In one run, the prediction is contradicted if the median is under 1 at 225
rows (the change is below 225) or above 1 at 900 rows (the change is above 900).
Contradicted in two runs or three: refuted. In one run: contested. In none: standing.

**Reported, and deciding nothing.** The row count at which the median crosses 1 in each
run, read by a straight line between the two shapes that surround the crossing, on a
logarithmic scale of rows. Whether the medians fall as the rows grow.

**Discard the run and say so** if the check of a shape against the independent
reference of the program gives a relative error above 1e-4, or if another program
loads the processor during the run.

## 2. `floors` — the table against the panels, a second session

**Conjectures under test.** N5: on the desk computer the table kernel
(`lut8-panel1024`) reads at least twice as many weights per second as `panel4`, cold
and hot, from 1 to 24 threads. X4b: `panel4` gives exactly the values of the scalar
path. Both stand on one session of [Magnitude](../../magnitude/RESULTS.fr.md): eight
rows, lowest ratio 2.39.

**Design.** The three commands of [the Magnitude page](../../magnitude/README.md),
unchanged, in its order: one thread with seven rounds, four and eight threads with
fifteen rounds, twenty-four threads with fifteen rounds. The outputs are kept one after
the other, with one header, as that study keeps them.

**Rule for N5.** For each of the eight pairs of thread count and regime, the ratio of
the `gb_per_s` of `lut8-panel1024` to that of `panel4`. A pair under 2 contradicts the
conjecture. Two pairs or more under 2 in this session: refuted. One pair: contested.
None: standing, now on two sessions.

**Rule for X4b.** `rel_rms_vs_scalar` of `panel4` must be exactly zero on its eight
rows. One row that is not zero refutes it: the count is exact.

**Reported, and deciding nothing.** The share of the memory floor that `panel4`
reaches at each thread count, next to the first session: the tree already holds
"under a tenth of the floor at any thread count" as refuted at 8 and 24 threads.

**Discard the run and say so** if another program loads the processor during it.

## 3. `kv_threshold` — how short the KV cache may be

Written on 1 January 2027, before the first run of this trial. Unlike the two others, it
reads the model files, on the graphics card of the desk computer.

**Conjectures under test.** K1 to K8: which forms of the KV cache the engine may offer, on
Bonsai 1.7B and on the 2B, 4B and 9B files of Ternary-Bonsai-2.

**Design, thresholds and texts.** Those of [the study](../../kv-threshold/criteria.md):
ten texts of 8,192 tokens and 320 numbers to find again for each file, the same file with
32-bit activations and cache as the reference, and two verdicts given by its program
[judge.py](../../kv-threshold/judge.py), "acceptable" and "unseen".

**Rule for K1 to K6.** Each of them names a cache, the files and the verdict that it
expects; "unseen" is also "acceptable". One file with a lesser verdict refutes it.

**Rule for K7.** It is contradicted by a file where the mean loss of the positions from
2,048 to 8,191 is not above the one of the positions before, for `k8p_v8p` or for
`k6p_v6p`. Two files: refuted. One file: contested.

**Rule for K8.** The cache that the study retains is judged on two texts of 32,768 tokens,
on the positions from 8,192 on, on the 1.7B and on the 4B. One file that misses the
agreement or the loss refutes it.

**Discard the run and say so** if the study's own control misses, if the hash of a text is
not the recorded one, or if two conditions did not read the same tokens.

## 4. `native_card` — the engine on a graphics card, with and without a browser

Written on 1 January 2027, before the first run of this trial. It reads the model files, on the
graphics card of the desk computer. It measures no speed.

**Conjectures under test.** X7: the native program gives the answers that the page gives in Chrome.
M13: when a file is opened at its whole context, the card holds what the text needs.

**Design.** The program of `crates/tacosgpu-native`, through Vulkan, one process for each row, under
the 8-bit rule. Its requests are those of [the page](../../hybrid/engine/EXECUTOR.md): the 56 rows of
the 4B with a context of 512. Then four of these requests on the 4B and on the 9B, and one short
prompt on the 1.7B, each without a context given, so that the one of the file is taken.
`scripts/native_requests.py --record` writes one line for each row.

**Rule for X7.** A row that the page gives equal to the CUDA runtime must be equal to it here too. A
row that parts there must part here at the same place, for the same token. One row that does
otherwise refutes the conjecture: the count is exact.

**Rule for M13.** At the end of a text, the card holds, above the bytes of a model that opens, at most
twice the keys and values of the tokens of this text, prompt included. One row above this bound, or
one file that does not open at its whole context, refutes the conjecture.

**Reported, and deciding nothing.** The bytes that the whole context would take.

**Discard the run and say so** if the program is not the one of the recorded commit.
