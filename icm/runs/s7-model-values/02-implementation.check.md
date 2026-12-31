pass

Implementation review, 2026-12-31, at `a3f8c8e`. The constant of 2,048 is gone from the
command of the 1.7B: `python3 scripts/tests/test_literals.py` looks for it in the watched
files and plants it back to see the check fail. The list of admitted files, their sizes and
their SHA-256 are untouched: `git diff eee60f7 a3f8c8e -- crates/tacosgpu-cli/src/admitted.rs`
is empty. No option is removed or renamed: the tests of the baseline pass unchanged but L01
and L09, whose changed expectation is a [deviation](02-implementation.md#deviations).

The tree of the commit of the tests, `fb05cfe`, was built apart and its tests seen failing
before the code was committed.

This gate says that the change is the one of the scope. What ran, on which files and with
which results is the [validation](03-validation.md).
