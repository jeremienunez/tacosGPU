# The home page opens the 2B, the 4B and the 9B, checks · 2027-01-01

On the desk computer, Linux x86-64, Chrome 159, an NVIDIA RTX 5070 Ti Laptop card. The module and the
page are built from this branch. This is no bench: no speed is recorded.

| Check | Result |
| :--- | :--- |
| `npm test --prefix web/site`, under Node | 81 of 81 pass |
| [The whole page in Chrome](../../../web/tests/site-browser.mjs), on the card, the 1.7B downloaded from its publisher | Every step passes: 31 scenarios, the menu, the layouts from 360 to 1,920 pixels, another path, a second visit |
| [The thinking in Chrome](../../../web/tests/site-thinking-browser.mjs) with the real 2B | Passes: a thought at each question while the mode is on, one stopped, none once it is off |
| The 1.7B, 2B, 4B and 9B picked in the menu, one after the other | Each opens at the context of its file and answers directly. The 2B, the 4B and the 9B answer after their thinking too |
| The 9B received by the page, then opened again in a second visit | 1,997,486,976 bytes kept whole, no second request, at most 388 MiB in the process of the page |
| Chrome without WebGPU, and Chrome that says it is a phone | The 1.7B alone opens, the others say why |

The whole trial of the page was last run before the last change of the menu, which has its own test
under Node and is told below.

## A text takes its places on the processor

| Check | Result |
| :--- | :--- |
| [W142](../../../crates/tacosgpu-web/tests/follows_text.rs), on a small model, with an allocator that counts and can refuse | Pass: no place at the opening, the tokens of a session that took them all first, `memory` at the end of what the machine has |
| X10, the conversation of the 1.7B on the pinned file | Pass |
| [Chrome without JSPI](../../../web/tests/without-jspi-browser.mjs), the real 1.7B at the 32,768 tokens of its file | Pass, in less than twice the bytes of the file |
| The page without a card, after a question of 36 tokens | The module holds 258 MiB. The process of the page held 2,221 before |
| The same ten tokens with the module of before and this one, twice each in turn | The same text in the same time |
| An answer stopped at 16 points, growths among them, by a reviewer who did not write the code | What came before is right, and so is the next answer |

Nine faults planted in the growth, five by the author and four by the reviewer, are all seen by W142.

## What the trials found

- At 390 pixels the figure of the plan was cut: the whole context of the file is a wider number than
  the 512 tokens of before. The trial in Chrome saw it.
- The menu asks again for a card that the first answer missed. A question sent before that answer came
  lost its own, because the other path closed the engine. The card is now left for the next opening of
  the menu, and W116 holds it.
- The bench reads the refusal of a card in the words of the engine, which have changed. It takes both.

## Limits

- No real phone, no real Firefox or Safari, no screen reader.
- On a processor, the 32-bit addresses of the module end a text of the 1.7B near 9,359 tokens, and the
  page says so only then.
- A model that the card refused stays open in the list. The reason is said, and the page goes on.
- A thought can be long: more than 3,000 tokens were seen on a question of arithmetic.
- The whole page was not run in Chrome without a card on this head, nor the block of
  [context-browser.mjs](../../../web/tests/context-browser.mjs) that changed.
- Rust 1.81, ARM64 and the WASI build run in the hosted checks of the pull request.

## On a phone

On `feature/tg-013-site-phone`. The gate of this part is open.

| Check | Result |
| :--- | :--- |
| W141 under Node: the three models offered on a phone with their warning, closed by the same limits as on a computer | Not run on the desk computer, at the word of the owner. The hosted checks of the pull request run it |
| A real phone, by the owner, on the page online | The 9B opened in Chrome, thought, and answered whole: 744 tokens in the conversation, and the page stayed open. One session. The 2B and the 4B are not told yet |

Not known: how long a text a phone holds, and whether it closes the page rather than refuse when it has
no more room. The table above records the page as it was before, when a phone opened the 1.7B alone.

## A prompt read by batches

On `feature/tg-013-site-batches`. The gate of this part is open: the owner chose to put it online first and to
try it there.

| Check | Result |
| :--- | :--- |
| W144 under Node: what the page asks of the engine, for each model, with and without the feature of the browser | Not run on the desk computer. The hosted checks of the pull request run it |
| The same answer with and without batches, on a real file | Not run, on any card |
| The proofs W76 to W78 in Chrome | Not run, as [the fifth slice](../s7-hybrid-engine/03-validation.md#left-open-by-the-fifth-slice) says |

If an answer is wrong or a model no longer opens, taking `batch` out of the page brings the former reading back.

## The thought in a drawer

| Check | Result |
| :--- | :--- |
| The tests of the page under Node, W36 and W140 included | 86 passed on the desk computer |
| One exchange written by hand on a 390 by 780 page in Chrome, its drawer open, then a screen cut to 430 as by a keyboard | The last words stay over the box. They went 99 pixels under it before the drawer came back by itself |
| [Trial of the page](../../../web/tests/site-thinking-browser.mjs) with the real 2B | Changed for the drawer, not run again |
| A real phone with its keyboard | Not run |

## Four lanes to a row

Written in the night of 2027-01-02, run that morning on the desk computer: Linux x86-64, Rust 1.100.1,
Chrome 159. A new driver waits for a restart of the computer, so its NVIDIA card did not answer. The
proofs ran on its other card, an Intel Arrow Lake, and on those made in software.

| Check | Result |
| :--- | :--- |
| Build, lints and tests of the crate of the card | 109 pass |
| The tests of the page under Node, W141 included | 87 pass |
| `check_bdd.py`, `check_layout.py`, `check_icm.py`, `check_literals.py`, `check_gpu_records.sh` | Pass |
| [The exact products](../../../crates/tacosgpu-gpu/tests/support/judge/trits.rs) over both counts, in the native program and in Chrome | Pass on the Intel card, on llvmpipe and on SwiftShader |
| [The product of a batch](../../../crates/tacosgpu-gpu/tests/support/judge/batch/product.rs) over both counts, in the same places | The bits of one token |
| The two small hybrids beside the processor, with 16 lanes, in the same places | Pass |
| The same proofs in the native program on the RTX 5070 Ti, once the computer had restarted | Pass |
| A whole hybrid with four lanes | [The real 2B answers in Chrome](#the-cache-of-a-hybrid-in-4-bits), on the Intel card |

The gain was measured on the 1.7B and the Adreno 840 alone. For the 2B, the 4B and the 9B, and for the
cards of Arm, Apple, Samsung and Imagination, four lanes are an extrapolation. The count changes the order
in which the floats of a row are added: two counts may choose another token, as they once did
[on the RTX](../../../research/prefill/ARCHITECTURE.fr.md).

The same run found a limit of the [batches](#a-prompt-read-by-batches) that are already online. On the Intel
card, natively, the recurrent memory after a batch is not to the bit the one of a token at a time: the first
word that differs does so by 18 millionths of its value with the first small hybrid, and by 0.3 with the
second. `batch-together` and both
`read-in-batches` fail there, and both `read-in-batches` pass on llvmpipe. In Chrome, on the same Intel card, all three
pass to the bit, W76 included: the page has not this gap. A branch without this change gives the
same words: it does not come from the lanes.

## The 9B on my phone, in 4 bits

On 2027-01-02, on my OnePlus 15, in Chrome, on the page that is online. I read the figures on the page.

| Page | Lanes | Cache | Tokens per second | Memory once the context is full |
| :--- | :--- | :--- | :--- | :--- |
| In the night | 16 | `f32` | 19.6 and 20 | |
| 13:08 | Not known: an older page kept by the browser | `f32` | 14.5 | 18,749 MiB |
| 13:22 | 4 | `h4` | 15.2 | 4,513 MiB |

The 9B answers in `h4` on a phone: 616 tokens of context, the first token in 733 ms. The memory is the one that
the plan gives.

The speed is not a comparison: the questions, the hour and the heat of the phone differ, and two things
changed between the first line and the last. The page goes back to sixteen lanes for the hybrids, the only
count that had given 20. The same question there will say whether the lanes were the cause.

On `feature/tg-013-hybrid-lanes`, for the [lanes](01-scope.md#four-lanes-to-a-row) and for the
[signs of a formula](01-scope.md#the-signs-of-a-formula): the 87 tests of the page pass under Node, W38 and W141 with
their new sentences. Not run: that page on a phone.

## The 27B on a computer

Written in the night of 2027-01-02, run that morning on the desk computer: Linux x86-64, Rust 1.100.1.

| Check | Result |
| :--- | :--- |
| The directory of a file past 4 GiB, natively and as 32-bit WebAssembly under Node | Pass |
| The configuration, the memory and the cache sizes of the 27B, in the same two places | Pass |
| Format and lints of the workspace, every target | Pass |
| The plan of the 27B by the crate of the card in 32-bit WebAssembly | Was left aside, asked for now: pass in the [hosted run](https://github.com/jeremienunez/tacosGPU/actions/runs/53273511950) |
| The tests of the page under Node | 87 pass. One expected the 27B to stay closed once a card is found, and now expects it open |
| The real 27B in Chrome on the RTX 5070 Ti, from the file on the disk, one question with its thought | It answers in two sentences, as asked, and stops by itself. The card counts 7,490,860,612 bytes in `f32` at the end of that answer |
| The 27B downloaded by the page | Not run. Whether Chrome gives back and keeps a download of 6 GB is not known |

That run took the module of the branch that also keeps the cache in 4 bits, and asked it for `f32`. In `f32` the whole
context would take 41,786,635,844 bytes, which no card of a laptop has: a long talk stops where the card is full, and says so.

## The cache of a hybrid in 4 bits

On 2027-01-02, on the desk computer: Linux x86-64, Rust 1.100.1, Chrome 159, its Intel Arrow Lake card, then its NVIDIA
RTX 5070 Ti Laptop card once it had restarted.

| Check | Result |
| :--- | :--- |
| The plan in Rust against the [record](../../../fixtures/hybrid/gpu_plan.tsv) of each format, and `check_gpu_records.sh` | Pass |
| Lints of the workspace, `check_bdd.py`, `check_layout.py`, `check_icm.py`, `check_literals.py` | Pass |
| The tests of the page under Node | 87 pass. The one that looks for a figure typed by hand found 8576 inside 1048576: it now compares whole numbers |
| The real 2B in Chrome on the Intel card, one question, 300 tokens in `h4` then in `f32` | The card counts 1,381,910,596 bytes for the whole context in `h4` and 6,979,610,692 in `f32`, as computed. The same 173 first tokens, then other words |
| The real 9B in Chrome on the RTX, the same question | The card counts 4,730,330,884 bytes for the whole context in `h4` and 19,657,580,292 in `f32`, as computed. The same 185 first tokens, then other words |
| The real 4B in Chrome on the RTX, the same question, in `h4` alone | It answers. The card counts 3,459,891,588 bytes for the whole context, as computed |
| The real 27B in Chrome on the RTX, the same question | It ends its answer in two sentences, as asked, in both formats. The card counts 11,932,063,300 bytes for the whole context in `h4`, as computed. The same 97 first tokens, then other words |
| The same question to the 2B with four lanes, then with sixteen, both in `h4` | The same 173 first tokens, then other words: the two best tokens are nearly equal there, and the count of lanes is enough to turn the choice |
| The real 2B on the page, [four questions](../../../web/tests/site-thinking-browser.mjs) with and without its thought, one stopped | Every step passes |
| [The whole page](../../../web/tests/site-browser.mjs) in Chrome on the RTX, with the real 1.7B that it downloads | Every step passes. The menu opens the 27B, and its figures are those of the plan |

One question does not judge the quality of `h4`.

On the Intel card, the 300 tokens of the 2B took 4.5 s with four lanes and 5.5 s with sixteen, the same in both passes of
an order 4, 16, 16, 4. Earlier that day, in one pass each, it was 5.2 s and 8.1 s. The page still asks for sixteen there.

A phone came [later that day](#the-9b-on-my-phone-in-4-bits). Not run: a conversation that fills more than a few pages.
