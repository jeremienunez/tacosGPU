pass

Review, 2026-12-26, on Linux x86-64, on the commit that adds this record.

- Each row of the scope's acceptance table has a scenario and one Rust test of the same
  name: V01 to V04. `python3 scripts/check_bdd.py`: 61 mapped Rust tests, 12 future
  scenarios, 73 total.
- The new code has no `unsafe`, no allocation and no dependency, and the core stays
  `no_std`. The reader, the operators, the positions, the attention, the memory plan and
  the configuration are untouched. `ModelRefusal` gains two variants and loses none; the
  kernel `Error` gains none. The 1-bit view gains one function, visible inside the crate
  only, and a unit test.
- `python3 scripts/check_layout.py`: 121 code files within 200 lines. The longest new
  code file is `model_weights.py`, 181 lines, and the longest in Rust is
  `model/block_weights.rs`, 102; `q1.rs` is 166 lines long with its unit test. The test
  files are longer, as the rule allows.
- The Python script imports nothing from the crate and reads none of its output. It
  builds the file of the small model itself and reads it back with the reader of the
  first slice of the reader. The Rust tests build the same file from the record: both
  must agree on its length and on a fingerprint of all its bytes.
- A claim of a scenario or of the page is asserted by a test, not only implied: the 24
  views with their sizes and fingerprints, and that no two are equal; the blocks given
  and not given; the configuration kept; a block that outlives the directory and its
  index; the opposite order of the file; the lookup and the 9 normalizations, word for
  word, and how many values each normalizes; each payload cut by one byte, and whole at
  the exact end; the order of the table and not of the file; each scale and each gain
  that is no number, in the last place and in the first; a cut before any value; the
  finite extremes given back; a row of another length left as it was; on the real file,
  the counts, the bytes, every checksum, and the directory alone.
- Each part of each compound control has a refusal of its own, in the crate and in the
  script, and the [deliberate faults](02-implementation.md#found-by-the-deliberate-faults) remove each alone. A control that no file could
  reach was removed, and another was given a test of its own.
- What was found [while writing](02-implementation.md#found-while-writing), including a fault of my own test and a figure that
  I computed wrong, and the [deviations](02-implementation.md#deviations-from-the-scope), are recorded. No deviation removes a check.
- A cost given as the reason of a choice was measured first: the second walk of the
  scales, and the slow check of the script.
- `python3 scripts/check_icm.py` and `git diff --check` pass.

Review of pull request 22 (#22), 2026-12-26, on the commit that adds this paragraph.

- The correction is the one that the review writes: the constant, the sum of the
  products of the sizes and the `require` with its words, in `lines()`, before anything
  of the file is asked for. It has its commit; the regression tests come before it,
  alone.
- What is of the same kind and not in the review has a commit of its own that can be
  refused apart: a model far larger than the pinned one.
- Nothing of the crate changes, and no scenario, workflow or fixture. The record of the
  small model is the committed one.
- `python3 scripts/check_layout.py`: 121 code files within 200 lines. `model_weights.py`
  is 191 lines long.
- A claim of the page is asserted by the test, not only implied: the counts of values
  of the small model and of the pinned one; the refusal and its words; that nothing of
  the file is started and no record written; a model of exactly 2,000,000 values
  recorded. The times and the memory are given as one measure and are not asserted.
- Each part of the control has a refusal of its own, and the [deliberate faults](03-validation.md#review-of-pull-request-22-e351646-to-7c4ee4b)
  remove each alone. The first one showed a fault of my test, which is recorded with
  its correction in the [section of the review](02-implementation.md#review-of-pull-request-22).
- What the ceiling does not promise, and what was tried by hand and not kept as a case,
  is in that section.
- `python3 scripts/check_icm.py` and `git diff --check` pass.

Review of pull request 23 (#23), 2026-12-26, on the commit that adds this paragraph.

- The case of `--check` for the pinned model is the one that the review writes, in a
  commit of its own. What is of the same kind has its own commit too: the check against
  a manifest far too long.
- The sentence about the most tokens says for which embedding width it holds, in the
  changelog, in the implementation record and in the test. That it was wrong as I had
  written it is recorded.
- The description of pull request 23 names the commit that brought the defect and the
  review that found it, as the review asks; the changelog and the ICM name them too.
- No code of the script and nothing of the crate changes. `python3 scripts/check_icm.py`,
  `python3 scripts/check_layout.py` and `git diff --check` pass.

This gate covers structure and review. Compiler, test and platform results belong to
stage 03.
