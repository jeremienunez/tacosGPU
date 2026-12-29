# Two buttons under the last answer

The [scenario W29](../../../features/site.feature) and its tests came first, in
`d92c9c0`.

- [copy.mjs](../../../web/site/copy.mjs) holds what the page already did for its
  commands: write to the clipboard, or select the text when it is refused. Both
  buttons now use it.
- [turn.mjs](../../../web/site/chat/turn.mjs) gives each exchange its buttons
  when the answer ends. The style sheet hides them once the exchange is over, so
  they come back if the next one is taken away.
- [controls.mjs](../../../web/site/chat/controls.mjs) listens on the log. Try
  again uses the same path as a typed message, with the draft kept.
- The buttons are out of the live region: a screen reader hears the answer, and
  the status says what was copied.
