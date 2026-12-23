pass

Review, 2026-12-23, on Linux x86-64 with the change staged on `68308ca`.

- `python3 scripts/check_bdd.py`: 26 mapped Rust tests, 13 future scenarios,
  39 total. `git diff --cached --check`: clean.
- Each row of the scope's expected-tests table has a scenario: G03 (Q1_0 by
  name), G04 (typed F32 and F16), G02 (truncation, excessive fields, overflow),
  G06 (limits), G07 (UTF-8, duplicates, rank, alignment), G08 (ranges and
  unknown types), G09 (header and metadata types), G10 (directory-only read).
- The module has no `unsafe`, no allocation and no dependency. The core stays
  `no_std`. The kernel `Error` and the existing 17 tests are untouched.
- 28 single-point alterations of the reader were applied one at a time (checks
  removed, constants shifted, rows and columns swapped). The first pass caught
  27. The last one changed only which error a rank-0 entry with an unknown type
  receives; a case added to G07 now catches it.
- The three [deviations](02-implementation.md) are recorded and none widens the
  accepted format.

This gate covers structure and review. Compiler, test and platform results
belong to stage 03.
