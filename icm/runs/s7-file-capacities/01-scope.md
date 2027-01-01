# TG-013 · The web module answers from the file, and no capacity is written

On `feature/tg-013-file-capacities`, stacked on `feature/tg-013-default-config`. The rule of the
[slice before](../s7-default-config/01-scope.md) reaches the web module: no default in the
engine, and the context, the generation and the KV cache are those of the GGUF file.

Today the reader is lent 512 places and the longest token 512 bytes, two numbers that a valid
file may pass. The web module asks its caller for a context and a quota, writes two defaults
(`backend`, `precision`), and refuses a quota that does not fit beside the prompt, without
saying what is left.

What changes:

1. The places of the directory and the bytes of the longest token are counted in the file when
   it is opened, by the command line and by the web module. `PLACES` and `PIECE` go away. The
   core still allocates nothing: it gives the lengths, its caller lends the rows.
2. The [check of numbers](../../../scripts/check_literals.py) lists the constants that the files
   which serve a model may hold. A capacity that the file lets count is not one of them.
3. Without `context`, the module takes the length that the file declares. Without
   `maxNewTokens`, the generation goes to the end of the text or of the context.
4. A quota larger than the room is no fault: `stop` says `context` when the context ends first.
   Only a prompt that is too long is refused.
5. `backend` and `precision` have no default. A missing one is refused by its name. The site,
   the standalone page, the bench and the tests give them.

Acceptance: [N12 and N08](../../../features/settings.feature),
[W112, W113, W06 and W94](../../../features/worker.feature). With every setting given, the
outputs of the admitted files are those of before, on the command line, in WASM and on a
graphics card.

| Refusal | Code | Setting named |
| :--- | :--- | :--- |
| no `backend`, or one that the module does not know | `BackendUnavailable` | `backend` |
| WebGPU without `precision`, or with one that it does not know | `InvalidPrecision` | `precision` |
| WebGPU without `gpuBudgetBytes` | `InvalidBudget` | `gpuBudgetBytes` |
| a context, given or declared, that the memory of the module does not hold | `InsufficientMemory` | `context` |
| a context, given or declared, that the kernels of the card do not hold | `UnsupportedContext` | `context` |
| a quota that is not a positive integer | `InvalidPrompt` | `maxNewTokens` |
| a prompt longer than the context | `InvalidPrompt` | none |

With the 1.7B file, which declares 32,768 tokens, both paths of a browser still refuse its own
context: the kernels hold 512, and the F32 cache passes the address space of 32-bit WebAssembly.
The refusal says so, and no smaller context is taken. The next slices lift both.

Added when the home page of [#81](https://github.com/jeremienunez/tacosGPU/pull/81) was merged
here: its chat counts on the refusal that point 4 removes. It makes the room before it asks and
reads `context` as a cut, [W107](../../../features/site.feature). Nothing else of that page changes.

Outside: the plan of the card counted from the file, a cache in 16 bits, the hybrid files in a
browser, the other words of the site.

No speed is claimed: no leaf of the [tree of conjectures](../../../research/conjectures/README.md)
is tested.
