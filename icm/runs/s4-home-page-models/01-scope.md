# TG-010 · What the home page says of the models, of memory and of generation

The owner, on 2027-01-01, in front of the page online at `6ac0dc3`: the other models are
not there, and the generation, the memory and the KV cache are out of date. Then, the same
day: nothing is typed any more. The context, the generation, the KV cache and the memory
are what the GGUF file says. For US-08, US-10 and US-13, on
`feature/tg-010-site-models` from `6ac0dc3`.

## Audit of the page at `6ac0dc3`

| The page says | Source on `main` | Verdict |
| --- | --- | --- |
| The menu and the list hold 1.7B, 4B, 9B and 27B | The command line admits [four hybrid files](../../../crates/tacosgpu-cli/src/admitted.rs): 2B, 4B, 9B, 27B | Stale: the 2B is missing |
| 4B, 9B and 27B: "Not in this engine yet" | The command line computes them [on the processor](../../../docs/CLI.md#hybrid-files) since pull request 68 | Wrong |
| Auto: "the larger ones are not in this engine yet" | The same | Wrong |
| Auto on a phone: "the only one measured on a phone" | 4B and 9B [were measured there](../../../research/hybrid/ONEPLUS.md), computed by BitGPU | Stale: no other runs in the page, that is the reason |
| 1.7B: "Runs on every path" | The [web module](../../../web/index.mjs) takes this file and no other | True |
| Files of 237 MiB, 906 MiB, 1.9 GiB and 5.6 GiB | The `file` lines of the [1.7B](../../../fixtures/bonsai-1.7b/reference_directory.tsv) and [hybrid](../../../fixtures/hybrid/README.md) records | True, typed by hand |
| Memory of 344 MiB, then 1.1, 2.3 and 7.0 GiB | The first is the WebGPU plan of TacosGPU. The others are plans of the [desktop study](../../../research/scaling/README.md), on other kernels | Mixed, and the page does not say it |
| "232 MiB of tables, gains and state, then 112 MiB of F32 KV cache for 512 slots", 384 MiB of budget | [WebGPU generation](../../../docs/WEBGPU_GENERATION.md) | True on WebGPU. Typed in the text and in the picture. Nothing says what a token costs, nor that the file allows more |
| "N of 512 tokens" under the box | The page asks for 512. The file declares 32,768. The WebGPU kernels hold 512 and the processor path was opened [up to 9,359](../../../docs/WEB.md#context) | True. A comment calls it the window of the engine, which is no longer so |
| "cut at 128 tokens" | Our own quota. The engine has [no bound but the context](../../../docs/WEB.md#context) since pull request 73 | True, and the bound has to go |
| "349 MiB RAM, estimated" on the processor | The file, plus 224 KiB for each token of context | True, with the 224 KiB typed in the code |
| "Otherwise the worker opens WASM SIMD, then scalar WASM" | [Context](../../../docs/WEB.md#context): so it does at the 512 tokens that the page asks for, and it refuses any other context asked of the card | True for this page |
| "Your first question downloads 237 MiB, once" | The pinned file, kept in the cache of the browser | True |
| "Native, seven lines" | [Command line](../../../docs/CLI.md) | True for the 1.7B. Silent on the four other files |
| "118.72 tok/s on a phone", beside 93.41 | [Device matrix](../../../docs/DEVICES.md), same session, conditions given | True, unchanged |
| "128 weights in 18 bytes" | [Q1_0](../../../docs/FORMAT.md), the format of the 1.7B file | True, unchanged |
| Think first: "Not in this engine yet" | The chat template closes the thought before the answer | True, unchanged |

## In this slice

- **Models.** The 2B enters the list. Each row says what runs the model today: this page for
  the 1.7B, the command line for the four others. A hybrid file is never offered here.
- **Figures.** The build reads the records of the repository, which were written from the
  headers of the GGUF files, and writes one data file for the page. It holds, for each
  model: its bytes, the context that it declares, its weights, its state, the KV cache of
  one token and its largest table. The page types none of them.
- **Memory.** The list gives weights and state, then what one token of context adds. The
  plans of the desktop study leave the page.
- **Plan of the graphics card.** The page shows it before the engine reports one. The build
  takes it from the [table of its buffers](../../../docs/WEBGPU_GENERATION.md#device-graph-and-memory).
  Nothing tied that table to the code: [W08](../../../crates/tacosgpu-web/tests/resident.rs)
  builds the plan of the crate from the inventory of the file, [module.mjs](../../../web/tests/module.mjs)
  holds the binary to the total, and neither reads the table. W106 ties them: it adds up the
  table and asks the binary that the page serves.
- **Generation.** The quota of 128 tokens goes. An answer runs to the end of its text or to
  the end of the context.

## Not in this slice

The chat keeps its 512 tokens, in one place, and the page says so beside what the file
allows. The WebGPU kernels hold exactly that many, and a module of 32-bit WebAssembly
cannot open the 32,768 of the file: asking for them would fail for every visitor. The
context of the chat, its gauge and its memory follow the open file once the kernels do.

No change to the web module or a crate. No new speed, no bench. The look stays.

## Files

`web/site`, its tests `web/tests/site*.mjs`, `features/site.feature`, the home page in
`docs/WEB.md`, the facts of the README and the records. Three files are outside this list:

- [test_readme.py](../../../scripts/tests/test_readme.py). Its test RD06 replaced a figure typed
  in `models.mjs`, and that figure leaves the page. Two lines name the model instead. What the
  test holds does not change: a model that gets its engine moves in the text of the README.
- [site.yml](../../../.github/workflows/site.yml) and [pages.yml](../../../.github/workflows/pages.yml),
  added to the scope once the page was written. The build now reads `fixtures/**` and
  `docs/WEBGPU_GENERATION.md`, and neither workflow started when one of them changed alone: the
  page online would have stayed behind the records. Their triggers name these paths, and nothing
  else moves in them.

## One limit of the engine that shapes the slice

The engine asks for a quota with each request and refuses one that does not fit beside the
prompt, without the count of the prompt. So the page cannot compute the room that is left.
It asks for the whole context, then for less at each refusal. Timed in Chrome on the desk
computer, to choose the way of going down: a refusal takes about 0.1 ms on WebGPU and
34 ms on the processor, where each request reads the tokenizer again.

- On the card: one token less each time. The answer has exactly the room that is left.
- On the processor: the step doubles, then the quota is halved. An answer can be cut before
  the context ends, and the page says it.

A refusal that carries the count of the prompt would make both exact with one more request.
That is a change of the web module, for its owner.

## Scenarios

In [site.feature](../../../features/site.feature), `@planned` like the others of the page,
since Node and Chrome prove them:

| Scenario | What it holds |
| --- | --- |
| W105 | Each file that the engine admits is in the list once, with what runs it today |
| W106 | The figures of the models come from the records of the files, and none is typed |
| W107 | An answer runs to the end of its text or of the context, and old exchanges make room |

The words of W12 and W20 follow, and the tests of W10, W12, W14, W19, W20 and W36. No
identifier changes.

## Failure cases

- A file is admitted by the engine and is not in the list, or the reverse: W105 fails.
- A record changes and the built page does not: W106 fails.
- The build reads a record that does not start the workflows of the page: W106 fails.
- A question is too long alone: it is refused, and the conversation stays as it was.
- A conversation no longer fits: the oldest exchange leaves, the last one stays as long as
  the question fits beside it.
- The context cut an answer and has no room for another as long: it leaves too, and the page
  says that the whole conversation did.

## Checks

The page built by `scripts/build_web.sh` and `npm run build`, its tests under Node, the same
page in Chrome on the processor and on the graphics card with the pinned 1.7B file, at the
width of a phone and of a desktop, then the checks of the repository.
