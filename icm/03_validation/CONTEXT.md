# 03 — Validation

## Inputs
- Active run's 01/02 outputs and passing gates.
- [BDD matrix](../../docs/BDD.md), [CI](../../.github/workflows/ci.yml), scoped acceptance.
- Exact tested revision, runner information and raw results or CI links.

## Process
Run registry, oracle and Rust tests; release build and target checks as relevant.
Exercise adversarial cases and differential fixtures. For model/device criteria,
use the pinned model and actual devices. Compare identical workloads and quality;
report token throughput only for generation, energy only when measured.
Missing tools or devices are not a successful check.

When a recorded measurement changes or arrives, run
`python3 research/conjectures/falsify.py`: the [tree of conjectures](../../research/conjectures/README.md) computes
its verdicts again from the record. A refuted claim that the project keeps is set
aside there with its lesson and the conjecture that replaces it; the check below
refuses a refuted root.

## Outputs
`runs/<run-id>/03-validation.md`: commands, exit results, environment,
test IDs, evidence links, deviations and limitations, and the lines of
`research/conjectures/verdicts.csv` that moved.

## Check
Required baseline:
```sh
python3 scripts/check_bdd.py
python3 scripts/check_oracle.py
python3 scripts/check_icm.py
python3 scripts/check_layout.py
python3 scripts/check_dependencies.py
python3 scripts/check_conjectures.py
cargo test --workspace --locked --offline
cargo build --workspace --release --locked --offline
cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown
CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-incremental-marking $PWD/scripts/wasi_runner.mjs" \
  cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1
```
For core changes, confirm x86-64 and native ARM64 tests using actual runners,
and the WASM32 test run, which covers a 32-bit `usize`.
Apply all scope-specific gates. Write `03-validation.check.md` with pass only
if required checks and slice acceptance actually pass. Broader explicitly
excluded requirements stay planned; missing required checks produce fail.
