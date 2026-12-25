pass

Review, 2026-12-25, on Linux x86-64, on the commit that adds this record.

- Each row of the scope's acceptance table has a scenario and one Rust test of the same
  name: C01 to C06. `python3 scripts/check_bdd.py`: 52 mapped Rust tests, 12 future
  scenarios, 64 total.
- The new code has no `unsafe`, no allocation and no dependency, and the core stays
  `no_std`. The 1-bit products, the reader, the memory accounting, the operators and
  the positions are untouched, but for one helper of the operators that becomes visible
  inside the crate. The kernel `Error` gains no variant. The 137 and 268 lines of the two
  earlier fixtures are found again by the Rust tests and by their oracles.
- `python3 scripts/check_layout.py`: 108 code files within 200 lines. The longest new
  code file is `attention_exact.py`, 183 lines, and the longest in Rust is
  `attention/shares.rs`, 86; the two test files are longer, as the rule allows.
- The Python oracle imports nothing from the crate and reads none of its output. Its
  files and the Rust code were written from the [attention page](../../../docs/ATTENTION.md); the
  first Rust run found every word of the fixture without a change on either side.
- A claim of a scenario or of the page is asserted by a test, not only implied: the
  counts of lines, shares and values; the scales that are exact; the heads of 6 and 7
  values, by the word of the root of the inverse beside them; the size rounded first;
  the products that each case of the order of the additions adds; the 64-bit tie of the
  inverse rounded twice; the shares within 2^-22 of 1; the heads that share and those
  that do not; the mask of the reference; each refusal alone, with the bad value placed
  late and the rows left as they were.
- What the page fixes exactly is required exactly by the oracle's checks, each tried on
  a wrong value in [its test](../../../scripts/tests/test_attention_oracle.py). Where a control was
  implied by a later one it was removed, and the test aims wrong values at the one
  that remains.
- What was found [while writing](02-implementation.md#found-while-writing), by the
  [deliberate faults](02-implementation.md#found-by-the-deliberate-faults), by the
  [faults in the second writing](02-implementation.md#found-by-faults-in-the-second-writing) and by the
  [edge inputs](02-implementation.md#found-by-edge-inputs), and the
  [deviations](02-implementation.md#deviations-from-the-scope), are recorded. No deviation removes a check.
- `python3 scripts/check_icm.py` and `git diff --check` pass.

This gate covers structure and review. Compiler, test and platform results belong to
stage 03.

Review of pull request 18, 2026-12-25, on the commit that adds this paragraph.

- The three corrections are the ones that the review writes: the additions of the test
  of the mask, the three lines of the rounding with their import, and the paragraph of
  the page. Each has its commit; the regression tests come before them, alone.
- What the corrections claim is asserted by a test, not only implied: the word of the
  case of the review under the mask, with the `sum()` of the Python that runs the test
  and under `math.fsum`; the scale of the head of the review; each part of the
  rounding, with the heads where two roundings give another word; the NaN of a hidden
  score of plus infinity and the zero of a finite one; the same scales from the crate
  on 64-bit machines.
- The source of the crate is unchanged, and so is the fixture, 54 lines: no `unsafe`,
  no allocation and no dependency is added. `attention_mirror.py` is 100 lines.
- `python3 scripts/check_bdd.py`: 52 mapped Rust tests, 12 future scenarios, 64 total.
  `python3 scripts/check_layout.py`: 108 code files within 200 lines.
  `python3 scripts/check_icm.py` and `git diff --check` pass.
- What was [looked for and left](02-implementation.md#review-of-pull-request-18) is recorded, with the
  choice that is the owner's.
