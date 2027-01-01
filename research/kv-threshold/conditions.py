"""The conditions of the trials: what is rounded, and how, in the cache and before a product."""
from collections import namedtuple

from formats import EXACT, HALF, Format

PAGE, WIDE = 16, 64
# page: positions of the page that is being written, read exact until it is full.
# activation: group of the 8-bit rounding of what enters a product, 0 for none.
Condition = namedtuple("Condition", "name keys values page activation", defaults=(0, 0))

REFERENCE = Condition("f32", EXACT, EXACT)
# What the engine already ships or already accepts: the yardsticks.
YARDSTICKS = (Condition("a8", EXACT, EXACT, activation=32), Condition("kv16", HALF, HALF))


def paged(bits, page=PAGE):
    """One scale for a channel and a page of positions."""
    return Format(bits, page=page)


def grouped(bits, group=16):
    """One scale for a few channels of one position."""
    return Format(bits, group)


# The caches that earlier studies recorded, and the forms that the reference runtime uses.
KNOWN = (Condition("kv8_g32", grouped(8, 32), grouped(8, 32)),
         Condition("kv8_g16", grouped(8), grouped(8)),
         Condition("kv4_g32", grouped(4, 32), grouped(4, 32)))
# The candidates: keys by page, values by page or by group.
PAGES = (Condition("k8p_v8p", paged(8), paged(8), PAGE),
         Condition("k8p64_v8p64", paged(8, WIDE), paged(8, WIDE), WIDE),
         Condition("k6p_v6p", paged(6), paged(6), PAGE),
         Condition("k6p_v6g", paged(6), grouped(6), PAGE),
         Condition("k6p_v4g", paged(6), grouped(4), PAGE),
         Condition("k4p_v4g", paged(4), grouped(4), PAGE))
CANDIDATES = (*YARDSTICKS, *KNOWN, *PAGES)
