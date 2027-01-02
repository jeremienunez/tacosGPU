# The hosted checks, one script each

Each step of [ci.yml](../.github/workflows/ci.yml) calls one of these scripts. Each runs from
any folder and stops at its first failure, [rust-lints.sh](rust-lints.sh) excepted. None fetches
or computes a real model. The YAML keeps what installs Rust and what sends a file.

| Script | Job | What it checks | What it needs at home |
| --- | --- | --- | --- |
| [repository-rules.sh](repository-rules.sh) | `test` | Scenarios, records, layout, literals, dependencies, license, README, workflows, conjectures | Python 3, Cargo, Git |
| [python-references.sh](python-references.sh) | `test` | The Python oracles and records, and their tests | Python 3 |
| [engine-tests.sh](engine-tests.sh) | `test` | Tests, release build and short benches of the engine | Rust |
| [rust-lints.sh](rust-lints.sh) | `lint` | rustfmt and Clippy, all of them, then fails if one did | rustfmt, Clippy |
| [oldest-rust.sh](oldest-rust.sh) | `minimum-rust` | The tests with the oldest Rust that the workspace declares | that toolchain |
| [card-plan.sh](card-plan.sh) | `gpu-plan` | What a graphics card is asked, without a card | targets `wasm32-unknown-unknown` and `wasm32-wasip1`, Node |
| [native-card.sh](native-card.sh) | `native-gpu` | The program of a graphics card, outside the workspace | network for its crates, rustup |
| [web-module.sh](web-module.sh) | `wasm-check` | The web module: build, tests, limits, sizes, README banners | target `wasm32-unknown-unknown`, Node |
| [research.sh](research.sh) | `wasm-check` | The tests of `research/` | Node, rustc, that target |
| [web-types/check.sh](web-types/check.sh) | `wasm-check` | The types that the web modules declare | Node, npm |
| [offline-page.sh](offline-page.sh) | `wasm-check` | The page in one file; run `web-module.sh` first | Node, npm |
| [wasm-tests.sh](wasm-tests.sh) | `wasm-test` | The tests as WASM programs under Node | target `wasm32-wasip1`, Node |
| [home-page.sh](home-page.sh) | [site.yml](../.github/workflows/site.yml), [pages.yml](../.github/workflows/pages.yml) | The home page, built and tested | target `wasm32-unknown-unknown`, Node, npm |

```sh
ci/repository-rules.sh
```

The first two give their commands to [side-by-side.sh](side-by-side.sh), which runs them together, one for each
processor. `CHECKS_AT_ONCE=4` asks for fewer. None of these commands may need what another one leaves.

The hosted jobs `test`, `lint`, `minimum-rust` and the others set `CARGO_PROFILE_TEST_OPT_LEVEL=1`:
set it too to build the tests as they do.
