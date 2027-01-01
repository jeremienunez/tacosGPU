# TG-013 · The conversation of the hybrid models, with their thinking

Today the engine writes the conversation of the 1.7B alone. The 2B, 4B, 9B and 27B files take a
plain text: their chat templates are not among those that the engine knows. This run teaches it
these two templates, and the thinking that they open.

On `feature/tg-013-hybrid-conversation` from `e5c6ea7`: the core, then the web module. The command
line follows on `feature/tg-013-conversation-command`, with L20 and W138. It was cut from this
branch so that the page could open the models first.

## The core and the command line

1. The engine still runs no template. It knows three by the SHA-256 of their text: the one of the
   1.7B, one that the 2B, 4B and 9B files share, and the one of the 27B. Any other keeps the
   conversation closed, with the reason (L14).
2. One setting, `think`: asked, refused, or not chosen. Not chosen, the template decides by
   itself. A model whose template has no such mode refuses to be asked, by the name of the setting,
   before any weight is read.
3. An answer carries its thinking apart from its text. In the next turn the thinking is kept or
   dropped as the template does.
4. What the model writes comes out in pieces, each said to be thinking or answer, also when the
   quota cuts the thinking. No marker is in a piece.
5. The ids are those of llama.cpp at `30256a2`, the revision of the hybrid files, for
   conversations with and without a system message, of one turn and of several, with typed markers,
   with the thinking asked, refused and not chosen. One other id keeps the conversation of that
   file closed.

A marker that a person types stays ordinary text, as for the 1.7B. The server of llama.cpp reads it
as a marker. The reference is then the same program on the same file, whose own markers are written
otherwise.

Acceptance: X11, X12 and X13 of [text.feature](../../../features/text.feature), L20 of
[cli.feature](../../../features/cli.feature). L14, L15 and L18 stay true: an unknown template stays
closed, and the 1.7B gives its earlier outputs, byte for byte.

| Refusal | Reason given |
| :--- | :--- |
| thinking asked of a model whose template has no such mode | the name of the setting, and that the template has no thinking |
| no message that is a question | that the template wants one |
| a system message that is not the first one | its place |

Two refusals of the first scope are gone. An answer always has two fields, its text and its
thinking, which may be empty: the templates then cut nothing, and the 1.7B leaves out what another
model thought, as its own template does.

## The web module

The same setting and the same pieces, in the worker. Acceptance: W138 of
[worker.feature](../../../features/worker.feature).

Outside: tools, pictures, the level of reasoning of the 27B, which takes `xhigh` by itself, and the
page of the site. No speed is claimed, and no text is generated to compare ids.
