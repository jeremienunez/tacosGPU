pass

Review, 2026-12-24, on Linux x86-64, on `2d46548` with this record.

- Each row of the scope's acceptance table has a scenario and one Rust test of the same
  name: O01 to O07. `python3 scripts/check_bdd.py`: 39 mapped Rust tests, 12 future
  scenarios, 51 total.
- The new code has no `unsafe`, no allocation and no dependency, and the core stays
  `no_std`. The 1-bit products, the reader and the memory accounting are untouched. The
  kernel `Error` gains one variant, `InvalidEpsilon`, after the existing ones.
- `python3 scripts/check_layout.py`: 83 code files within 200 lines. The longest new
  code file is `operator_oracle.py`, 166 lines; the two test files are longer, as the
  rule allows.
- The Python oracle imports nothing from the crate and reads none of its output. Its
  five files and the Rust code were written from the [operators page](../../../docs/OPERATORS.md);
  the first Rust run found every word of the fixture without a change on either side.
- A claim of a scenario is asserted by its test, not only implied: the counts of lines
  and values, the zero at -88.73 and under, the sum of each row of probabilities, the
  32-bit squares and mean, each refusal and the values left as they were.
- The two [deviations](02-implementation.md) are recorded. Neither removes a check: both
  add expected results.
- `python3 scripts/check_icm.py` and `git diff --check` pass.

This gate covers structure and review. Compiler, test and platform results belong to
stage 03.
