"""What a condition changes in the next token, position by position, against the reference.

The sums are made in 64 bits: the losses that decide are under a thousandth, and a sum in
32 bits over the vocabulary would hide the smallest ones.
"""
import functools

import cupy as cp
import numpy as np

# Positions scored at once: each one holds the whole vocabulary twice.
AT_ONCE, THREADS = 192, 128
# same: 1 when both choose the same token. loss: the divergence of Kullback and Leibler from
# the reference, in nats. lead: share of the first token of the reference less the share of
# its second one. surprise: what the token that follows in the text costs; it is not a number
# at the last position of a text.
FIELDS = ("same", "loss", "lead", "surprise_reference", "surprise")
SOURCE = """
#define THREADS 128
#define LOWEST -3.402823466e38f
#define EACH(i) for (int i = threadIdx.x; i < width; i += THREADS)
struct Top { float first, second; int place; };

// Equal values: the smallest place wins, as in a search from the first one to the last one.
__device__ void keep(Top& top, float value, int place) {
    if (value > top.first || (value == top.first && place < top.place)) {
        top.second = top.first; top.first = value; top.place = place;
    } else if (value > top.second) top.second = value;
}

__device__ Top highest(const float* row, int width, Top* part) {
    Top top = {LOWEST, LOWEST, width};
    EACH(i) keep(top, row[i], i);
    part[threadIdx.x] = top;
    __syncthreads();
    for (int i = 0; i < THREADS; ++i) if (i != threadIdx.x) {
        keep(top, part[i].first, part[i].place);
        keep(top, part[i].second, width);
    }
    __syncthreads();
    return top;
}

extern "C" __global__ void compare(const float* known, const float* found, const long long* following,
                                   double* out, int width) {
    __shared__ Top part[THREADS];
    __shared__ double sums[THREADS][3];
    const float *x = known + (size_t)blockIdx.x * width, *y = found + (size_t)blockIdx.x * width;
    Top a = highest(x, width, part), b = highest(y, width, part);
    double whole = 0, other = 0, gap = 0;
    EACH(i) {
        double p = (double)x[i] - a.first, q = (double)y[i] - b.first, share = exp(p);
        whole += share; other += exp(q); gap += share * (p - q);
    }
    sums[threadIdx.x][0] = whole; sums[threadIdx.x][1] = other; sums[threadIdx.x][2] = gap;
    __syncthreads();
    if (threadIdx.x) return;
    for (int i = 1; i < THREADS; ++i) { whole += sums[i][0]; other += sums[i][1]; gap += sums[i][2]; }
    double* line = out + (size_t)blockIdx.x * 5;
    long long next = following[blockIdx.x];
    line[0] = a.place == b.place;
    line[1] = gap / whole - log(whole) + log(other);
    line[2] = (1 - exp((double)a.second - a.first)) / whole;
    line[3] = next < 0 ? nan("") : log(whole) - ((double)x[next] - a.first);
    line[4] = next < 0 ? nan("") : log(other) - ((double)y[next] - b.first);
}"""


@functools.lru_cache
def compare():
    return cp.RawKernel(SOURCE, "compare")


def against(reference, rows, ids, scores):
    """One line of FIELDS for each position of each text and each row of `rows`."""
    texts, count, width = reference.shape
    following = cp.concatenate([cp.asarray(ids)[:, 1:], cp.full((texts, 1), -1)], axis=1).reshape(-1)
    out = cp.empty((len(rows), texts * count, len(FIELDS)))
    for start in range(0, texts * count, AT_ONCE):
        part = slice(start, start + AT_ONCE)
        known, after = scores(reference.reshape(-1, width)[part]), following[part]
        for n, row in enumerate(rows):
            line = cp.empty((len(after), len(FIELDS)))
            compare()((len(after),), (THREADS,), (known, scores(row.reshape(-1, width)[part]), after, line,
                                                  cp.int32(known.shape[1])))
            out[n, part] = line
    return out.reshape(len(rows), texts, count, len(FIELDS)).get()


def chosen(rows, places, scores):
    """The first choice after each of these positions."""
    return scores(rows[cp.asarray(places).reshape(-1)]).argmax(-1).reshape(places.shape).get()
