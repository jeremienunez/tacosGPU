# One workflow, one script

[W30](../../../features/site.feature) and its tests came first, in `6da0715`.

- [pages.yml](../../../.github/workflows/pages.yml): the build job runs the same
  steps as Home page without Chrome, then hands over the folder it tested. The
  deploy job runs on `main` only and holds the only rights to write.
- [pages_ready.sh](../../../scripts/pages_ready.sh): asks GitHub whether Pages is
  on. Without it, each push to `main` would be red until the owner turns it on.
- [site-pages.mjs](../../../web/tests/site-pages.mjs): no file of the folder
  starts like a GGUF, and the whole stays under 2 MiB.

A second build costs about a minute. In exchange, Home page keeps read rights
only and a model that is slow to download does not hold the page back.
