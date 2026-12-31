fail: the correction of the web module slice is not merged into its feature branch

First slice, the command line. Every check that could run on the desk computer passed, and each
is in the [record](03-validation.md): the Rust tests, the linter, the 49 Python steps of the
hosted workflow, the web modules, and the five scenarios of the acceptance, each seen failing
on the baseline first.

L19 is outside this gate: it stays `@planned`, for a GPU path. A context past 2,048 positions
is accepted, planned and refused for its memory as the scenarios say, but no generation there
was compared with the reference.

The acceptance of the scope asks for the hosted runners and an ARM64 build. Both ran on pull
request 72, at `4c3b73c`: its 22 checks passed, `test (ubuntu-24.04-arm)` among them, and the
owner merged it at `495a934` on 2026-12-31. The first slice is validated.

Second slice, the web module, 2026-12-31. Every check that could run on the desk computer
passed, in Chrome and on its graphics card included, and each is in the
[record](03-validation.md#the-web-module). Its scenarios were seen failing first. A fault of
the slice on WebGPU was found by a trial of the bench, reproduced by a test, then corrected.

The branch `feature/tg-013-web-context` was pushed on the owner's word, and pull request 73
passed its 17 hosted checks at `4826abd`. The owner then refused the two defaults of that
code. [The correction](03-validation.md#the-correction-of-pull-request-73) passed every check
that could run on the desk computer, in Chrome and on its graphics card included, and pull
request 74 passed its 17 hosted checks at `d86efb3`. This gate stays failed until the owner
has merged the correction into `feature/tg-013-web-context` and the validations of pull
request 73 have run again on the result.
