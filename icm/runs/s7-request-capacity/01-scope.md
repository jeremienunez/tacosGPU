# TG-013 · The page takes no more of a request than its context can hold

Third correction of [pull request 73](https://github.com/jeremienunez/tacosGPU/pull/73), on
`correction/tg-013-web-context/pr-73-03` from `41a9091`. A review of 2026-12-31 found that the
page encodes and transfers a whole request before the worker refuses its size: at 512 tokens
the engine takes 68,096 bytes, and the page still sent 1,048,576 of a text and 1,053,696 of a
conversation. The memory that the page takes followed the size of what it was given.

Acceptance, [W99 and W100](../../../features/worker.feature):

- The worker gives the page, with its answer to the creation, the bytes that the engine
  counted for the context. No number is written in the page.
- A text or a conversation past that count is refused with `InvalidPrompt`: nothing is sent,
  and the page never takes more than that count to encode.
- A text past 65,536 bytes is taken by a context that holds it. After a refusal the module
  serves the next request, with the tokens of the command line.
- The WebGPU variant still generates on a physical card: the worker changes.

Outside: the other findings of that review, each in its own correction.
