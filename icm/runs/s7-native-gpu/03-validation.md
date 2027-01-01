# The setting `backend`, checked

Run on 2027-01-01 on the desk computer, Linux x86-64, Node 24.15.0, at `7f8114e`. Every command of
the hosted checks that this change can touch was replayed there.

| What ran | Result |
| :--- | :--- |
| the Python checks and their tests, the records of `fixtures` | pass |
| the workspace, with Rust 1.100.1 then 1.81.0 | 326 tests pass with each |
| the core with the tiny table of characters | 167 tests pass |
| `cargo fmt`, Clippy with warnings as errors, both tables | pass |
| the web module, its limits, the page alone, the home page, the prompt studies | 49, 43, 8, 60 and 49 tests pass |
| the plan of a card and the web module in 32-bit WebAssembly | 1 and 36 tests pass |

On the pinned 1.7B file, in a release build:

| Test | Result |
| :--- | :--- |
| [dense_unchanged.rs](../../../crates/tacosgpu-cli/tests/dense_unchanged.rs) | 2 pass: every recorded command of this file gives the output that it gave |
| [pinned.rs](../../../crates/tacosgpu-cli/tests/pinned.rs) | 5 pass |
| [dense_reads.rs](../../../crates/tacosgpu-cli/tests/dense_reads.rs), [allocation.rs](../../../crates/tacosgpu-cli/tests/allocation.rs) | 1 and 1 pass |
| [file_bound.rs](../../../crates/tacosgpu-cli/tests/file_bound.rs) | 3 pass, on this file alone |

W103 is [usual_build.rs](../../../crates/tacosgpu-cli/tests/usual_build.rs) for the program and
[test_dependencies.py](../../../scripts/tests/test_dependencies.py) for the repository.

Not run: the published hybrid files, whose path only asks for the setting before it opens a file; a
phone; a hosted machine, which the pull request will show, ARM64 with it.

## The program

Run on 2027-01-01 on the same computer, on an NVIDIA GeForce RTX 5070 Ti Laptop GPU through Vulkan,
then on the card that Vulkan makes in software (llvmpipe, LLVM 22.1.2). Release builds with Rust
1.100.1.

| What ran | Result |
| :--- | :--- |
| [the judge](../../../crates/tacosgpu-native/tests/judge.rs), 33 proofs on each card | 66 of 66 pass, none ignored: W101 and W104 |
| [on_a_card.rs](../../../crates/tacosgpu-cli/tests/on_a_card.rs), on the simulated card | 7 pass: W102 |
| [real_files.rs](../../../crates/tacosgpu-native/tests/real_files.rs), the prompt of 2,593 tokens on the 1.7B | the tokens of llama.cpp, under each of the two activation rules: L19 |
| the same file, a short text | 8 tokens after a prompt of 8, under the rule of floats: the tokens, the text and the stop reason of the processor, on the NVIDIA card and on the software one |
| the 56 recorded rows of the 4B | 52 give the tokens of the CUDA runtime. The other 4, rows 11, 12, 15 and 38, part where [the page](../../../research/hybrid/engine/EXECUTOR.md) does, for the same token: X7 |
| the whole context of the 1.7B, the 4B and the 9B | each opens, and gives the recorded tokens of its texts: one for the 1.7B, four for each other. At the end the card holds at most 0.32 GB of 7.78 for the 1.7B, 1.23 of 18.39 for the 4B and 2.50 of 19.66 for the 9B: M13 |
| the short trial of the bench, on the 1.7B, the 4B and the 9B | prepared, `wgpu` proved by the output, 8 tokens each |

The rule of the last two measures was [written before them](../../../research/conjectures/trials/criteria.md),
with the leaves X7 and M13 of the tree of conjectures. Their rows are in
[native_card.csv](../../../research/conjectures/trials/native_card.csv). They were played by the program
of commit `524bca8`.

The build with the oldest Rust first failed: the crate declared 1.87, the version that `wgpu` asks for, and
another crate of its lock asks for 1.90. It now declares 1.90. The program built since is the same, byte for
byte.

One proof was corrected on the way. The command was first held to the tokens of the processor up to the
end of the context, on the small model `a`: two lines of eight parted on the NVIDIA card. Three values
of that text stand beside a rounding tie, at 2.4e-5 of a step or less, which
[the guide](../../../docs/HYBRID.md) already allows. The proof now holds the command to the recorded
tokens of the processor, then its whole text to what the same card gives under the plan alone. The states
are compared one by one in `states-of-a`.

One failure reached the pull request, #94, and is corrected on `correction/tg-013-native-card/pr-94`. The
hosted workflow ran one test of `tacosgpu-gpu` as WebAssembly, and this branch makes it run them all.
`bdd_w108_plan_grows_kv` then asked for the 27B, whose file 32 bits cannot address, and stopped there. It
now takes the models that the machine can address, as the other tests do: 59 pass. On 64 bits it still
takes the 27B.

Not done:

- a phone, where no driver of this crate was tried;
- a card full on a real file: the refusals are proved on the simulated card, and on a real one whose
  driver is told to refuse past a share of its memory;
- any speed: none is given here, and the tokens arrive by groups of eight.

The commands of the hosted workflow run here on the whole branch and pass: Rust 1.81 for the workspace,
Rust 1.90 for this crate. A hosted machine has no graphics card, so it compiles this crate and runs none
of the proofs above.
