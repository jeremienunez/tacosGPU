pass

Every check that could run on the desk computer passed, and each is in the
[record](03-validation.md): the check, the 18 tests of CJ01 to CJ06 under three versions of
Python, the four test files of the study, 19 planted faults, three trials on the real files, the
oracles, the 199 Rust tests and the release build.

What this gate waited for ran after the merge of pull request 72: both hosted runners, the WASM32
check and the WASI tests passed at `495a934`. The lint, which an older clippy refuses on the desk
computer on a line of `main`, passes there too.
