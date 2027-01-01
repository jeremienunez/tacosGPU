# The acceptable threshold of a KV cache · implementation · 2027-01-01

On `feature/tg-015-kv-threshold` from `6ac0dc3`, for the [scope](01-scope.md). First slice: the
rule, the program that will apply it, and the probe of HorizonKV at 512 positions. No cache is
judged on 8,192 positions yet.

## The rule and its program

- `b5e6e3d`: the [rule](../../../research/kv-threshold/criteria.md), its predictions, leaves K1 to K8
  and the sealed section of their [trial](../../../research/conjectures/trials/criteria.md), before
  any run.
- `e53ff1e`, `2e938f1`, `4898718`: the [study](../../../research/kv-threshold/README.md), one role for
  each file. It reads a text at once on the graphics card, with the exact weights of a model file,
  and compares each cache with 32 bits. [judge.py](../../../research/kv-threshold/judge.py) holds the
  only copy of the thresholds.

## The probe of HorizonKV

- [tiers.py](../../../research/horizonkv/tiers.py) ran unchanged on both pairs of texts, and
  [first_positions.py](../../../research/edge/first_positions.py) gives the edge probe its second pair.
  [record.py](../../../research/horizonkv/record.py) keeps what they printed.
- [checks/horizonkv.py](../../../research/conjectures/checks/horizonkv.py) reads leaves M7 and M8. It
  applies rule 1 first: a run that misses its controls gives no reading.
- M4 now needs the two pairs of texts.

## Deviations

- The probe did not run on the desk computer. Its 4-bit control moves there by 4 to 14 agreements
  of 1,024, because OpenBLAS takes other kernels without AVX-512, and the rule discards such a run.
- M8 asked for three sessions in an order that alternates. The probe has no time in it and gives the
  same digits at each run on the same kernels: the two pairs of texts are the observations.
- The paragraph of the rule on the 16-bit cache and the 8-bit activations says "Not measured yet".
  It is completed, and committed, before the first shorter cache runs on the graphics card.

## Correction before the first run

For the [list](01-scope.md#correction-before-the-first-run) of the inspection of
[#82](https://github.com/jeremienunez/tacosGPU/pull/82).

- [reading.py](../../../research/kv-threshold/reading.py) and
  [measure.py](../../../research/kv-threshold/measure.py) start from the lowest 32-bit float instead
  of an infinity that the compiler of the card does not name. A score that low cannot occur.
- [judge.py](../../../research/kv-threshold/judge.py): numbers lost up to what the activations lose;
  a reference that finds none gives no verdict; `--far` reads the long texts one by one.
- [intervals.py](../../../research/kv-threshold/intervals.py): one draw in a hundred beyond a bound.
- [tables.py](../../../research/kv-threshold/tables.py) gives each stage its own table, and refuses a
  text of the other one. [texts.py](../../../research/kv-threshold/texts.py) cuts the two long texts,
  whose hashes are recorded for the 1.7B and the 4B. The short texts did not change.
- [control.py](../../../research/kv-threshold/control.py) and
  [pairs.py](../../../research/kv-threshold/pairs.py) are new: one promised reading each.
- Leaves K4, K5, K6 and K8 of the tree repeat the rule in their `threshold`: they follow it.

The [second reading](01-scope.md#correction-before-the-first-run), on the same branch, tests first:

- `62c9369`, `4ecede5`: the judge allows the upper bound of the loss of `a8` where it is over 0.002,
  band by band, and the loss of `a8` on the same text in the second stage. The new column
  `loss_allowed` says what was allowed. A band without a block is an error. In the control and in the
  pairs, a value that is no number is a miss.
- `c67d0bd`, `9dfb4ed`: the verdict "unseen" is held to the thresholds themselves.
- `a87b5f1`, `a3e3b4c`: the page, the tree and the commands of the second stage say the same.

## Commands

```sh
python3 research/kv-threshold/tests/test_study.py
for test in research/conjectures/tests/test_*.py; do python3 "$test"; done
python3 research/horizonkv/tests/test_tiers.py
python3 scripts/check_conjectures.py
```
