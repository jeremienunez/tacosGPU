# The plan of a model, checked against its reference

Run on 2027-01-01 at `00f6b95`, which brings `main` into the branch. The last commit that changes
the crate is `230d180`. The workspace was tested on a remote Linux x86-64 machine, the rest on the
desk computer: Linux x86-64, Rust 1.100.1 and Node 24.15.0. This slice counts: no browser ran it,
and no speed is recorded.

| Check | Result |
| :--- | :--- |
| `cargo test --workspace --locked --offline`, Rust 1.100.1 and 1.81.0 | 263 pass with each, 38 are ignored: they need a model file |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo build --workspace --release --locked --offline` | pass |
| the core in 32-bit WebAssembly: `cargo check`, then its tests under Node, with each of its two tables of characters | 166 pass, 14 are ignored: they need a model file |
| the tests of this crate in 32-bit WebAssembly under Node | 31 pass, 4 are ignored |
| the record of the plans, compared by [its command](../../../docs/WEBGPU.md#where-the-expected-values-come-from) | up to date |
| `scripts/tests/test_gpu_plan.py`: the totals, the plan that the 1.7B had, the zones, the shaders, the bindings | pass |
| `check_bdd.py`, `check_oracle.py`, `check_icm.py`, `check_layout.py`, `check_literals.py`, `check_conjectures.py` | pass |
| the other steps of the [hosted checks](../../../.github/workflows/ci.yml), replayed here | pass: 54 steps in Python; under Node, 49 tests of the prefill laboratory, 41 of the web module, 8 of the projection, 6 of the banners |
| 336 faults planted one at a time in a copy, at `230d180` | 324 fail a test, 2 stop the compiler, the 10 others are below |
| each commit of the branch alone: format, lints, tests | pass, but for two that are red on purpose: `10504a1` and `311d8dd` hold a test before its correction, `76fe183` and `adf7601` |

Each line of the record is compared with the plan, in both directions: for the 1.7B, the 2B, 4B,
9B and 27B files and the two small models, at 512 to 8,192 tokens and at the context that each file
declares. At 512 tokens the 1.7B keeps the 360,846,312 bytes that it had.

In WebAssembly, 32 bits cannot address the 27B file, nor an invented table of 2^30 rows: the reader
of the file refuses them before any plan. Four tests read the shaders on the disk, which WASI does
not give, and are ignored there by name.

## On a card

Nothing in the repository drives a card yet. A program kept outside it, with the code of the next
slice, ran the thirteen shaders on the NVIDIA card of the desk computer, an RTX 5070 Ti Laptop.
They are those of `43f0620`, the last commit that changes one.

| The two small hybrid models | Against their [record](../../../fixtures/hybrid/README.md) |
| :--- | :--- |
| the choice after each start of the text, then the text that follows | the same tokens |
| the scores of the last token | within 1.2 × 10⁻⁷ of the largest |
| the memories of the recurrent blocks | within 3 × 10⁻⁷ of the largest |
| the whole context, at one then at sixteen tokens for each submission | the same tokens as each other |

The keys and values of such a text hold in one piece. So the three entries of the attention that
read several pieces (`score`, `share` and `mix`) did not run there.

The 1.7B was compared on a card made in software, with the weights of its real file and the code of
`2757835`. After each call of its plan, every row holds the same bits as with the shaders that the
page has today: 34 million words, none different. Five of its shaders come with the next slice.

**The real hybrid files wait.** The 2B, 4B and 9B files had run on that card before three shaders changed:
the norm, the choice of a token and the row of a token. They are to run again, and the gate of this
record stays open until then.

## Faults that no test sees

| Fault | Why it stays |
| :--- | :--- |
| the groups of the row of a token, rounded down | no effect: a table has a multiple of 128 columns, and a group takes 128 |
| the three kernels of the attention, listed in another order | nothing reads this order: each call names its own |
| a count of groups cut at 32 bits | the count that it comes from is refused before |
| the name or the setting of a size past 64 bits, in five places | out of reach: a file gives its figures on 32 bits, and its reader has counted each tensor on 64 |
| the setting of a whole context past 64 bits | it would take about two million blocks |
| a piece of keys and values that is not a whole number of stripes | **not tried**: the size of the pieces goes with W108 |

## Left open

- **W108, the keys and values that follow a text**, is planned. The plan says what one place takes
  and runs a text that is held in several pieces.
- No page and no program runs the plan. Until the next slice a page opens the 1.7B alone, at 512
  tokens, and reads the constants of [resident.rs](../../../crates/tacosgpu-web/src/resident.rs):
  they leave with the first commit of that slice.
- The refusals of the 1.7B name its buffers (`qkv`, `gateUp`, `head`), not the tensors of its file.
- **Two holes in the tests**, found by a second reading of the 1.7B, and no error in the code. A
  length may stand both in a shader and in Rust, as the 512 scores that a group of `choice`
  compares: no test here holds the two together. And no test follows the rows of a file whose
  widest row is that of a token. The next slice brings both tests.
- With `separate`, every buffer that changes is bound as written. What it costs is not measured.
- The [hosted checks](../../../.github/workflows/ci.yml) do not run the command of the record, its
  test, or the plan in WebAssembly. All three were run here by hand. They join the workflow with
  the native program on a card, in a slice of its own.
- The command line is not touched: its recorded commands were not run again.
- The [table of the scenarios](../../../docs/BDD.md) does not show W97, W108 and W117 to W131 yet.
  It follows with the next slice.
