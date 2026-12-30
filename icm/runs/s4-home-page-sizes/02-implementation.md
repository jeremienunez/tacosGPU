# Laid out at full size, then scaled

- [claims.css](../../../web/site/pictures/claims.css) lays a figure out at its full
  size and scales it from its baseline. Its unit stands under it, so nothing around
  it moves and no layout runs during a movement.
- In the race a figure grows for one second, linearly, up to its share of the fastest
  speed. At any instant it is as tall as the tokens that landed, since token i lands
  at i / rate.
- The plan says 232, the tables, then 344 with the cache. No count runs between two
  values: an intermediate number would have no source.
- [figures.mjs](../../../web/site/chat/figures.mjs) writes one share for the speed, on
  the beat of its ring: one style every twelve tokens. The download writes the share
  that its loader shows.
- `--least`, in [layout.css](../../../web/site/tokens/layout.css), keeps a slow speed at
  the size of the text. Reduced motion sets it to 1: every figure is at its full size.

GSAP is not needed: the movements have a start, an end and no timeline to hold.
