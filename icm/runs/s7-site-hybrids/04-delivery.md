# The home page opens the 2B, the 4B and the 9B, delivery · 2027-01-01

Delivered from `feature/tg-013-site-hybrids`, which holds
[the conversation of the hybrid models](../s7-hybrid-conversation/04-delivery.md). What each part holds
is in [the implementation](02-implementation.md), and what was run in [the validation](03-validation.md).

For a caller of the web module: on a processor the context is no longer taken at the creation. A
machine without room ends the answer with `stop: "memory"`, and `account.memory` gives the bytes held.

Once in `main`, the [Pages workflow](../../../docs/WEB.md#put-it-online) builds the page and puts it
online by itself.

## Next

The command line holds the same conversation, on `feature/tg-013-conversation-command`. The three
larger models are [offered on a phone](01-scope.md#on-a-phone): what one does with them is to be written
in [the validation](03-validation.md#on-a-phone).
