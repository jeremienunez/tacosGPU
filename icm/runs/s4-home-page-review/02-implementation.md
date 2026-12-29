# Scenarios and folders of the home page

- [worker.feature](../../../features/worker.feature) and its
  [Rust test](../../../crates/tacosgpu-web/tests/worker.rs) use W09.
- [site.feature](../../../features/site.feature) holds W10 to W17. The
  [Node tests](../../../web/tests/site.mjs) carry the identifiers in their
  names. The [Chrome test](../../../web/tests/site-browser.mjs) prints each
  one once its steps have passed.
- The [page](../../../web/site/page.mjs) keeps two folders, for the
  [chat](../../../web/site/chat/chat.mjs) and the
  [pictures](../../../web/site/pictures/signs.mjs). Each entry file lists its
  neighbours. Files moved with their history and split by role.
- [machine.mjs](../../../web/site/machine.mjs) validates the engine's own
  vector module. A test refuses any import from the engine folder other than
  the public `index.mjs`.
- [CONTEXT](../../../CONTEXT.md) states who owns the conversation.

```sh
python3 scripts/check_bdd.py
scripts/build_web.sh
npm ci --prefix web/site --ignore-scripts --no-audit --no-fund
npm run build --prefix web/site
npm test --prefix web/site
CHROME=/path/to/chrome node web/tests/site-browser.mjs
```
