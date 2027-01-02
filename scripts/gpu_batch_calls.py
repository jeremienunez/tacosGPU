"""The calls of a batch of known tokens, and what each one is given.

A batch reads several tokens at once. Its calls are those of one token, from gpu_hybrid.py and
gpu_binds.py, changed as the shaders of crates/tacosgpu-gpu/kernels do, which are read by hand:
- a kernel that takes the rank of its token from the second axis of the groups runs on the
  groups of one token by the count of tokens;
- `pack` gives way to `pack_bytes`, on the same axes;
- `product`, `convolution`, `recurrence` and `next` give way to the kernels of kernels/batch,
  which run once for the whole batch and read its count;
- `queries`, `keys` and the attention keep their kernels and run once for each token, on the
  rows of that token and its own words.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import gpu_binds
import gpu_hybrid
from gpu_hybrid import LANES, SHARING, groups, name_of, products

# kernels/batch/product.wgsl: the tokens of a packet, and the units of work that one group
# computes. A unit is one packet against one row of the table.
PACKET, UNITS = 8, LANES // SHARING
# The most groups that WebGPU promises along one axis on every card.
AXIS = 65_535
# Kernels that find the rank of their token in the second axis of the groups.
BY_PLACE = ("embedding", "unfold", "norm", "fold", "rates", "heads", "gate")
# Kernels that a batch runs once for each of its tokens: the queries, keys and attention.
ALONE = ("queries", "keys", "attention", *gpu_binds.SEVERAL)
# Kernels of one token whose place a batch gives to a kernel of kernels/batch.
TOGETHER = {"convolution": "batch_convolution", "recurrence": "batch_recurrence",
            "next": "batch_next"}
# The rows of which `queries`, `keys` and the attention bind the part of one token.
SLICED = ("query", "projected", "key", "value", "mixed")
# The parts of a batch, and the part of one token that each one comes from. A batch reads known
# tokens only, so its end has no score.
PARTS = {"start": "start", "recurrent": "recurrent", "attention": "attention",
         "feed_forward": "feed_forward", "end": "no_choice"}


def renamed(kernel):
    """The kernel that a batch runs for a kernel of one token."""
    sort, _, shape = kernel.partition(":")
    if sort == "pack":
        return "pack_bytes:" + shape
    if sort == "product":
        return "batch_" + kernel
    return TOGETHER.get(kernel, kernel)


def batched(kernel, one, count, rows):
    """The groups of a call in a batch of `count` tokens, from those of one token."""
    if kernel in BY_PLACE or kernel.startswith("pack:"):
        return one, count
    if kernel.startswith("product:"):
        needed = groups(rows[kernel] * groups(count, PACKET), UNITS)
        if needed > AXIS:
            raise ValueError(f"{kernel}: {needed} groups do not fit one axis")
        return needed
    return one


def runs(listed, count):
    """A list of the calls of one token, cut into the runs that a batch makes once and those
    that it makes for each of its `count` tokens: [(times, [(kernel, what)])]."""
    out = []
    for kernel, what in listed:
        times = count if kernel in ALONE else 1
        if out and out[-1][0] == times:
            out[-1][1].append((kernel, what))
        else:
            out.append((times, [(kernel, what)]))
    return out


def calls(f, count):
    """The calls of a batch of `count` tokens, part by part: runs of (kernel, groups)."""
    rows = {name_of(*shape): shape[1] for shape in products(f).values()}
    one = gpu_hybrid.calls(f)
    out = {}
    for part, source in PARTS.items():
        listed = runs(one[source], count)
        out[part] = [(times, [(renamed(kernel), batched(kernel, made, count, rows))
                              for kernel, made in run]) for times, run in listed]
    return out


def given(kernel, buffers):
    """What a call of a batch is given, from what the call of one token is: binding -> buffer.
    `@t` is the part of a row that the token of rank t has."""
    bound = dict(buffers) if isinstance(buffers, dict) else dict(enumerate(buffers))
    if kernel in ALONE:
        words = {"tokens": "batch:place@t", **{name: name + "@t" for name in SLICED}}
        return {at: words.get(name, name) for at, name in bound.items()}
    if kernel in TOGETHER or kernel.startswith("product:"):
        # The binding that follows those of one token reads how many tokens there are.
        bound[len(bound)] = "batch:count"
    return bound


def binds(f, tied):
    """The buffers of each call of a batch, part by part: runs of (kernel, binding -> buffer).
    A run that is made for each token has a count above one. The part `pieces` stands in place
    of the attention of each token when the text holds several pieces."""
    one, calls_of_one = gpu_binds.hybrid(f, tied), gpu_hybrid.calls(f)
    sources = {**PARTS, gpu_binds.PIECES: gpu_binds.PIECES}
    out = {}
    for part, source in sources.items():
        names = gpu_binds.SEVERAL if source == gpu_binds.PIECES else [
            kernel for kernel, _ in calls_of_one[source]]
        listed = list(zip(names, one[source]))
        # Only the counts differ between two batches: any count above one makes the same runs.
        out[part] = [(times, [(renamed(kernel), given(kernel, buffers)) for kernel, buffers in run])
                     for times, run in runs(listed, count=2)]
    return out
