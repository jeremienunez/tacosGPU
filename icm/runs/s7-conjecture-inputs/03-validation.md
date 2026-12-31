# TG-017 · Regression results on Linux x86-64

On 2026-12-31, code revision `64c49b9` on top of `047d0a6` (#79 merged into #73).
Rust 1.100.1, Node 24.15.0, Python 3.14.4. No inference or hardware measurements.

## Before the fixes

On the code of `e1c01a2` (identical to `047d0a6`), the five new tests of `0d5a0e2` gave
12 assertion failures across their cases and one error from an empty maximum. Command
`python3 research/conjectures/tests/test_mutations.py`. The first partial fix omitted
the broken series but still judged the incomplete campaign. W3c was contested in all
three missing-round cases. Commit `94537e9` excludes that campaign from the medians.

## After the fixes

| Command or case | Result |
|---|---|
| `python3 -m unittest discover -s research/conjectures/tests` | 88 passed, including 13 mutation tests |
| `python3 scripts/tests/test_conjectures.py` | 19 passed |
| `python3 scripts/check_conjectures.py` and the eight Python suites of the tree in CI | Passed on Python 3.10.21, 3.11.16 and 3.12.14 as well |
| `python3 research/conjectures/falsify.py --check`, then regeneration and comparison to `047d0a6` | Both outputs byte-identical. No verdict moved. 19 refuted, 6 contested, 26 standing, 14 untested. Root contested |
| `python3 scripts/check_bdd.py`, `check_oracle.py`, `check_icm.py`, `check_layout.py`, `check_literals.py`, `git diff --check 047d0a6` | Passed |
| `cargo test --workspace --locked --offline` | 205 passed, 36 ignored |
| `cargo build --workspace --release --locked --offline` | Passed |
| `cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown` | Passed |
| `cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1` with the Node runner from the validation contract | 162 passed, 14 ignored |

The Rust checks also ran with `CARGO_PROFILE_TEST_OPT_LEVEL=1` as in CI. Ignored tests
do not count as executed. No local ARM64 test.

## Independent checks on changed copies

- Replaced one output digest with an empty string, once for each of the 54 X1 rows.
  Every case was untested. All 54 committed digests are present and well formed.
- Omitted each of 240 paired decode rows and 20 measured rows of OnePlus campaign 3,
  one at a time. Every affected W3 leaf was untested. Removing the BitGPU round 6 at
  128 tokens in the shared RTX series used to turn +19.68% into +20.02%.
- Changed the 4B near tie on row 11 to a fifth unexplained discrepancy. X3a stayed
  refuted, X3c stood and X3 became contested. The check requested a new review of X3.
- M4 without the baseline, or with a single baseline text, is untested. X3b with
  56 equal rows reports zero discrepancies and stands.
