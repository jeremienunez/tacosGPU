# The chat box, in folds, arches and signs

The [scenarios](../../../features/site.feature) and their tests came first, in
`b02ce7b`.

- [weaves.mjs](../../../web/site/chat/weaves.mjs) draws every sign of the box:
  the answer, the folded exchange, the question being read, the message being
  typed and the four arches. The room in columns comes from
  [layout.css](../../../web/site/tokens/layout.css).
- [turn.mjs](../../../web/site/chat/turn.mjs) keeps the text as text and puts
  the signs under it, hidden from a screen reader. An exchange that is over
  keeps one row of its first bytes.
- [controls.mjs](../../../web/site/chat/controls.mjs) says what can be used in
  each state. When the field closes, the focus goes to Stop. A key that is
  still down does not stop the answer. The log is busy until the answer is whole.
- [box.css](../../../web/site/chat/box.css) is a file of its own. Its colours
  are roles of the [theme](../../../web/site/tokens/theme.css): `--fold` for a
  tab that is asked, the copper tone for the band, ink for Stop and for failures.
- [rings.mjs](../../../web/site/chat/rings.mjs) paints the gap between the last
  ring and the paper, so that a tab passes under the arch.
- The menu stays a native `select` with its label. Its reason describes it.
- [site-motion.mjs](../../../web/tests/site-motion.mjs) holds the clock of each
  animation, half way then at its end. It depends on no timer.

Before the push, the built page was drawn at seven widths, 1,920 to 360 px, in
four states with a static renderer. No box left the page. The renderer has no
script and no sticky position: Chrome decides, in the workflow.
