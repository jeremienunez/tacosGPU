# Hybrid core delivered locally: the engine computes the four pinned files on the processor

`feature/tg-013-hybrid-engine` holds the run on top of `main` at `bc3056c`.
[Validation](03-validation.md) covers the baseline, the 32-bit run, a phone for ARM64
and the real files. The branch was pushed as [#68](https://github.com/jeremienunez/tacosGPU/pull/68) at `1fd8c36`; its review
asked for the [corrections below](#correction-of-pull-request-68). No model file, raw
log or conversation entered Git.

What the branch establishes: `tacosgpu-core` reads PTQ1_0 tables and the rotated basis,
computes the recurrent and the attention blocks of the hybrid Qwen3.5 graph, and takes
a text through the 2B, 4B, 9B and 27B files token by token on the processor. The
tokenizer reads their vocabulary, every option of the command line is read through one
[table of settings](../../../docs/CLI.md#settings), and `tacosgpu --model` generates
with each of the four files: the tokens of the reference runtime, its text and its
reason to stop. The 1.7B path gives the bytes of before. Each block of the real 2B
file meets recorded values alone.

What it leaves open: a GPU path for this graph, any speed, the conversation mode of
these files (x11), recorded values for the 4B, 9B and 27B files, and the choice of the
2B file under `int8/32` that is still to explain. H01 stays planned in the
[roadmap](../../../features/roadmap.feature): counting it is the owner's decision.

Status text changed in the [backlog](../../../TODO.md), the
[command line](../../../docs/CLI.md), the [memory page](../../../docs/MEMORY.md), the
[hybrid page](../../../docs/HYBRID.md), the
[fixtures](../../../fixtures/hybrid/README.md) and the
[changelog](../../../CHANGELOG.md). No checkbox was ticked.

## Correction of pull request 68

`correction/tg-013-hybrid-engine/pr-68` starts from `1fd8c36` and targets
`feature/tg-013-hybrid-engine`. It corrects the nine findings of the review of
[#68](https://github.com/jeremienunez/tacosGPU/pull/68), tests first, one commit for each correction. The
[checks](03-validation.md#review-of-pull-request-68) ran on this branch, on the laptop.
On 30 December the owner asked for its pull request and for its merge into the feature.

In the command, on a hybrid file:

- A budget under the file and its read sentinel is refused before the file is opened.
  The [list](../../../crates/tacosgpu-cli/src/admitted.rs) gives each file the length
  of its directory: a plan reads that many bytes, once, and no tensor (l16).
- `Activation::fits` of the core answers from the directory whether a model takes a
  rule. The command asks it when the settings are settled, a session when it starts:
  an `int8` group that does not divide the model is refused for a plan as for a
  generation, before the weights and the input (l17).
- A helper that does not start leaves its rows to the caller. Each helper keeps the
  rows planned for the threads asked, the tokens are the same, and `--trace-settings`
  adds `setting threads started <n>` when fewer threads compute than were settled.

In the [bench](../../../research/hybrid/bench/README.md): the identifiers of the prompt
are part of what makes a series; a token time is asked for each token, and one token
gives no rate; one lock holds a device whatever the output directory; the browser in
front is asked only of an engine that runs in it; and the time of a series is spent
pass by pass, a pass being stopped when it reaches the maximum.

What the review asked and this branch leaves: the list of files of the front page,
which should tell the four new files from the 1.7B file of the browser and from the
lab. That page is outside the files of this correction: the owner decides.

## Next

Open the pull request of `correction/tg-013-hybrid-engine/pr-68` against
`feature/tg-013-hybrid-engine` and merge it there once its hosted checks pass, as the
owner asked. Then run the validations of #68 again on the feature: the owner merges #68
into `main` himself. `feature/tg-013-competitor-baseline`, stacked on the feature, is to
rebase after that: its engines must give one token time for each token.

Then bring the nine files of the WebGPU prototype into `research/hybrid/engine` unchanged
and replay its requests as a witness, then measure the other engines on the phone under
the rule of 30 December. The GPU executor of this graph comes after the owner has read
its plan.
