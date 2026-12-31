pass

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
request 74 passed its 17 hosted checks at `d86efb3`.

A review of 2026-12-31 then found a fault that both had kept: asked for WebGPU by name where
JSPI is missing, the processor stood in at a context that the kernels do not hold, against
W96. [The second correction](03-validation.md#the-second-correction-of-pull-request-73)
reproduces it under Node and in Chrome, corrects it, and passed every check that could run
on the desk computer, in Chrome and on its graphics card included.

Pull request 75 passed its 17 hosted checks at `0276a07`. On the owner's word, the two
corrections were merged into `feature/tg-013-web-context` on 2026-12-31: pull request 74 as
`5f64121`, pull request 75 as `9a84033`. The tree of `9a84033` is the tree of `0276a07`,
file for file, so the checks of the desk computer hold for it. The validations of pull
request 73 ran again on the result: its 17 hosted checks passed at `9a84033`,
`test (ubuntu-24.04-arm)` among them, the publication skipped. The second slice is
validated.

Outside this gate, as the [record](03-validation.md#the-second-correction-of-pull-request-73)
says: no phone, no Firefox or Safari, no browser that ships without JSPI, and no generation
in a context past 1,024 tokens. The merge into `main` is the owner's.
