# Hybrid core delivered locally: the engine computes the four pinned files on the processor

`feature/tg-013-hybrid-engine` holds the run on top of `main` at `bc3056c`.
[Validation](03-validation.md) covers the baseline, the 32-bit run, a phone for ARM64
and the real files. The commits are local. Nothing is pushed and no review is open. No
model file, raw log or conversation entered Git.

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

## Next

Bring the nine files of the WebGPU prototype into `research/hybrid/engine` unchanged
and replay its requests as a witness, then measure the other engines on the phone under
the rule of 30 December. The GPU executor of this graph comes after the owner has read
its plan.
