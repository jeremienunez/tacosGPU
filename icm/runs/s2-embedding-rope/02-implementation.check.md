pass

Review, 2026-12-24, on Linux x86-64, on the commit that adds this record.

- Each row of the scope's acceptance table has a scenario and one Rust test of the same
  name: P01 to P07. `python3 scripts/check_bdd.py`: 46 mapped Rust tests, 12 future
  scenarios, 58 total.
- The new code has no `unsafe`, no allocation and no dependency, and the core stays
  `no_std`. The 1-bit products, the reader and the memory accounting are untouched. The
  kernel `Error` gains one variant, `InvalidFrequency`. `exp_f32` is split in two
  functions with the same operations; the 137 lines of the first slice's fixture are
  found again by the Rust tests and by its oracle.
- `python3 scripts/check_layout.py`: 100 code files within 200 lines. The longest new
  code file is `position_exact_rotary.py`, 192 lines, and the longest in Rust is
  `positions/plan.rs`, 83; the two test files are longer, as the rule allows.
- The Python oracle imports nothing from the crate and reads none of its output. Its
  files and the Rust code were written from the [positions page](../../../docs/POSITIONS.md); the
  first Rust run found every word of the fixture without a change on either side.
- A claim of a scenario or of the page is asserted by a test, not only implied: the
  counts of lines and values, the eight floats closest to a quarter turn and the search
  that finds them, the three kinds of pairs of the pinned model, the magnitude and the
  zero at position 0, the position rounded first, each refusal with the bad value
  placed late and the values left as they were.
- What the page fixes exactly is required exactly by the oracle's checks, each tried on
  a wrong value in [its test](../../../scripts/tests/test_position_oracle.py). Where the page states a
  distance, the checks require the word as well on the values that they compare: the
  nearest float, or the three steps of the magnitude on fractions. Three logarithms
  that are not the nearest float are listed by name.
- The [defects found after the scenarios passed](02-implementation.md#found-while-writing-the-records),
  what the [deliberate faults](02-implementation.md#found-by-the-deliberate-faults) showed, what the
  [faults in the second writing](02-implementation.md#found-by-faults-in-the-second-writing) showed and
  the [deviations](02-implementation.md#deviations-from-the-scope) are recorded. No deviation removes a check.
- `python3 scripts/check_icm.py` and `git diff --check` pass.

This gate covers structure and review. Compiler, test and platform results belong to
stage 03.
