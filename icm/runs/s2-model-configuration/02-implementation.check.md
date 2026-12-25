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
