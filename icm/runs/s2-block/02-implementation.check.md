pass

Review, 2026-12-26, on Linux x86-64, on the commit that adds this record.

- Each row of the scope's acceptance table has a scenario and one Rust test of the same
  name: B01 to B06. B07 is one scenario more, with its reason in the
  [deviations](02-implementation.md#deviations-from-the-scope). `python3 scripts/check_bdd.py`: 68 mapped Rust tests, 12 future
  scenarios, 80 total.
- The new code has no `unsafe`, no allocation and no dependency, and the core stays
  `no_std`. The reader, the operators, the positions, the attention, the memory plan and
  the configuration are untouched; of the weights, a block gains the configuration that
  it was read with. The kernel `Error` gains no variant. The product of a 1-bit table
  changes how it adds, as the scope decided, and nothing of what it refuses.
- `python3 scripts/check_layout.py`: 131 code files within 200 lines. The longest new
  code file is `model_block.py`, 191 lines, and the longest in Rust is `block/advance.rs`,
  83; `q1.rs` is 178 lines long with its unit test, and `model_weights.py` 197. The test
  files are longer, as the rule allows.
- The Python scripts import nothing from the crate and read none of its output. The
  script of the block builds the file of the small model through the reading and the
  limit of the script of the weights; the Rust tests build the same file from the
  record. The reference script computes nothing: it copies values of three files that
  it holds to their lengths and SHA-256.
- A claim of a scenario or of the page is asserted by a test, not only implied. Those
  that were not are listed in [what was found while writing](02-implementation.md#found-while-writing): two were removed, the
  others have their assertion. What is a measure and not a claim is written as one
  measure: the times, and the 12 tokens through the 28 blocks of the pinned file.
- Each part of each compound control has a refusal of its own, and the
  [deliberate faults](02-implementation.md#found-by-the-deliberate-faults) remove each alone. Eleven faults that should have been seen
  passed a first run: two in the reference script, seven in the script of the block,
  two in the crate. Each has its case or its line of the record now, and what they
  showed is recorded, with a fault of my own handling of a series.
- A cost given as the reason of a choice was measured first: the check on fractions,
  before a check on whole numbers was written.
- The [deviations](02-implementation.md#deviations-from-the-scope) are recorded. None removes a check. Two are the owner's to judge:
  a file of another repository fetched by the workflow of the real model, and a record
  that derives from a repository under the MIT licence while this project has no
  licence yet.
- `python3 scripts/check_icm.py` and `git diff --check` pass.

Amended with the validation record, 2026-12-26: the record now links to it, names the
`mod.rs` of the new folder, and says what the second series of faults in the script
found, one fault that passed and the case that holds it (`0fd4d2d`). That makes twelve
faults that should have been seen and passed a first run, each with its case now. The
other points above stand: `check_bdd.py`, `check_layout.py`, `check_icm.py` and
`git diff --check` pass on the commit that adds this paragraph.

This gate covers structure and review. Compiler, test and platform results belong to
stage 03.

Review of pull request 24 (#24), 2026-12-26, on the commit that adds this paragraph, on
top of `5151e47`.

- Each of the four remarks was reproduced on `5a82d14` before a change, and has a test
  that fails without its correction or, for the sum of the review, when one way to add
  is written as the other.
- The fixes of the review are applied as written: the two paths, the sum. What is of
  the same kind is in a commit of its own, `39fd040`.
- The core stays `no_std`, without dependency and without `unsafe`: no file of the crate
  changes outside its tests. `model_block.py` is 198 lines long.
- What was seen and not done is named for the owner in the [record](02-implementation.md#review-of-pull-request-24): 18 modules
  imported in chain that the lists of the workflow do not hold.
