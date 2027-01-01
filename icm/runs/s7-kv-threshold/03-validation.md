# The acceptable threshold of a KV cache · validation · 2027-01-01

First slice: the rule, its program, and the probe of HorizonKV. Desk computer: Linux x86-64,
Python 3.12.14, NumPy 2.3.5.

## Checks without a model

| Command | Result |
| :--- | :--- |
| `research/kv-threshold/tests/test_study.py` | 22 checks pass |
| `research/horizonkv/tests/test_tiers.py` | 20 checks pass |
| `research/conjectures/tests/test_*.py` | pass, except `test_embed.py`, not run: it needs `requests` |
| `scripts/tests/test_conjectures.py` | 19 tests pass |
| the six `scripts/check_*.py` | pass |
| `git diff --check` | clean |

24 deliberate faults planted in a copy of the study were all seen, before its tables took their
last form. They were not planted again since.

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

## Not run

- Any cache on 8,192 positions: the yardsticks, the eleven caches, the numbers to find again and
  the two texts of 32,768 positions. Leaves K1 to K8 are untested.
- The hosted checks on this branch.

## Limits

512 positions, four documents of this project, imposed tokens, one model. Two pairs of texts are two
observations. The second machine runs other services, so these times are no measure of speed.
