# The bound goes to the page, and the page encodes once

The tests come first, in `d0cf33b`; the correction is `0e5a12f`; `db543e1` names the scenarios and adds the case to the Chrome test.

- `web/worker.mjs`: the message `ready` carries `room`, what the engine counted at the
  creation. The worker still checks a request itself.
- `web/index.mjs`: `encoded` refuses a request whose least size passes `room`, one byte for
  each unit of the length of a text and the header of each message, before it allocates. It
  then encodes with `encodeInto` in one buffer of at most `room` bytes, and refuses a text
  that does not fit in it. A conversation has no buffer for each message any more.

`Bonsai` gains no property: `room` stays between the page and its worker.

| Tests | On the code of `41a9091` |
| :--- | :--- |
| `web/tests/request.mjs`, 4 tests | fail: the page encodes and sends everything |
| `web/tests/module.mjs` and `context.mjs`, 5 tests of the worker | fail: `ready` says nothing of what a request may send |

The buffer may be larger than the text that it holds, never larger than `room`: it is given
to the worker whole, and the worker reads the bytes of the request only.
