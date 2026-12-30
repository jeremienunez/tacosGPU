# One box, two views

- [full.mjs](../../../web/site/chat/full.mjs) adds one step to the history when the
  chat opens, so the button, Escape and the back button of a phone share one way
  out. The document does not move: a download or an answer goes on. The rest of
  the page is inert meanwhile. The visual viewport gives the height above a
  keyboard.
- Writing opens it, focus alone does not: going through the page with Tab would
  otherwise change the whole screen. On a touch screen the end of an answer
  leaves the field alone, or its keyboard would cover the answer.
- [menus.mjs](../../../web/site/chat/menus.mjs) uses radio buttons outside the
  form, where Enter would send the message.
- [reasoning.mjs](../../../web/site/chat/reasoning.mjs) turns a mode into a system
  message. [dialogue.mjs](../../../web/site/chat/dialogue.mjs) puts it in front of
  each request and never among the turns, so a full window drops exchanges only.
- [engine.mjs](../../../web/site/chat/engine.mjs) merges what a model announces in
  `can` over today's limits. [WEB.md](../../../docs/WEB.md#what-an-engine-can-announce)
  describes it.
- [writing.mjs](../../../web/site/chat/writing.mjs) holds one answer on its way,
  its thought and its times, out of [chat.mjs](../../../web/site/chat/chat.mjs).
- Every bend of the chat is one [token](../../../web/site/tokens/layout.css),
  `--bubble`. The band around the box follows it.

The local file and the saved model moved into the model menu. The four nested
arches and the signs over the field are gone: they stood beside the words that a
visitor has to read.
