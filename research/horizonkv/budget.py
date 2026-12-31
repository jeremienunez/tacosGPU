"""Bytes of each KV cache of the tiers study, and what a decode step reads with it.

For the pinned Bonsai 1.7B: 57,344 key and value numbers per position, 241,861,536 bytes
of weights read at every token (docs/WEBGPU_GENERATION.md). A cache on `b` bits with one
binary16 scale per `g` values takes `b/8 + 2/g` bytes a value, as in the edge study; the
record of HorizonKV has one scale per vector of 128.

    python3 research/horizonkv/budget.py > research/horizonkv/budget.csv

`bound` is how much faster a step could get against the 32-bit cache if reading memory
alone set its time: an upper limit, not a forecast.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tiers import EVERY, MODES  # noqa: E402

VALUES_PER_POSITION = 2 * 28 * 8 * 128
WEIGHT_BYTES = 241_861_536
CONTEXTS = (512, 2048, 8192)
SCALE_BYTES, MIB = 2, 1 << 20


def value_bytes(codec):
    """Bytes of one stored number: its bits, and its share of one binary16 scale."""
    if codec.kind == "exact":
        return 4
    return codec.bits / 8 + SCALE_BYTES / codec.group


def cache_bytes(mode, positions):
    """The positions a query reads from the near cache, then the others. A page that is
    not full yet counts as full. The means of a centred cache add one binary16 number
    per channel."""
    kept = min(positions, mode.recent + mode.first + mode.page)
    means = VALUES_PER_POSITION * SCALE_BYTES if mode.far.centred else 0
    return (VALUES_PER_POSITION * (kept * value_bytes(mode.near)
                                   + (positions - kept) * value_bytes(mode.far)) + means)


def rows():
    table = {"f32": lambda n: n * VALUES_PER_POSITION * 4,
             "f16": lambda n: n * VALUES_PER_POSITION * 2}
    for name, mode in MODES.items():
        if mode is not None:
            table[name] = lambda n, mode=mode: cache_bytes(mode, n)
    return table


def main():
    print("cache," + ",".join(f"mib_at_{n}" for n in CONTEXTS) + ","
          + ",".join(f"step_mb_at_{n}" for n in CONTEXTS) + ","
          + ",".join(f"bound_at_{n}" for n in CONTEXTS))
    table = rows()
    for name, size in table.items():
        sizes = [size(n) for n in CONTEXTS]
        steps = [WEIGHT_BYTES + s for s in sizes]
        bounds = [(WEIGHT_BYTES + table["f32"](n)) / step for n, step in zip(CONTEXTS, steps)]
        print(name + "," + ",".join(f"{s / MIB:.2f}" for s in sizes) + ","
              + ",".join(f"{s / 1e6:.1f}" for s in steps) + ","
              + ",".join(f"{b:.2f}" for b in bounds))
    assert table["kv8_g16"](512) == 31.5 * MIB, "the cache nominated by the edge study"
    assert MODES["kv8_g16"].recent == EVERY


if __name__ == '__main__':
    main()
