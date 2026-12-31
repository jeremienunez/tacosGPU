fail: the hosted runners have not run the web module slice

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

The branch `feature/tg-013-web-context` is local by the owner's word: its hosted runners have
not run. This gate stays failed until the branch is pushed and its workflow passes.
