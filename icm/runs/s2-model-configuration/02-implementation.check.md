pass

Review, 2026-12-25, on Linux x86-64, on the commit that adds this record.

- Each row of the scope's acceptance table has a scenario and one Rust test of the same
  name: R01 to R05. `python3 scripts/check_bdd.py`: 57 mapped Rust tests, 12 future
  scenarios, 69 total.
- The new code has no `unsafe`, no allocation and no dependency, and the core stays
  `no_std`. The reader, the operators, the positions and the attention are untouched.
  In the memory accounting, `ModelShape::read` is cut in two steps that return and
  refuse what it did; `ModelRefusal` gains five variants and loses none; the kernel
  `Error` gains none.
- `python3 scripts/check_layout.py`: 115 code files within 200 lines. The longest new
  code file is `model_configuration.py`, 157 lines, and the longest in Rust is
  `model/keys.rs`, 101; the test files are longer, as the rule allows.
- The Python script imports nothing from the crate and reads none of its output. Its
  table of tensors and the one of the crate were each written from the pinned source of
  the reference runtime; the small model, with a different size in each place, is what
  compares them.
- A claim of a scenario or of the page is asserted by a test, not only implied: the
  figures and the words of both models; the counts of keys, sorts, tensors and lines;
  each key absent, of another type, zero; each bound of the epsilon, the base and the
  factor on both sides; each refusal alone and each pair of faults in the stated order;
  each sort of tensor absent, stored otherwise, with each dimension wrong alone, in the
  first and in the last block; the seven sizes that the keys give to the tensors; the
  walk that stops at the first absent tensor; the place of an unread key or tensor in
  the file; what does not change a configuration.
- Each part of each compound control has a refusal of its own, in the crate and in the
  script, and the [deliberate faults](02-implementation.md#found-by-the-deliberate-faults) remove each alone. Where a part was implied
  by a later one it was removed, or kept and shown to change nothing.
- What was found [while writing](02-implementation.md#found-while-writing), including my own wrong assertions, and the
  [deviations](02-implementation.md#deviations-from-the-scope), are recorded. No deviation removes a check.
- `python3 scripts/check_icm.py` and `git diff --check` pass.

This gate covers structure and review. Compiler, test and platform results belong to
stage 03.

Review of pull request 20, 2026-12-25, on the commit that adds this paragraph.

- The four corrections are the ones that the review writes: the lines of the census
  with their import, the list of tokens in four fields with its checksum and its 8
  bytes for each text, and the refusal of a tensor line that gives its type, its size
  or its dimensions again. Each has its commit; the regression tests come before them,
  alone.
- The two optional remarks are done, each in its commit: the search for an unread key
  through the index of the reader, after two cases of R03 that hold its result, and a
  limit of 256 values in a head for the script.
- What is of the same kind and not in the review has commits of its own that can be
  refused apart: a field after the sixth given twice, the header line of a manifest,
  the rule of the rows shown by the reader in R04.
- The source of the crate changes for the search alone: `first_pair_where` in the
  lookups of the reader, visible inside the crate, and its use in the keys. No
  `unsafe`, no allocation, no dependency; the core stays `no_std`; no check is added to
  or removed from the engine.
- `python3 scripts/check_layout.py`: 115 code files within 200 lines. `model_memory.py`
  is 199 lines long, `model_configuration.py` 175 and `model_census.py` 84.
- A claim of the page is asserted by a test, not only implied: each row of the table of
  what a manifest states; the 216 models accepted and refused; the edges of each new
  control, on both sides; the head at the limit and the first one past it; the place of
  an unread key when the order of the file is not the order of the names; the reader's
  refusal of a row off a multiple of 128.
- Each part of each new control has a refusal of its own, and the
  [deliberate faults](03-validation.md#review-of-pull-request-20-088e448-to-1647433) remove each alone.
- A fault of my own tests and a wrong reason of mine, what was not seen and why, and
  what was looked for and left are recorded in the [section of the review](02-implementation.md#review-of-pull-request-20).
- `python3 scripts/check_icm.py` and `git diff --check` pass.

Review of pull request 21 (#21), 2026-12-25, on the commit that adds this paragraph.

- The correction is the one that the review writes: `lines()` reads the manifest once
  and gives its lines to `read_manifest(path, *, lines=None)`, then to `header_counts`.
  The regression test comes before it, alone.
- What is of the same kind and not in the review has a commit of its own: the case of an
  empty file, which holds `lines is None`.
- `python3 scripts/check_layout.py`: 115 code files within 200 lines. `model_memory.py`
  is 199 lines long, `model_configuration.py` 177 and `model_census.py` 84.
- The sentence that the page gains is asserted by the test: one opening, and the answer
  that the first version gets alone.
- No Rust file, fixture or workflow changes. The memory script reads its manifest as
  before.
- What was looked for and left is recorded in the [section of the review](02-implementation.md#review-of-pull-request-21).
- `python3 scripts/check_icm.py` and `git diff --check` pass.
