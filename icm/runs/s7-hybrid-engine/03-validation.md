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
| 62 more after a second reading, at the same commit: the widths of the rows, every number written in the thirteen shaders, every binding of the kernels of the 1.7B | 34 fail a test, the 20 bindings among them; the 28 others are [left open](#left-open) |
| each commit of the branch alone: format, lints, tests | pass, but for two that are red on purpose: `10504a1` and `311d8dd` hold a test before its correction, `76fe183` and `adf7601` |

Each line of the record is compared with the plan, in both directions: for the 1.7B, the 2B, 4B,
9B and 27B files and the two small models, at 512 to 8,192 tokens and at the context that each file
declares. At 512 tokens the 1.7B keeps the 360,846,312 bytes that it had.

In WebAssembly, 32 bits cannot address the 27B file, nor an invented table of 2^30 rows: the reader
of the file refuses them before any plan. Four tests read the shaders on the disk, which WASI does
not give, and are ignored there by name.

## On a card

Nothing in the repository drives a card yet. A native program kept outside it, with the executor of
the next slice, ran the thirteen shaders on the NVIDIA card of the desk computer, an RTX 5070 Ti
Laptop. They are those of `43f0620`, the last commit that changes one.

| The two small hybrid models | Against their [record](../../../fixtures/hybrid/README.md) |
| :--- | :--- |
| the choice after each start of the text, then the text that follows | the same tokens |
| the scores of the last token | within 1.2 × 10⁻⁷ of the largest |
| the memories of the recurrent blocks | within 3 × 10⁻⁷ of the largest |
| the whole context, at one then at sixteen tokens for each submission | the same tokens as each other |

The real files ran there too, after the last change of a shader, with activations rounded to 8 bits
and the executor as it stood between `62c159c` and `e0807de`, two commits of a branch that may
still be rewritten.

| Real file | Prompt | Context | Tokens chosen |
| :--- | :--- | :--- | :--- |
| 2B, 4B and 9B | 600 tokens | 1,024 | 48 of 48 for each, those of the reference |
| 4B, sixteen tokens for each submission | the same | 4,096 | 48 of 48, and the same last scores as at 1,024 |
| 1.7B | 2,593 tokens | 4,096 | 4 of 4, those of the [recorded reference](../../../fixtures/bonsai-1.7b/long_reference.tsv) |
| 1.7B | 14 tokens | 512, then 2,048 | 160 of 160, and the same last scores at both |

The reference of the hybrid files is the llama.cpp of PrismML (build 12397) on CUDA, with the same
files. That of the 2,593 tokens is llama.cpp on a processor. The program that gave the 160 tokens
of the last line was not recorded: **its origin is to be specified**. The 1.7B calls two of the
thirteen shaders, and five that come with the next slice. The 27B file did not run.

In all these runs the keys and values of a block hold in one piece. So the three entries of the
attention that read several pieces (`score`, `share` and `mix`) have not run on a card.

The 1.7B was compared on a card made in software, with the weights of its real file and the code of
`2757835`. After each call of its plan, every row holds the same bits as with the shaders that the
page has today: 34 million words, none different.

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
- **Two holes in the tests**, found by a second reading, and no error in the code. They let 28 of
  the 62 faults pass.
  - Two widths in the plan of the 1.7B: that of a packed row, when the queries or the hidden row
    are wider than the feed-forward layer, and that of the widest row, when it is the hidden row.
  - 26 numbers written in the shaders. Four are lengths that Rust counts too: `TOGETHER` in
    `choice`, `TOGETHER` and `PACKED` in `product`, `BEFORE` in `embedding`. No test here holds the
    two together. The 22 others serve the arithmetic of the shader, such as a threshold or the bits
    of a number: only a run on a card can show them.

  The tests of the next slice see the two widths and the four lengths: the six faults were planted
  again there.
- **The 1.7B in 8 bits on that card.** A small model of its family, whose activations are rounded to
  8 bits, chooses the same tokens as on the processor. At 18 places of 94 the gap of its scores,
  4.6 × 10⁻² at most, is not explained yet. On the card made in software every gap is explained.
  Without rounding, the scores are within 2.7 × 10⁻⁶. The next slice carries this.
- With `separate`, every buffer that changes is bound as written. What it costs is not measured.
- The [hosted checks](../../../.github/workflows/ci.yml) do not run the command of the record, its
  test, or the plan in WebAssembly. All three were run here by hand. They join the workflow with
  the native program on a card, in a slice of its own.
- The command line is not touched: its recorded commands were not run again.
- The [table of the scenarios](../../../docs/BDD.md) does not show W97, W108 and W117 to W131 yet.
  It follows with the next slice.
