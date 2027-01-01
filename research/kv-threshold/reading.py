"""An attention that reads a rounded cache, for a whole text at once.

The page that is being written stays exact: a page is rounded when it is full, so the
query at position t reads its own page exact and every earlier page rounded. A format
without pages rounds each position when it is written, its own position included.
"""
import functools

import cupy as cp

from formats import EXACT, rounded

# Largest number of scores held at once. The text is read in slices under it.
SCORES = 1 << 27
THREADS = 128
# One block of threads for each row of scores. The row becomes the shares of the positions
# that its query reads, and zero after them. With a page, the scores of the own page come
# from `own`, and the shares of that page go back there: the row keeps a zero in their place.
SOURCE = """
#define THREADS 128
#define LOWEST -3.402823466e38f
#define EACH(i, from, to) for (int i = (from) + threadIdx.x; i < (to); i += THREADS)
extern "C" __global__ void soften(float* scores, float* own, int rows, int width, int first,
                                  int page, int padded, float scale) {
    __shared__ float part[THREADS];
    int row = blockIdx.x % rows, head = blockIdx.x / rows, last = first + row + 1;
    int near = page ? (first + row) / page * page : last;
    float* line = scores + (size_t)blockIdx.x * width;
    float* mine = own + ((size_t)head * padded + row) * page;
    float top = LOWEST, sum = 0;
    EACH(i, 0, near) top = fmaxf(top, line[i]);
    EACH(i, near, last) top = fmaxf(top, mine[i - near]);
    part[threadIdx.x] = top;
    __syncthreads();
    for (int i = 0; i < THREADS; ++i) top = fmaxf(top, part[i]);
    __syncthreads();
    EACH(i, 0, near) sum += line[i] = expf((line[i] - top) * scale);
    EACH(i, near, last) sum += mine[i - near] = expf((mine[i - near] - top) * scale);
    part[threadIdx.x] = sum;
    __syncthreads();
    sum = 0;
    for (int i = 0; i < THREADS; ++i) sum += part[i];
    EACH(i, 0, near) line[i] /= sum;
    EACH(i, near, width) line[i] = 0;
    EACH(i, near, near + page) mine[i - near] = i < last ? mine[i - near] / sum : 0;
}"""


@functools.lru_cache
def soften():
    return cp.RawKernel(SOURCE, "soften")


def mixed(q, k, v, keys, values, page):
    """`q` is (texts, query heads, positions, size); `k`, `v` have the shared heads."""
    texts, heads, count, size = q.shape
    groups, share = k.shape[1], heads // k.shape[1]
    far_k, far_v = rounded(k, keys), rounded(v, values)
    page = 0 if keys == EXACT and values == EXACT else page
    unit = page or 1
    width = max(unit, min(count, SCORES // (texts * heads * count)) // unit * unit)
    out = cp.empty_like(q)
    for start in range(0, count, width):
        end = min(start + width, count)
        rows = end - start
        asked = q[:, :, start:end].reshape(texts, groups, share * rows, size)
        scores = cp.ascontiguousarray(asked @ far_k[:, :, :end].swapaxes(-1, -2))
        own, padded = cp.zeros(1, "f"), 0
        if page:
            # The own page of each query, read from the exact cache. The last page may be short:
            # its missing lines are repeats, which no query reads and nothing keeps.
            padded = -(-rows // page) * page
            at = cp.minimum(cp.arange(padded), rows - 1).reshape(-1, page)
            mine = asked.reshape(texts, groups, share, rows, size)[:, :, :, at]
            own = cp.ascontiguousarray(mine @ k[:, :, start:end][:, :, at][:, :, None].swapaxes(-1, -2))
        soften()((texts * heads * rows,), (THREADS,), (scores, own, cp.int32(rows), cp.int32(end), cp.int32(start),
                 cp.int32(page), cp.int32(padded), cp.float32(size ** -0.5)))
        read = (scores @ far_v[:, :, :end]).reshape(texts, groups, share, rows, size)
        if page:
            near = own @ v[:, :, start:end][:, :, at][:, :, None]
            read += near.reshape(texts, groups, share, padded, size)[:, :, :, :rows]
        out[:, :, start:end] = read.reshape(texts, heads, rows, size)
    return out
