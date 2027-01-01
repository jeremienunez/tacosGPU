# The conversation of the hybrid models, checks · 2027-01-01

On the desk computer, Linux x86-64, on the code of `6075bc8`. Merging `main` at `a62eefc` into it
changes no crate and nothing that the module runs; X10 was run after it.
The reference is llama.cpp at `30256a2`. This is no bench: no speed is recorded.

| Check | Result |
| :--- | :--- |
| X11 to X13, small vocabulary and the four published files | Pass. 60 conversations, each with the thinking asked, refused and not chosen: 55 have the tokens of llama.cpp, and the 5 that the template refuses are refused |
| X03 to X05 and X10, the conversation of the 1.7B | Pass, X10 with the pinned file |
| Conversations drawn at random, by a reviewer who did not write the code | 1,001 of 1,001 that the engine writes for the 2B have the tokens of llama.cpp, on `6075bc8`. The 318 others end with an answer, and are refused |
| The same, before the last correction | 12,391 for the four files, and 6,551 for the 1.7B against the code of before: no difference |
| Two real answers of the 2B, one with a `<think>` in its text | The text and the thinking that the server of llama.cpp gives |
| Web module built as WebAssembly, [module.mjs](../../../web/tests/module.mjs) | 48 of 48 pass |
| The 2B, the 4B and the 9B in Chrome, on an NVIDIA RTX 5070 Ti Laptop card | Each answers directly. The 2B and the 4B answer after their thinking too, and the 2B thinks at four questions in a row. The thinking of the 9B comes apart, and was stopped after 249 tokens |
| The [hosted checks](https://github.com/jeremienunez/tacosGPU/actions/runs/53197383776) of `6075bc8` | Pass, with [the tests of the hybrid models](https://github.com/jeremienunez/tacosGPU/actions/runs/53197383736) |

## What the review changed

The first version read every `<think>` of an answer as the start of a thought. Asked for a function
that removes such a block, the 2B writes the tag in its code: the end of its answer went to the
thinking, and the next turn lost it. The reviewer replayed the real tokens. X03 to X05 and X11 to
X13 fail on that version and pass on the corrected one.

Faults planted by the reviewer: 37 in the core, 13 in the Rust of the web module, 15 in the page and
the worker, then 8 on the corrected lines. Those that no test saw and that could reach a user have a
test now, but for one: a wrong `thinks` in the module is only seen with a published file.

## Limits

- The records of the hybrid files are written on the desk computer. No hosted run has these files.
- On the 1.7B, a question written as the answer of a tool counts as a question. Its template says
  otherwise, and [the guide](../../../docs/TEXT.md#what-the-template-writes) tells it.
- The level of reasoning of the 27B is the one that its template writes. Nobody can choose it yet.
- The 27B is held to its tokens, and was not run in a browser.
- A thinking may be long: more than 3,000 tokens were seen on a question of arithmetic. Nothing cuts
  it but the quota, the end of the context or the person.

## The command line

On `feature/tg-013-conversation-command`, with the home page merged into it.

| Check | Result |
| :--- | :--- |
| The tests of the core, the command and the web module, clippy on the whole workspace | Pass, L20 and W138 among them |
| [W138](../../../crates/tacosgpu-cli/tests/same_conversation.rs), on a small model written in memory | The command and the web module give the same tokens, the same answer and the same end |
| The real 2B, a conversation of two turns with a past thinking | The command on the processor and the web module in Chrome on an NVIDIA card give the same tokens, with the thinking asked, 12 of 12, and refused, the whole answer |
| The tests that need the published 1.7B, L20 among them | Pass |

Faults planted in the reading of the lines, in the choice of the thinking and in the two outputs: one was
seen by no test, and has its own now.

Not run: the 4B, the 9B and the 27B by the command, and `--turns` on a card without a browser with a
real model. The plan does not count all that `--turns` reads: [the guide](../../../docs/CLI.md#hybrid-files) says what.
