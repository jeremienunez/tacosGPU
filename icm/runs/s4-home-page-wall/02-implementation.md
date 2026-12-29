# The wall, the loader and the typefaces

The [scenarios and their tests](../../../web/tests/site-wall.mjs) came first,
in `f58aa58`. The code follows in three commits.

- [wall.mjs](../../../web/site/pictures/wall.mjs) draws the README in blocks
  of sixteen bytes, eight signs high. The build writes the text to one module.
  A sign that falls inside the outline of the header mark takes its light, so
  there is no picture of the mark to keep in step.
- [layout.css](../../../web/site/tokens/layout.css) places the mark and the
  resting place of the console. The script reads the box that results. The
  position follows from what the page holds, an answer or none, in one CSS
  rule. A browser without `:has()` keeps the console up.
- [loader.mjs](../../../web/site/chat/loader.mjs) gives each of 128 signs the
  same room in a half disc. [model.mjs](../../../web/site/chat/model.mjs) now
  hands over the bytes it receives, for the direction of each sign.
  [figures.mjs](../../../web/site/chat/figures.mjs) gives one share to the
  loader and to the mark.
- The engine reports nothing while it reads the hash and starts. The loader
  then waves and shows the size of the file, never a percentage.
- Gabarito and Figtree come from Fontsource 6.0.0, with their
  [licences](../../../docs/LICENSING.md). The title takes a ninth of the room
  of the arch at most, so the page still has one breakpoint.

```sh
scripts/build_web.sh
npm ci --prefix web/site --ignore-scripts --no-audit --no-fund
npm run build --prefix web/site
npm test --prefix web/site
CHROME=/path/to/chrome node web/tests/site-browser.mjs
```
