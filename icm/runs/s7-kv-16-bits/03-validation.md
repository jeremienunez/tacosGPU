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

## Faults planted

The reviewer planted six faults that no test saw. Tests were added in the commit of the code. Two of the six were
then planted again, with a default of 16 bits beside them, and N14 sees the three:

- a hybrid text computed in 32 bits when 16 are asked;
- a hybrid plan whose `arena_bytes` forgets the row where a token is computed;
- a default of 16 bits.

The other four are on the path of the 1.7B: a text computed in 32 bits, a plan that ignores the format, a plan
and a request that forget that same row. The reviewer plants them again. Their result is not read here.

## On earlier states

| What ran | On which state | Result |
| :--- | :--- | :--- |
| the tests of the core: Q26 to Q29 | the same core, file for file, on the former base. The record of the hybrid text has one more line since | 172 pass |
| the tests of the web module: W143 | the same module, W143 under another name | 45 pass, 4 ignored for want of the real file |
| the Python commands of the hosted checks | the same scripts and expected words | 54 of 55 pass, and the 7 of the small models. `check_icm.py` failed for want of this record |
| the 2B and the 4B in 16 bits, 31 positions | with the pages of 4 and of 2 bits, before this slice was cut out | the eight tokens of 32 bits, with half the cache |
| the 9B in 16 bits, by the reviewer | the same | the twelve tokens of 32 bits |

Eight or twelve tokens do not judge a format.

## To read on the pull request

Hosted checks: to read. They run on the whole branch what was not run here on the last commit: the tests of the
workspace with both versions of Rust, the core and the web module as 32-bit WebAssembly, the release build, the tiny
table of characters, ARM64, and the JavaScript of the web module. The gate of this stage stays open until then:
`03-validation.check.md` is not written.

## Not run

- Each commit alone. The four commits of code before the last one had the checks of the repository, not a build of
  their own on this base.
- The 2B, the 4B and the 9B in 16 bits on the last commit, and the 27B in any state.
- The trial of 16 bits: K1 and K2 have no verdict, and no line of
  [verdicts.csv](../../../research/conjectures/verdicts.csv) moved.
- A phone, and a graphics card: its kernels take 32 bits alone.
- Any speed.
