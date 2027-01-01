"""The memory of a recurrent block, moved along a whole text on the graphics card.

Head `h` of text `m` holds a square of numbers. Its columns do not mix, so a thread carries
one column from the first position to the last. A launch covers STEPS positions and leaves
the columns in the memory of the card: the screen is never blocked.
"""
import functools

import cupy as cp

STEPS = 1024
SOURCE = """
extern "C" __global__ void carry(const float* keys, const float* queries, const float* values,
        const float* decay, const float* write, float* cells, float* out,
        int first, int last, int count, int heads, int groups) {
    // One block of threads for each head of each text, one thread for each column.
    int column = threadIdx.x, head = blockIdx.x % heads, text = blockIdx.x / heads;
    int group = head % groups;
    float m[SIZE];
    float* kept = cells + ((size_t)(text * heads + head) * SIZE + column) * SIZE;
    for (int i = 0; i < SIZE; ++i) m[i] = kept[i];
    for (int t = first; t < last; ++t) {
        size_t row = (size_t)text * count + t;
        const float* k = keys + (row * groups + group) * SIZE;
        const float* q = queries + (row * groups + group) * SIZE;
        float fade = decay[row * heads + head], found = 0, seen = 0;
        for (int i = 0; i < SIZE; ++i) { m[i] *= fade; found += m[i] * k[i]; }
        size_t at = (row * heads + head) * SIZE + column;
        float error = write[row * heads + head] * (values[at] - found);
        for (int i = 0; i < SIZE; ++i) { m[i] += k[i] * error; seen += m[i] * q[i]; }
        out[at] = seen;
    }
    for (int i = 0; i < SIZE; ++i) kept[i] = m[i];
}"""


@functools.lru_cache
def kernel(size):
    return cp.RawKernel(f"#define SIZE {size}\n{SOURCE}", "carry")


def carried(keys, queries, values, decay, write):
    """The reading of each head at each position, before its scale.

    `keys`, `queries`: (texts, positions, groups, size). `values`: (texts, positions, heads,
    size). `decay`, `write`: (texts, positions, heads)."""
    texts, count, groups, size = keys.shape
    heads = values.shape[2]
    cells = cp.zeros((texts, heads, size, size), "f")
    out = cp.empty_like(values)
    parts = [cp.ascontiguousarray(part, "f") for part in (keys, queries, values, decay, write)]
    for first in range(0, count, STEPS):
        last = min(first + STEPS, count)
        kernel(size)((texts * heads,), (size,), (*parts, cells, out, *map(cp.int32, (first, last, count, heads, groups))))
    return out
