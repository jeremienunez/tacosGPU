# Console, claims and tokens of the home page

- [tokens/](../../../web/site/tokens/theme.css) holds every colour, size,
  duration and typeface in three tiers. [site-tokens.mjs](../../../web/tests/site-tokens.mjs)
  is W18 and runs with the page tests.
- [chat/](../../../web/site/chat/chat.mjs) keeps the model, dialogue and
  engine. [figures.mjs](../../../web/site/chat/figures.mjs) moves one set of
  figures to the current answer. [rings.mjs](../../../web/site/chat/rings.mjs)
  reads its radius and room from the resolved style, so the layout has one
  source. [follow.mjs](../../../web/site/chat/follow.mjs) keeps the last line
  above the message field until the reader scrolls away.
- [engine.mjs](../../../web/site/chat/engine.mjs) describes the path that
  opened: the INT8 plan then the reported buffers under 384 MiB on WebGPU,
  the file and its cache in ordinary memory otherwise.
- [claims.mjs](../../../web/site/pictures/claims.mjs) draws the four claims.
  Token *i* lands at *i* / rate, so each lane plays at its measured speed.
  Timings are set from the script because the content policy refuses style
  attributes.
- [models.mjs](../../../web/site/models.mjs) holds the four models of the
  [scaling study](../../../research/scaling/README.md) and the pick of Auto.
  The owner asked for this menu during the run. [picker.mjs](../../../web/site/chat/picker.mjs)
  draws it and keeps the choice.
- The page has one breakpoint, 1,080 px. Below it the margin has no room and
  the figures follow the answer.

```sh
scripts/build_web.sh
npm ci --prefix web/site --ignore-scripts --no-audit --no-fund
npm run build --prefix web/site
npm test --prefix web/site
CHROME=/path/to/chrome node web/tests/site-browser.mjs
```
