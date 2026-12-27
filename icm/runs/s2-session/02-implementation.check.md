pass

Implementation review, 2026-12-26, on the working tree of `feature/tg-005-session`
before its commits:

- The [implementation record](02-implementation.md) lists what changed, and each file it names exists.
- The core is still `no_std`, without dependency, `unsafe` or allocation: `lib.rs` keeps
  `#![no_std]` and `#![forbid(unsafe_code)]`, `Cargo.lock` is unchanged, and S07 counts
  the requests for memory while a text goes through the blocks.
- No code file is over 200 lines outside the folders of tests: `check_layout.py` passes.
  The three files of the new folder have 24, 115 and 64 lines; the two scripts 158 and
  127.
- Each scenario S02 to S08 of the feature file is one Rust test of the same name, and
  each step of the feature file is a comment of its test, word for word:
  `check_bdd.py` passes with 86 tests mapped and 12 scenarios planned.
- No expected value of S02 to S07 was written by the engine: the record comes from the
  Python second writing of a block, each step through its exact check. The expected
  values of S08 are those of another engine.
- Where the tests are not what the scope listed, the record says so under "Against the
  scope": each addition is one more thing held, none is a thing dropped.

This gate says that the implementation is ready to be validated. It asserts no test
result: those are in the validation record.
