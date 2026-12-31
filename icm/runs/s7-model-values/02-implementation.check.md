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

Second slice, the web module, 2026-12-31, at `f4036af`. The constants 512 and 128, the 65,536
bytes and the 80 messages are gone from the processor path of the web crate:
`python3 scripts/tests/test_literals.py` names each constant left that holds a number and what
it is. The build writes no ceiling: `web/tests/module.mjs` reads the memory section of the
three binaries. The admitted file, its size and its SHA-256 are untouched. The tests were
committed before the code and seen failing, in three rounds; the second round exists because
the owner refused the first delivery, and the third because a trial found a fault of the
slice. Both are in the [deviations](02-implementation.md#deviations-1).

Correction of pull request 73, 2026-12-31, at `71b1066`. The two defaults that the slice had
named are gone from the web crate, and the worker exports none:
`python3 scripts/tests/test_literals.py` names what `lib.rs` still holds, the identity of the
admitted file and `PLACES`. The page and the worker refuse a missing context, and the page a
missing quota, each by the name of its setting. The tests were committed before the code and
seen failing on the code of the pull request. The reason of this fourth round is in the
[deviations](02-implementation.md#deviations-1): the owner refused the defaults.

Second correction of pull request 73, 2026-12-31, at `694a17a`. The processor stands in for a
WebGPU variant asked by name only at a context that its kernels hold: `web/worker.mjs` asks
the module that would stand in, and the three binaries answer from `admit` alone, which a
test compares on the built files. No number is written in the worker. The tests were
committed before the code and seen failing on the code of the first correction. The fault
and what hid it are in the [deviations](02-implementation.md#deviations-1).
