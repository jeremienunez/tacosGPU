# Three small causes

[W31 to W33](../../../features/site.feature) and their tests came first, in
`30fbee2`.

- [chat.mjs](../../../web/site/chat/chat.mjs) follows the last line once more
  after the buttons appear. A reader who has scrolled up is still left alone.
- [layout.css](../../../web/site/tokens/layout.css) gives the wall its own
  height, `--ground`, the tallest screen. The console keeps `--screen`.
- [build.mjs](../../../web/site/build.mjs) writes `LICENSE.txt` and
  `THIRD_PARTY_NOTICES.txt` in the page folder. The files of the repository and
  of the modules keep their names.

The owner then asked for the page in the [README](../../../README.md).
[W34](../../../features/site.feature) and its test came first. The link stands
under the summary, before the first command, and says what the page downloads.
