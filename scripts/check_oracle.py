#!/usr/bin/env python3
"""Independent mathematical cross-check of the algorithm; NOT a Rust test run."""
import random

def dot_ref(w, a):
    return sum(x * y for x, y in zip(w, a))

def dot_planes(w, a, binary):
    planes = [
        sum(((x & 255) >> p & 1) << i for i, x in enumerate(a))
        for p in range(8)
    ]
    positive = sum((x == 1) << i for i, x in enumerate(w))
    negative = 0 if binary else sum((x == -1) << i for i, x in enumerate(w))
    result = sum(
        ((plane & positive).bit_count() - (plane & negative).bit_count())
        * (-128 if p == 7 else 1 << p)
        for p, plane in enumerate(planes)
    )
    return 2 * result - sum(a) if binary else result

count = 0
for binary in (True, False):
    for w in (-1, 0, 1):
        if binary and w == 0:
            continue
        for a in range(-128, 128):
            assert dot_planes([w], [a], binary) == w * a
            count += 1
rng = random.Random(0x7d13_af36)
for binary in (True, False):
    for n in range(1, 33):
        for _ in range(100):
            w = rng.choices([-1, 1] if binary else [-1, 0, 1], k=n)
            a = [rng.randrange(-128, 128) for _ in range(n)]
            assert dot_ref(w, a) == dot_planes(w, a, binary)
            count += 1
assert dot_ref([1, -1, 1, -1, 1], [-128, 127, -1, 0, 1]) == -255
assert dot_ref([1, 0, -1, 1, 0], [-128, 127, -1, 0, 1]) == -127
assert .5 * dot_ref([1,-1,1,-1,1], [1,2,-3,4,.5]) == -3.75
assert 2 * dot_ref([-1,1,-1,1,-1], [1,2,-3,4,.5]) == 15
assert .25 * dot_ref([1,0,-1,1,0], [2,3,4,-2,7]) == -1
print(f"Independent Python oracle: {count} signed/block cases + 5 golden expectations passed.")
