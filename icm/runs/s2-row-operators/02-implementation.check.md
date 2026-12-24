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

Review follow-up, 2026-12-24, branch `correction/tg-004-row-operators/pr-14` at `f0b811b`:
the three corrections of the owner's review of pull request 14 are in the
[implementation record](02-implementation.md#review-follow-up), each with its commit.

- The tests of `6ba2a6f` precede the corrections `3de6848` and `f0b811b`, and were pushed
  alone. They are unchanged since.
- `git diff 127f3fd f0b811b -- crates/tacosgpu-core/src` is empty: no `unsafe`, no
  allocation and no dependency added; the core stays `no_std`.
- `python3 scripts/check_layout.py`: 84 code files within 200 lines. The exact checks
  are 183 lines and the new `operator_fractions.py` 55.
- Each new sentence of O03, O04 and O07 is asserted by its test: the zero, the
  16,777,215 steps, the words of the first row left as they were.
- One decision is left to the owner and not taken: the operators keep the order of the
  reference runtime's scalar code, so the loss is stated and checked, not removed.
- `python3 scripts/check_bdd.py`, `python3 scripts/check_icm.py` and `git diff --check` pass.

Second review, 2026-12-24, same branch at `318f536`: the two corrections of the owner's
review of pull request 15 are in the [implementation record](02-implementation.md#second-review-on-pull-request-15),
applied as written in `59fde40`. The tests of `5daa974` precede them and were pushed
alone; one of their assertions was wrong and its correction is recorded. Two checks of
the same kind are in a commit of their own, `318f536`. `operator_exact.py` is 192 lines.
Neither the crate's source nor the fixture changed. `python3 scripts/check_layout.py`,
`python3 scripts/check_icm.py` and `git diff --check` pass.
