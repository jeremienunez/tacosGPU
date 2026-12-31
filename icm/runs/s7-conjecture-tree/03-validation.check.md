fail: the hosted runners and the Rust part of the required baseline have not run

Every check that could run here passed, and each is in the [record](03-validation.md): the check, the
18 tests of CJ01 to CJ06 under three versions of Python, the four test files of the study,
19 planted faults, three trials on the real files.

The acceptance of the scope asks for both hosted runners, and the stage asks for the Rust
baseline. Neither ran: the branch is local by the owner's word, and a bench campaign held
the desk computer. This gate stays failed until the branch is rebased and pushed, and its
workflow passes.
