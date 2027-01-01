# What the conversation of the hybrid models adds

| Part | What it holds |
| :--- | :--- |
| [layout.rs](../../../crates/tacosgpu-core/src/conversation/layout.rs) | one constant card for each template. The writer, the checks and the reading of an answer follow the card, and none of them names a template |
| [accept.rs](../../../crates/tacosgpu-core/src/conversation/accept.rs) | the refusals of a conversation, before anything is written |
| [reply.rs](../../../crates/tacosgpu-core/src/conversation/reply.rs) | `ReplyOut`: what the model writes, in pieces that are thinking or answer |
| [prompt.rs](../../../crates/tacosgpu-web/src/prompt.rs) | the request of a page, with the thinking of each past answer and `think` |
| [index.mjs](../../../web/index.mjs), [worker.mjs](../../../web/worker.mjs) | `think`, `model.thinks`, the `part` of each token, and `thinking` beside `text` in a result |
| [reference_chat.cpp](../../../reference/reference_chat.cpp), [reference_thinking.py](../../../scripts/reference_thinking.py) | the program that asks llama.cpp for the tokens, and the record of the two hybrid templates |

Three choices:

- **Two fields for each answer.** The engine always gives the template the text and the thinking of
  a past answer, empty or not. A tag that a model writes in its answer stays text, and never cuts it.
- **One way to read an answer.** The first `</think>` that comes while the model thinks is the
  boundary. Nothing after it opens the thinking again.
- **The thinking opens at every answer** as long as it is asked. The block left open is the end of
  the prompt and belongs to no message, so nothing of it is kept from one turn to the next.

[The guide](../../../docs/TEXT.md#the-hybrid-files) holds the layout of each template, and
[the page of the web module](../../../docs/WEB.md) its API.

## The command line

| Part | What it holds |
| :--- | :--- |
| [turns.rs](../../../crates/tacosgpu-cli/src/turns.rs) | `--turns`: a conversation read line by line, one message a line, each fault told by its line and never quoted |
| [table.rs](../../../crates/tacosgpu-core/src/settings/table.rs) | the two settings, `turns` and `think`, in the same table as the others |
| [output.rs](../../../crates/tacosgpu-cli/src/output.rs) | the answer on stdout and the thinking on stderr, each as it comes |
| [same_conversation.rs](../../../crates/tacosgpu-cli/tests/same_conversation.rs) | the command and the web module held to one conversation, with the prompt of llama.cpp |

The command keeps nothing between two runs. A caller gives the earlier turns again, with their thinking,
and the template keeps or drops it.
