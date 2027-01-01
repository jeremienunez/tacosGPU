# Models, figures and whole answers, checks · 2027-01-01

On the desk computer, Linux x86-64, Node 24.15.0, Chrome 159.0.8154.112 and its NVIDIA
RTX 5070 Ti Laptop card, on the code of `1283357`. This is no bench: no speed is recorded.

| Check | Result |
| --- | --- |
| The tests of this slice on the page of `main`, Node | 13 of 55 fail, each for the reason of its scenario |
| `npm test --prefix web/site` | 57 of 57 pass |
| Changes made on purpose, on a copy of the page | 20 of 20 fail in the test of their scenario. The same copy, untouched, passes |
| `web/tests/site-browser.mjs`, on WASM SIMD with the model that the page downloads | Pass at the first run: 29 scenarios, W105 to W107 among them |
| The 53 Python steps of the [hosted checks](../../../.github/workflows/ci.yml) | Pass |
| Pictures at 1,440 and 390 px, menus open and closed | Looked at. The five rows and the two sentences read whole, nothing scrolls sideways, and the menu of the phone scrolls down to its last button |

The changes made on purpose: a figure typed in a sentence, in the code or as a product. A quota
of 128 or of 384 tokens. A model taken out of the list, and a hybrid file offered in the page.
Another context, and a second place that writes it. Each rule on what leaves the conversation,
and what the page says of it. A cut that says nothing. A record or the plan of the documentation
that changes, and each of them out of the triggers of a workflow.

## Real answers

The pinned 1.7B file, opened from the disk. The card answered the same at both widths.

| Asked one after the other | Processor, WASM SIMD | Graphics card, WebGPU |
| --- | --- | --- |
| Count from one to one hundred. | Whole, 436 of the 512 tokens in use | Whole, 436 of 512 |
| What is the last number that you wrote? | 100: what was just said is still there | The same |
| Write the numbers from 1 to 1000, separated by commas. | Cut at 449 tokens, 3 before the end of the context | Cut at 452 tokens, at the end of the context |
| What is a GPU, in one sentence? | Cut at 9 tokens, then corrected: one whole sentence | One whole sentence |

The last line is the fault that this visit found. The chat kept the answer that had just filled
the context, and the next one got 9 tokens. It now leaves, and the page says that all earlier
messages were dropped. The visit was made again on the processor for the two last questions, and
the card only saw the corrected page. The Chrome test, on the corrected page too, wrote the first
answer whole and found a name given in the message before.

## Limits

- The chat holds 512 tokens, and the file allows 32,768. [What is left to change](02-implementation.md#when-the-chat-takes-the-context-of-the-open-file)
  waits for the kernels of the graphics card.
- A long answer that ends by itself stays beside the next question, which only has the room that
  is left. A cut says so, and New chat gives the whole context.
- On the processor the engine reads the conversation again for each question. Answers are longer
  now, so the first word of the next one comes later.
- To find the room that is left, the page asked 6 times on the processor and 19 to 29 times on
  the card for each answer. One more request would be enough if a refusal gave the count of the prompt.
- The new triggers of the two workflows have not run: nothing of this branch is on GitHub yet.
- No crate changed and none reads a file of this slice, so the Rust steps were left to the hosted
  checks.
- The phone is a width of desktop Chrome. No physical phone, Safari, Firefox or screen reader.
- Auto has one model to pick. Its rule for several is only tested as if each one ran here.
