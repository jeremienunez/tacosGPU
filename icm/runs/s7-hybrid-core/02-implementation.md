# TG-013 · Implementation, first part: the Python reference

This stage is open and not finished. What exists on 30 December 2026 is the reference
that the [scope](01-scope.md) asks for before any Rust code: 64-bit floats, tables
brought back to the plain basis, the convolution on the whole text at once, stated
tolerances. **No Rust code computes the hybrid graph yet**, and the scenarios of
[hybrid.feature](../../../features/hybrid.feature) are still planned.

## What was written

| Path | Role |
| --- | --- |
| [hybrid_ptq.py](../../../scripts/hybrid_ptq.py) | PTQ1_0 block and Walsh–Hadamard rotation, each written twice |
| [hybrid_model.py](../../../scripts/hybrid_model.py) | keys, tensors, tables in the plain basis; refuses what it does not compute |
| [hybrid_reference.py](../../../scripts/hybrid_reference.py) | the reference, a whole text at once |
| [hybrid_steps.py](../../../scripts/hybrid_steps.py) | the second writing, token by token on stored tables |
| [hybrid_math.py](../../../scripts/hybrid_math.py) | exponential, sine and power identical on every machine |
| [hybrid_small.py](../../../scripts/hybrid_small.py) | writes the file of a small model |
| [hybrid_compare.py](../../../scripts/hybrid_compare.py), [hybrid_records.py](../../../scripts/hybrid_records.py) | named bounds, comparison, records |
| [fixtures/hybrid](../../../fixtures/hybrid/README.md) | settings of two small models, bounds, shapes, four records |
| [docs/HYBRID.md](../../../docs/HYBRID.md) | the graph, the rules, the bounds, the limits |
| [hybrid.feature](../../../scripts/tests/hybrid.feature), [its tests](../../../scripts/tests/test_hybrid_reference.py) | six scenarios that judge the reference itself |

## Decisions

- **Scenarios of the reference stay out of the product registry.** No Rust test can
  carry them. They live in `scripts/tests`, each with one `bdd_` function, and were
  written as planned before the scripts.
- **Two writings, then a real program.** The second writing shares the reading of the
  file with the first, so both small files were also given to PrismML llama.cpp
  `b12397`. With its two 16-bit roundings reproduced, the reference gives its
  log-probabilities to about one millionth; the figures are in the
  [hybrid page](../../../docs/HYBRID.md#checked-against-the-real-program). That program is
  a witness only: nothing of it is linked, copied or run by this repository.
- **One record per activation rule.** `float` and `int8/32` do not give the same
  states. A comparison across rules is refused.
- **The `int8/32` rule keeps the exact step of a group**, as the lab kernels do. The
  witness keeps it as a binary16: its outputs are close, not equal.
- **Bounds in one table**, [tolerances.tsv](../../../fixtures/hybrid/tolerances.tsv), read
  by the scripts and shown by the page; a test refuses a bound written elsewhere.
- **No NumPy.** The reference stays in plain Python, as the other oracles: a record is
  rebuilt in about seven seconds.

## Deviations and open points

- The reference came before the failing Rust tests that the pointer of the active run
  names as the next action. They are the next step.
- **Near ties under `int8`.** A 32-bit path can round the other way a value that sits
  within its own noise of a half step; one such rounding moved the log-probabilities of
  the witness by 0.026. The bound `states` alone cannot judge an `int8` path: the rule
  for near ties is to be decided with the first 32-bit path.
- The lab kernels fix the head of 256 values and the state of 128 of the real files and
  round by dispatches of 512 values. The small models need kernels that read these
  sizes from the file and work by blocks of 128.

## Commands

```sh
python3 scripts/hybrid_records.py --check fixtures/hybrid
python3 scripts/tests/test_hybrid_reference.py
python3 scripts/check_bdd.py && python3 scripts/check_icm.py && python3 scripts/check_layout.py
```
