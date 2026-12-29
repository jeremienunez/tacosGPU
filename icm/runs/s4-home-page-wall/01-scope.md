# TG-010 · Wall, loader and typefaces of the home page, for PR #63

The owner tried [the composition](../s4-home-page-composition/04-delivery.md),
then chose three additions among the drafts of one evening. Reviewed at
`5ce834c`, for US-08, US-10 and US-13. The scenarios and their tests are
written first, and fail before the code.

- **Wall.** The first hero that the owner liked stands behind the console:
  the README in signs, with the mark around the arch. The console waits low on
  a first visit, then rises with the first answer while the wall steps back.
  [W22](../../../features/site.feature).
- **Loader.** 128 signs in eight rings, one for 1.85 MiB of the file, filled
  by the bytes that arrive. The mark on the wall lights by the same share. No
  percentage while the engine checks the file and starts, because it reports
  none. [W23](../../../features/site.feature).
- **Typefaces.** Gabarito for titles and figures, Figtree for text, under
  OFL-1.1, in place of Jost and DM Sans. DM Mono stays for code. The images of
  the README keep [Jost](../../../docs/assets/readme/ASSETS.md).
  [W24](../../../features/site.feature).

[W18](../../../features/site.feature) still holds: scripts read the resolved
layout, and the page keeps one breakpoint. No change to the engine, its API,
the model menu or the claims. The chat box inside the arch is being redrawn
apart and waits for the owner. Nothing is deployed.
