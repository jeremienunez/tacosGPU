# Two ends for an answer

[W29](../../../features/site.feature) and its tests came first, in `50de86d`.

[turn.mjs](../../../web/site/chat/turn.mjs) now has two ways to close an
exchange. `end` shows Copy when there are words. `stop` adds the note and
Try again. [chat.mjs](../../../web/site/chat/chat.mjs) calls the second when the
reader stopped the answer. The rest of the path is the one of a typed message.
