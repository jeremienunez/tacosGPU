# The acceptable threshold of a KV cache · validation · 2027-01-01

First slice: the rule, its program, and the probe of HorizonKV. Desk computer: Linux x86-64,
Python 3.12.14, NumPy 2.3.5.

In `main` as `1b22fee` since 2027-01-01, by
[#82](https://github.com/jeremienunez/tacosGPU/pull/82), with its correction
[#86](https://github.com/jeremienunez/tacosGPU/pull/86). The
[hosted checks](https://github.com/jeremienunez/tacosGPU/actions/runs/53156191582) passed
there. The gate of this record stays failed: no shorter cache was judged on 8,192 positions.

## Checks without a model

| Command | Result |
| :--- | :--- |
| `research/kv-threshold/tests/test_study.py` | 22 checks pass |
| `research/horizonkv/tests/test_tiers.py` | 20 checks pass |
| `research/conjectures/tests/test_*.py` | pass, except `test_embed.py`, not run: it needs `requests` |
| `scripts/tests/test_conjectures.py` | 19 tests pass |
| the six `scripts/check_*.py` | pass |
| `git diff --check` | clean |

24 deliberate faults were planted one by one in a copy of the study: its checks see all of them.

## The probe of HorizonKV on the real weights

On a second x86-64 machine, a Xeon with AVX-512: four threads, NumPy 2.3.5 with its OpenBLAS. The
pinned 1.7B file and the texts of commit `94ccf76`, whose hashes the program prints.

| Passage | Time | Controls |
| :--- | ---: | :--- |
| `tiers.py`, selection texts | 589 s | 1,010 and 789 agreements, mean loss 0.000887: the records |
| `tiers.py`, held-out texts | 585 s | 1,009 agreements, mean loss 0.000676: the record |
| `model_probe.py --long` | 367 s | its ten conditions: the record, digit for digit |
| `first_positions.py` | 365 s | `kv8` on the held-out texts: the record, digit for digit |

The [findings](../../../research/horizonkv/RESULTS.fr.md) give the table. The tree reads it: M4 and
M7 refuted, M8 standing. In its tests, M7 and M8 read nothing in a run that misses a control.

## The correction before the first run

| Found | Checked by |
| :--- | :--- |
| The programs of the card do not compile | Each of them compiled by itself with the compiler of CUDA, on the desk computer |
| The page and the judge ask two things | A cache between the mean and the lower bound of the activations |
| Bounds too often wrong | 1,000 sets of ten texts drawn from two known laws: a bound misses the truth less than once in twenty on even texts, and less than three times in twenty when a few texts lose far more |
| The second stage judges the first positions, without a verdict | A cache that fails before 8,192 and holds after it, and two texts of which one fails |
| A lost number refuses any cache | 90 numbers known, five lost by the activations: a cache may lose five, not six |
| No number found | A reference that finds none |
| No program for the control and the pairs | Losses moved by less and by more than their tolerance, and two texts of each kind |
| A control that discards a right program | The five reruns of the recorded program, in `data/control.csv`, all hold |
| The loss has no exception | A cache at the loss of the activations, one between their mean and their bound, one above. The same on two long texts, each with its own activations. What they lose in one band excuses nothing in the other |
| A default excused by the activations | Four caches under activations that are seen: only the one that holds both thresholds is "unseen" |
| A loss that is no number | One in the control, and one on each pair of texts |
| A band without a block | A table that stops at 2,048 |

[test_study.py](../../../research/kv-threshold/tests/test_study.py) went from 22 to 34 checks, written
first and seen failing. The second reading brings them to 44: six of the first 42 fail on the program
before `4ecede5`, and four of the 44 on the one before `9dfb4ed`. Deliberate faults were planted one by
one in a copy of the study, 48 at the first reading and 66 on the program of `4ecede5`: its checks see
all of them. The 69 of the last program have not run yet.

The two pairs of texts of the control are made again from commit `f0d2a6c`, with the recorded hashes.
The two texts of 32,768 tokens were cut once for the 1.7B and once for the 4B, and the short ones are
the same as before.

## Not run

- Any cache on 8,192 positions: the yardsticks, the eleven caches, the numbers to find again and
  the two texts of 32,768 positions. Leaves K1 to K8 are untested.
- The control and the checks of the kernels on the card: they wait for their turn on the machine.

## Limits

512 positions, four documents of this project, imposed tokens, one model. Two pairs of texts are two
observations. The second machine runs other services, so these times are no measure of speed.
