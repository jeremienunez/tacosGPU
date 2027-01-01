# TG-013 · What a model asks of a card is counted from its file

Branch `feature/tg-013-execution-plan` starts from `feature/tg-013-file-capacities`, which is now
in `main` with [#81](https://github.com/jeremienunez/tacosGPU/pull/81),
[#84](https://github.com/jeremienunez/tacosGPU/pull/84) and
[#87](https://github.com/jeremienunez/tacosGPU/pull/87). Its pull request targets `main`. The
[scope](01-scope.md), the reference and the scenarios precede the
[implementation](02-implementation.md). [Validation](03-validation.md) gives the results, the
faults that no test sees and what was not run. The [guide of the graphics
card](../../../docs/WEBGPU.md), the [page of the record](../../../fixtures/hybrid/GPU_PLAN.md), the
backlog and the changelog say the same. The table of the scenarios, `docs/BDD.md`, follows with the
next slice.

This record covers the first of the three slices of its scope. The pull request and its GitHub
checks record publication and merge. The merge into `main` is the owner's.

Nothing changes for a page or for the command line: no program runs the plan yet.

Next task: the code that follows the plan on a card, with the five shaders that only the 1.7B
calls. The constants leave `crates/tacosgpu-web/src/resident.rs` with its first commit.

## The kernels and the page

Branch `feature/tg-013-card-executor` starts from the branch of the first slice, now in `main` with
[#90](https://github.com/jeremienunez/tacosGPU/pull/90). Its pull request targets `main`. The [scope](01-scope.md#the-kernels-and-the-page)
is written after the first commits, from the plan that the owner approved before any of this code.
The [implementation](02-implementation.md#the-kernels-and-the-page) and the
[validation](03-validation.md#the-kernels-and-the-page) follow. The guides of the graphics card, of
generation on it and of the web module, the table of the scenarios, the backlog and the changelog
say the same.

For a page, the change is this: the web module of a card reads the file by pieces, counts its plan
from the file and takes any context that the card holds. The settings of the former module,
`precision` and `gpuBudgetBytes`, are gone. The pages open the 1.7B alone, at 512 tokens.

The validation gate of this slice is open on one point, two gaps of the 4B, as
[03-validation.md](03-validation.md#left-open-by-this-slice) says. A second pull request, stacked on
this one, makes the keys and values follow the text (W108). The merge is the owner's.

Next task: the keys and values that follow the text.

## The keys and values that follow a text

Branch `feature/tg-013-kv-follows-text` starts from the branch of the second slice, now in `main`
with [#91](https://github.com/jeremienunez/tacosGPU/pull/91). Its pull request targets `main`. The
[scope](01-scope.md#the-keys-and-values-that-follow-a-text), the
[implementation](02-implementation.md#the-keys-and-values-that-follow-a-text) and the
[validation](03-validation.md#the-keys-and-values-that-follow-a-text) are written after its commits.
The guides of the graphics card, of generation on it and of the web module, the table of the
scenarios, the backlog and the changelog say the same.

For a page, three things change. A model opens without the memory of its whole context. An answer may
end with `stop: "memory"`, with its tokens kept. In the account, `card.bytes` is what the card holds
when the request ends, and `card.whole` is new.

The validation gate of this slice is passed;
[03-validation.md](03-validation.md#left-open-by-the-third-slice) lists what is not shown. The merge
is the owner's.

Next task: the same plan followed by a native program on a card.

## The kernels that read a batch

Branch `feature/tg-013-batch-kernels` starts from `main` after the program for a graphics card. Its pull request
targets `main`. The [scope](01-scope.md#the-kernels-that-read-a-batch), the
[implementation](02-implementation.md#the-kernels-that-read-a-batch) and the
[validation](03-validation.md#the-kernels-that-read-a-batch) are written after its commits.

For a page or a command, nothing changes: no plan calls these kernels yet. The merge is the owner's.

Next task: the plan of a batch, and what submits it.

## Reading a prompt by batches

Branch `feature/tg-013-batch-reading` starts from the home page of the hybrid models and the format of the KV
cache, which its pull request carries too. It targets `main`. The
[scope](01-scope.md#reading-a-prompt-by-batches), the
[implementation](02-implementation.md#reading-a-prompt-by-batches) and the
[validation](03-validation.md#reading-a-prompt-by-batches) are written after its commits.

For a page or a command, nothing changes until a caller gives `batch`. The merge is the owner's.

Next task: the proofs W76 to W78 in Chrome on a real card, then a measure that chooses a value.
