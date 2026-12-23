fail: G01 has not run on native ARM64 nor in CI; the branch is not published yet

Validation attempt, 2026-12-23, working tree on `cf3328f`, Linux x86-64.

Passed locally, as the [validation record](03-validation.md) lists: registry,
oracle and layout checks; workspace tests with Rust 1.95.0 and 1.81.0; Clippy;
release build and benchmark smoke; WASM32 compilation and the WASM32 test run
under Node.js; the reference manifest reproduced by the reference reader; and
`bdd_g01` on the pinned file, with its refusal when the file is not supplied.

Missing for a pass: the scope requires G01 on x86-64 **and** native ARM64 and
a manifest reproduced in CI. Neither the "Real model import" workflow nor the
usual CI has run for this branch.

To repair: publish `feature/tg-002-pinned-model`, open its pull request,
read the runs, add their links to the validation record, then write this gate
again from the evidence.
