pass

Implementation review, 2026-12-27, on the working tree of `feature/tg-005-text` before
its commits of the core:

- The [implementation record](02-implementation.md) lists what changed, and each file it names exists.
- The core is still `no_std`, without dependency, `unsafe` or allocation: `lib.rs` keeps
  `#![no_std]` and `#![forbid(unsafe_code)]`, `Cargo.lock` is unchanged, and X09 counts
  the requests for memory while a conversation is written, a text joined and a text
  put back together.
- No code file is over 200 lines outside the folders of tests: `check_layout.py` passes.
  The ten files of the two new folders have 403 and 229 lines, the longest 143; the
  reference program 154; the three scripts 199, 98 and 52.
- Each scenario X01 to X10 of the feature file is one Rust test of the same name, and
  each of its 83 steps is a comment of its test, word for word: `check_bdd.py` passes
  with 96 tests mapped and 12 scenarios planned.
- No expected token was written by the engine: the two records of the conversations
  come from llama.cpp at the pinned revision, through a program that holds no layout
  of its own, and the fingerprints from the `hashlib` of Python.
- The text of the chat template of the publisher is in no file of the repository: the
  crate holds its 32 bytes of SHA-256, the script its size and the same SHA-256.
- Where the code is not what the scope listed, the record says so under "Against the
  scope": one refusal passed on under another name, two refusals more, one branch
  removed because no record could tell it, and scenarios that hold more.

This gate says that the implementation is ready to be validated. It asserts no test
result: those are in the validation record.
