# The files of the models speak, and an answer goes to its end

[W105 to W107](../../../features/site.feature) and their tests came first, in `b052b23`,
with the two lines of the README test in `dd13e5e`. On the page of `main`, 13 of the 55
tests failed under Node, and the Chrome test stopped at its first wait, for a fifth model.
One of them wanted an answer of 400 tokens and got 128, cut by our own quota.

## The figures

- [records.mjs](../../../web/site/records.mjs) reads the records of the five files. It gives,
  for each one, its bytes, the context that it declares, its weights, its state, the KV cache
  of one token and its largest table, then the plan of the graphics card. A line that is
  worded otherwise stops the build, and so does a token that would not cost the same at every
  context of a record.
- [build.mjs](../../../web/site/build.mjs) writes them in `files.mjs`, in the folder of the page.
  That file is not in Git: each build makes it again, so it has nothing to drift from.
- The sentences of [index.html](../../../web/site/index.html) leave a place for each figure, and
  the build writes it there. They are whole before any script runs.
- [claims.mjs](../../../web/site/pictures/claims.mjs) computes the picture of the plan and the
  figures of the sentences from the same file. [model.mjs](../../../web/site/chat/model.mjs),
  [troubles.mjs](../../../web/site/chat/troubles.mjs) and the memory of the processor path in
  [engine.mjs](../../../web/site/chat/engine.mjs) read it too.
- A record that changes alone starts the workflow that [tests the page](../../../.github/workflows/site.yml)
  and, on `main`, the one that [puts it online](../../../.github/workflows/pages.yml). W106 takes the
  list of the records from `records.mjs` itself (`b7c59d9`, then `01980a2`).

## The list

[models.mjs](../../../web/site/models.mjs) keeps the name of each model and what runs it here.
The 1.7B "runs here, on every path". The four others are "command line only, for now", and
their rows stay closed in the menu. Under the sentence that explains it, each row of the page
gives weights and state, then what a token of context adds. Auto "takes Bonsai 1.7B: the only
one that runs here for now". Its rule for several models stays, on the largest table and on
weights and state, and W20 tests it as if every model ran here.

The last section links to the [larger files](../../../docs/CLI.md#hybrid-files), which open with
the same program.

## The answer

[dialogue.mjs](../../../web/site/chat/dialogue.mjs) writes no quota. It asks for the whole room,
then for less at each refusal, as the [scope](01-scope.md) says. Two things make it short:

- Each answer tells how many tokens its exchange took. The next question starts from what is
  left beside them, so that only the question is unknown.
- The oldest exchange leaves once the engine has refused the room of the longest answer of the
  conversation. The last one stays as long as the question fits beside it, unless the context
  cut its answer and has no room for another as long.

With a stand-in that counts words, a first question of 20 words takes 6 requests on the
processor and 32 on the card. An answer that is cut says "cut at 480 tokens, at the end of the
context", or how many tokens were left before it.

## What moved from the first tests

- W106, the sentences: the first form let a script of the page fill the figures. The build does
  it, and the test reads the built page as a visitor does (`a2a32ef`).
- W107, the number of requests: the first form allowed 9 where the design takes 14. The number
  was a guess. The test now states the rule: no request goes past the context by more than the
  question, the only length that is not known.
- W106, the typed figures: the test read numbers and would have let `224 * 1024` through, the
  very form of the page of `main`. It multiplies what it finds (`96c24e5`).
- W107, after a cut answer: the first rule kept the last exchange whatever room was left. In a
  real visit, the question that followed an answer cut at 449 tokens got 9. Its test came next,
  then the rule above (`589c90c`, `1283357`). The note under the answer now says whether the
  oldest messages left or all of them.

## When the chat takes the context of the open file

The context of the chat is written once, `NOW` in [engine.mjs](../../../web/site/chat/engine.mjs).
Once the engine is open, the gauge, the memory of the processor path and the room of an answer
already follow the `context` that it gives. What is left to change, once the kernels hold it:

| Where | Today |
| --- | --- |
| `engine.mjs`, `NOW` and `context: NOW.context` in `open()` | The context that the kernels hold |
| `engine.mjs`, `gpuBytes: plan`, and `card()` in `records.mjs` | The plan at that context, from the documentation |
| `engine.mjs`, `GPU_BUDGET` | The bound that the page gives, 384 MiB. The option of the engine stops under 4 GiB |
| `figures.mjs`, `context: NOW.context`, and `can()` in `chat.mjs` | What is shown before the engine is open |
| `claims.mjs`, `cache` and `said.held`, with one arch for each MiB | The plan at that context, drawn up to the budget |
| `index.html`, the two sentences with "for now" | What the chat holds beside what the file allows |
| `models.mjs`, `fit()` | Counts weights and state, not the KV cache of a context |
| `troubles.mjs` | No words yet for `InvalidContext` and `UnsupportedContext` |
| W36, W43, W106 and W107 in the tests | The same context and the same plan |

If a refusal gives the count of the prompt one day, `rooms()` and its loop leave
`dialogue.mjs`: one more request is then enough on every path.

```sh
scripts/build_web.sh
npm ci --prefix web/site --ignore-scripts --no-audit --no-fund
npm run build --prefix web/site
npm test --prefix web/site
CHROME=/path/to/chrome node web/tests/site-browser.mjs
```
