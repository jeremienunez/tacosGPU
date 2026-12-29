# Page ready to go online

`feature/tg-010-pages` holds the workflow, in
[#66](https://github.com/jeremienunez/tacosGPU/pull/66) for `main`. The
[checks](03-validation.md) ran on this branch. Nothing is online.

Next, the owner merges, then in Settings, Pages, sets Source to GitHub Actions
and runs `gh workflow run pages.yml --ref main`. After that first deployment,
open the page, send one message, and reload to see the model come from the
cache. [The steps](../../../docs/WEB.md#put-it-online) stay in the docs.
