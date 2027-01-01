# TG-013 · The web module is ready for its pull request

Branch `feature/tg-013-file-capacities` starts from `feature/tg-013-default-config`. The
[scope](01-scope.md) and the failing tests precede the [implementation](02-implementation.md).
[Validation](03-validation.md) gives the results and what was not run. The BDD matrix, the
[guide of the web module](../../../docs/WEB.md), the
[guide of the graphics card](../../../docs/WEBGPU_GENERATION.md), the
[guide of the reader](../../../docs/GGUF.md), the backlog and the changelog say the same.

This record covers the prepared slice. The pull request and its GitHub checks record
publication and merge. The merge into `main` is the owner's. The order is
[#81](https://github.com/jeremienunez/tacosGPU/pull/81), then
[#84](https://github.com/jeremienunez/tacosGPU/pull/84), then this one: it contains both.

A page that calls `loadBonsai` gives `backend`, and on a graphics card `precision`. It reads a
third value of `stop`, `context`. The changelog says so.

One laboratory check, `research/prefill/tests/context.mjs`, still waits for the refusal of before.
Its correction follows on its own branch.

Next task: in `crates/tacosgpu-gpu`, count the plan of the graphics card from the model file, for
any context.
