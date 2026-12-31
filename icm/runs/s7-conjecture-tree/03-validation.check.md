fail: the hosted runners and the two WASM commands of the required baseline have not run

Every check that could run here passed but one, and each is in the [record](03-validation.md): the check, the
18 tests of CJ01 to CJ06 under three versions of Python, the four test files of the study,
19 planted faults, three trials on the real files, the oracles, the 199 Rust tests and the
release build.

The lint of the workflow fails on this computer, under an older clippy, on a line of `main`
that this branch does not touch. The hosted lint passed on `main` with the same Rust files.

The acceptance of the scope asks for both hosted runners, and the stage asks for the WASM32
check and the WASI tests. Neither ran: the branch is local by the owner's word, and the desk
computer has no WASM target. This gate stays failed until the branch reaches the hosted
runners and its workflow passes.
