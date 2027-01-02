# The format of the KV cache · validation · 2027-01-01

For the [first slice](02-implementation.md): the setting `kv-format` and 16 bits, on the processor. Run on
the desk computer, Linux x86-64, Rust 1.100.1 unless another version is written. The commits are named by
their titles, as in the record of the implementation.

## On the last commit of the code

At « choose the format of the KV cache with `kv-format` ».

| What ran | Result |
| :--- | :--- |
| `cargo fmt`, Clippy with warnings as errors, `cargo check` with Rust 1.81 | pass |
| [kv_format.rs](../../../crates/tacosgpu-cli/tests/kv_format.rs), on the small hybrid models: N14 | pass, with Rust 1.100.1 then 1.81 |
| [on_a_card.rs](../../../crates/tacosgpu-cli/tests/on_a_card.rs), on the simulated card, which refuses `f16`; Rust 1.81 | 7 pass |

On the published files, in a release build:

| Test | File | Result |
| :--- | :--- | :--- |
| [dense_unchanged.rs](../../../crates/tacosgpu-cli/tests/dense_unchanged.rs) | 1.7B | 2 pass: without the setting, every recorded command gives the output that it gave |
| [pinned.rs](../../../crates/tacosgpu-cli/tests/pinned.rs) | 1.7B | 7 pass. In 16 bits, the eight tokens of the short record, a plan with half the cache, and a request that answers in a room too small for 32 bits |
| [allocation.rs](../../../crates/tacosgpu-cli/tests/allocation.rs): M12 | 1.7B | 1 pass: in both formats, at 512 and 2,048 tokens of context, the request takes the bytes that it states |
| [hybrid_pinned.rs](../../../crates/tacosgpu-cli/tests/hybrid_pinned.rs), in 32 bits | 2B and 4B | 1 pass: on each file, the eight recorded tokens, in a context of 31 |
| the command line, the same request with `--kv-format f32`, then `f16` | 2B, 4B and 9B | in both formats, the eight recorded tokens. The cache takes half the bytes: 761,856 then 380,928 on the 2B, 2,031,616 then 1,015,808 on the 4B and the 9B |

Eight tokens do not judge a format.

In desktop Chrome, with the 1.7B on the processor of the web module, after the commits of the web:

| Test | Result |
| :--- | :--- |
| [browser.mjs](../../../web/tests/browser.mjs) | pass: the recorded tokens, the account of the answer, a request that is stopped, then a fresh model |
| [context-browser.mjs](../../../web/tests/context-browser.mjs) | pass: the end of a context of 32 tokens as the command line, contexts of 2,048 to 8,192, and the refusals by the name of the setting |

Both failed first: they compared a whole answer, and did not expect the account that comes with it.

## Faults planted

The reviewer planted six faults that no test saw. Tests were added in the commit of the code. Two of the six were
then planted again, with a default of 16 bits beside them, and N14 sees the three:

- a hybrid text computed in 32 bits when 16 are asked;
- a hybrid plan whose `arena_bytes` forgets the row where a token is computed;
- a default of 16 bits.

The other four are on the path of the 1.7B: a text computed in 32 bits, a plan that ignores the format, a plan
and a request that forget that same row. The reviewer planted them again on the real file: each is seen, and the
same tests pass without them. They start by hand, so a green pull request has not run them.

## On earlier states

| What ran | On which state | Result |
| :--- | :--- | :--- |
| the tests of the core: Q26 to Q29 | the same core, file for file, on the former base. The record of the hybrid text has one more line since | 172 pass |
| the tests of the web module: W143 | the same module, W143 under another name | 45 pass, 4 ignored for want of the real file |
| the Python commands of the hosted checks | the same scripts and expected words | 54 of 55 pass, and the 7 of the small models. `check_icm.py` failed for want of this record |
| the 9B in 16 bits, by the reviewer | with the pages of 4 and of 2 bits, before this slice was cut out | the twelve tokens of 32 bits |

## Joined with the conversation and the home page

The branch then took the one of the conversation of the hybrid models, their home page and the kernels of a
batch. Twenty-three files had changed on both sides. One point was more than text: a cache of the processor now
goes on in a longer row, which the page uses for the 1.7B. That copy is for 32 bits alone. A cache of 16 bits is
refused there, with nothing written, and a test of [kv_sessions.rs](../../../crates/tacosgpu-core/tests/kv_sessions.rs)
says so. No caller asks for it: the web module refuses `f16` when it opens.

| What ran on the joined code | Result |
| :--- | :--- |
| the tests of the workspace on x86-64, in release | 365 pass |
| the lints of the workspace, every target, and the format | pass |
| the tests of the page and of the worker in Node, and the types of the web module | 121 pass, and the types |
| the scenarios, the layout, the constants and the figures of the README | pass |
| the real page in Chrome, 1.7B on the processor, without WebGPU | opens in 1.5 s and answers, 258 MiB |
| the real page in Chrome, 2B on an NVIDIA card | answers, with its thinking and without |

The [checks on the real files](#on-earlier-states) in 16 bits were not run again on the joined code.

## Hosted checks

On the last commit of the web, « expect the account that comes with an answer », before the pull request: the
eight jobs of « Core correctness » and the home page pass. They ran what was not run here on the last commit:
the tests of the workspace on x86-64 and on ARM64, the oldest Rust, the lints, the plan of the card, and the
core and the web module in WebAssembly. They run no inference on a published file, and start neither
`kv_oracle.py --check` nor the tests kept for the real 1.7B.

They run again on the pull request, once this branch stands on the `main` of that day.

## Not run

- Each commit alone. The four commits of code before the last one had the checks of the repository, not a build of
  their own on this base.
- The 27B in any state, and a text longer than 31 tokens on a hybrid file in 16 bits.
- Six faults that the reviewer prepared for the web module and the card, which refuse 16 bits.
- The trial of 16 bits: K1 and K2 have no verdict, and no line of
  [verdicts.csv](../../../research/conjectures/verdicts.csv) moved.
- A phone, and a graphics card: its kernels take 32 bits alone.
- Any speed.

## Second slice: pages of 4 and of 2 bits · 2027-01-02

On the desk computer, Linux x86-64, Rust 1.100.1.

| What ran | Result |
| :--- | :--- |
| Format, and Clippy with warnings as errors, on the whole workspace and every target | pass |
| Q30 to Q37 and M18, in the core: `kv_levels`, `kv_pages`, `kv_paged`, `kv_sizes` | 13 pass |
| N14 and N15, in the command: `kv_format` | 2 pass |
| `python3 scripts/kv_oracle.py --check fixtures/kv` | the six files of expected words |
| The scenarios, the layout, the constants, the conjectures and the figures of the README | pass |

The trial of `h4` was made before this code, by the research program, on one text with the 9B: 4,026 of 4,096 first
choices as in `f32` at 32,768 positions, for 4,035 asked. [The guide](../../../docs/KV_CACHE.md#what-is-known-of-them)
says what follows from it.

Not run:

- a real file in `h4` or `h2` with the engine: the tests use the small models;
- the 1.7B in `h4` or `h2` against a reference. Its path closes and reads pages in a test of the core, and the pages
  with matrices have their reference on the small dense model;
- the refusal of `h4` and `h2` by the card and by the web module: the code that refuses `f16` refuses them too;
- the quality of `h2`; a context of 262,144 tokens; a phone; any speed.

## Third slice: pages on a graphics card · 2027-01-02

On the desk computer, Linux x86-64, Rust 1.100.1, Chrome 159: its NVIDIA RTX 5070 Ti Laptop card, its Intel Arrow Lake
card and two cards made in software. The proofs take the two small hybrid models, in `h4` and in `h2`.

| What ran | Result |
| :--- | :--- |
| Format and Clippy, on the workspace and on the native crate, every target | pass |
| The crate of the card, and `on_a_card` of the command | 109 and 7 pass |
| The scenarios, the layout, the literals and the records | pass |

| [Proof](../../../crates/tacosgpu-gpu/tests/support/judge/pages/mod.rs) | RTX, native | Intel, native | llvmpipe, native | Intel, Chrome | SwiftShader, Chrome |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `paged-kernels`: each closed page, the notes, the scores, what the attention takes, the token chosen | pass | pass | pass | pass | pass |
| `paged-pieces`: the same bits in one piece and in two | pass | pass | pass | pass | `b` in `h4` alone |
| `paged-pieces`: the same bits read by batches | pass | **fail** | pass | pass | `b` in `h4` alone |
| `paged-pieces`: the tokens that the processor chooses | pass | pass | pass | pass | `b` in `h4` alone |

- On the RTX, N16 passes whole in the native program. So do the proofs of the batches in `f32` and those of four and
  sixteen lanes. In Chrome on the same card, W76, W77 and W78 pass, and so does `paged-pieces`. `paged-kernels` was
  not run there.
- On Intel, the native program fails on batches in `f32` too, without the pages: both `read-in-batches` and
  `batch-together` fail there, and pass in Chrome on the same card. The pages are not what differs.
- SwiftShader stops the card process of Chrome (exit code 133) on the third model that `paged-pieces-of-a` opens, and in
  `h2` for `b`. `contexts-of-a` and `read-in-batches-of-a` pass there. The cause is not known. Chrome gives this card to
  no visitor without a hidden option.

Not run: a published file in `h4` or `h2` with the native program; a context past the small models; a phone; any speed.
