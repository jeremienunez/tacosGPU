#!/usr/bin/env python3
"""Record what reading known tokens by batches asks of a card, beyond the plan of one token.

    gpu_batch.py --batches 2,8,32 --tokens 2,7,8,9,32 --steps 32
                 (--write|--check) fixtures/hybrid/gpu_batch.tsv

For each hybrid model: the kernels that only a batch has, the calls of each count of tokens
and what each one is given, the rows that grow and the buffer that the host writes, the limits
to ask and the batches that cannot be. Built from the plan of one token, gpu_plan.py, with what
the shaders say of a batch copied by hand. fixtures/hybrid/GPU_BATCH.md describes the lines.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import argparse
import sys
from pathlib import Path
from types import SimpleNamespace

import gpu_batch_calls
import gpu_plan
from gpu_dense import ZONE, end
from gpu_hybrid import BEFORE, LANES, NARROW, SHARING, WORD, bits, name_of, products, rounded
from hybrid_memory import context_list

# The working rows that hold one row for each token of a batch. The scores and their shortlist
# keep one, for a batch has no score.
GROWS = ("hidden", "normed", "turned", "packed", "projected", "gates", "up", "convolved", "rates",
         "reads", "mixed", "query", "key", "value")
KEPT = ("logits", "winners")
# The words of a token that the host writes for its queries, keys and attention: as many as come
# before the tokens of a text.
PLACE = BEFORE * WORD
# The floats of a `vec2f`.
PAIR = 2
# A batch holds so many tokens or more: one token alone has the plan of one token.
FEWEST = 2
# What the language of the shaders must have for `batch_product`.
LANGUAGE = "packed_4x8_integer_dot_product"
HEADER = ("# What reading known tokens by batches asks of a card, beyond the plan of one token.",
          "# Written by scripts/gpu_batch.py: do not edit by hand.",
          "# The lines and their fields are described in fixtures/hybrid/GPU_BATCH.md.")


def kernels(f):
    """Each kernel that only a batch has: name -> (lanes, group memory in bytes, bindings,
    constants). `BATCH=batch` is the most tokens of a batch."""
    state, packet = f["state"], gpu_batch_calls.PACKET
    called = {name for runs in gpu_batch_calls.calls(f, count=2).values()
              for _, run in runs for name, _ in run}
    out = {f"pack_bytes:{width}": (NARROW, 0, 3, {"VALUES": width, "BATCH": "batch"})
           for width in f["widths"]}
    for columns, rows, add in products(f).values():
        name = "batch_" + name_of(columns, rows, add)
        if name in called:
            # A lane keeps one sum for each token of its packet.
            out[name] = (LANES, LANES * packet * WORD, 5,
                         {"COLUMNS": columns, "ROWS": rows, "ADD": add, "SHARING": SHARING,
                          "BATCH": "batch"})
    out["batch_convolution"] = (LANES, 0, 5, {"CHANNELS": f["projected"], "TAPS": f["kernel"]})
    # Two arrays of one pair of floats for each value of the state.
    out["batch_recurrence"] = (state, 2 * state * PAIR * WORD, 5, {
        "STATE": state, "KEY_HEADS": f["key_heads"], "SCALE": bits(state ** -0.5),
        "EPSILON": f["epsilon"], "VALUE_HEADS": f["value_heads"], "PROJECTED": f["projected"],
        "BATCH": "batch"})
    out["batch_next"] = (1, 0, 2, {})
    return out


def rows(plan):
    """The bytes that one token takes in each row that grows."""
    working = {name: size for part, name, _, size in plan.buffers(plan.trained) if part == "working"}
    if set(working) != {*GROWS, *KEPT}:
        raise ValueError(f"{plan.name}: working rows unknown here: {set(working) ^ {*GROWS, *KEPT}}")
    return {name: size for name, size in working.items() if name in GROWS}


def host(batch):
    """The buffer that the host writes before each batch: (zone, bytes), in order."""
    return [("count", WORD), *((f"place:{rank}", PLACE) for rank in range(batch))]


def host_line(batch):
    """The zones of the host, those of the tokens said once: their bytes, where the first one
    starts, how far apart they are and how many they are."""
    starts, at = [], 0
    for _, size in host(batch):
        starts.append(rounded(at, ZONE))
        at = starts[-1] + size
    first, stride = starts[1], starts[2] - starts[1]
    if starts[1:] != [first + rank * stride for rank in range(batch)]:
        raise ValueError(f"the zones of {batch} tokens are not evenly spaced")
    return gpu_plan.line("host", batch, count=f"{WORD}@{starts[0]}",
                         place=f"{PLACE}@{first}+{stride}x{batch}", bytes=end(host(batch)))


def slices(f):
    """The bytes of one token in each row of which the queries, keys and attention bind its part:
    the values that their shaders and `batch_product` read or write for a token."""
    values = {"query": f["mixed"], "projected": f["queries"], "key": f["keys"],
              "value": f["keys"], "mixed": f["mixed"]}
    return {name: count * WORD for name, count in values.items()}


def unaligned(f):
    """The rows where the part of the second token starts where a card may not bind it."""
    return {name: size for name, size in slices(f).items() if size % ZONE}


def limits(plan, batch):
    """What the card is asked when batches hold `batch` tokens: the most that one token or any
    batch asks."""
    every = [*plan.kernels.values(), *kernels(plan.figures).values()]
    made = [what for part in plan.calls.values() for _, what in part]
    for count in range(2, batch + 1):
        made += [what for runs in gpu_batch_calls.calls(plan.figures, count).values()
                 for _, run in runs for _, what in run]
    return {"binding": max(plan.largest, end(host(batch)), *(batch * one for one in rows(plan).values())),
            "groups": max(max(what) if isinstance(what, tuple) else what for what in made),
            "lanes": max(kernel[0] for kernel in every), "memory": max(kernel[1] for kernel in every),
            "bindings": max(kernel[2] for kernel in every)}


def written(runs, one, counted):
    """Runs of calls as a text: a run that is made for each token between brackets, followed by
    its count when `counted`."""
    out = []
    for times, run in runs:
        text = " ".join(one(name, what) for name, what in run)
        out.append(text if times == 1 else f"[{text}]" + (f"x{times}" if counted else ""))
    return " ".join(out)


def call_text(name, what):
    return f"{name}@{gpu_plan.groups_text(what)}"


def bind_text(name, bound):
    return f"{name}=" + ",".join(f"{at}:{buffer}" for at, buffer in bound.items())


def model_lines(plan, settings):
    f, line = plan.figures, gpu_plan.line
    out = [line("kernel", plan.name, name, entry=name.split(":")[0], lanes=lanes, memory=memory,
                bindings=bindings, **constants)
           for name, (lanes, memory, bindings, constants) in kernels(f).items()]
    out.append(line("slices", plan.name, **slices(f)))
    tied = "output.weight" not in plan.tensors
    out += [line("binds", plan.name, part, written(runs, bind_text, counted=False))
            for part, runs in gpu_batch_calls.binds(f, tied).items()]
    out += [line("calls", plan.name, count, part, written(runs, call_text, counted=True))
            for count in settings.tokens
            for part, runs in gpu_batch_calls.calls(f, count).items()]
    one = rows(plan)
    for batch in settings.batches:
        grown = {name: batch * size for name, size in one.items()}
        extra = sum(grown.values()) - sum(one.values()) + end(host(batch))
        out.append(line("grows", plan.name, batch, extra=extra, **grown))
        out.append(line("limits", plan.name, batch, **limits(plan, batch)))
        if unaligned(f):
            out.append(line("refused", plan.name, batch, why="alignment", **unaligned(f)))
    return out


def build(settings):
    given = {name: ",".join(map(str, getattr(settings, name))) for name in ("batches", "tokens")}
    out = [*HEADER, gpu_plan.line("settings", **given, steps=settings.steps, alignment=ZONE),
           gpu_plan.line("needs", language=LANGUAGE)]
    out += [host_line(batch) for batch in settings.batches]
    # The first family has no kernel that reads a batch.
    out += [gpu_plan.line("refused", gpu_plan.DENSE, batch, why="family") for batch in settings.batches]
    of_one = SimpleNamespace(steps=settings.steps, lanes=SHARING, contexts=[])
    for name in gpu_plan.HYBRID:
        out += model_lines(gpu_plan.Plan(name, of_one), settings)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for name in ("batches", "tokens"):
        parser.add_argument(f"--{name}", type=context_list, required=True, metavar="LIST")
    parser.add_argument("--steps", type=int, required=True, metavar="N")
    what = parser.add_mutually_exclusive_group(required=True)
    what.add_argument("--write", action="store_true")
    what.add_argument("--check", action="store_true")
    parser.add_argument("record", type=Path)
    options = parser.parse_args()
    # A batch is brought down to a submission, and a batch of one token is the plan of one token.
    if min(options.batches) < FEWEST or max(options.batches) > options.steps:
        parser.error("--batches: two tokens or more, and no more than --steps")
    if min(options.tokens) < FEWEST or max(options.tokens) > max(options.batches):
        parser.error("--tokens: two or more, and no more than the largest batch")
    lines = build(options)
    if options.check:
        return gpu_plan.check(options.record, lines)
    options.record.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"gpu_batch.py: {len(lines)} lines for {len(gpu_plan.HYBRID)} models")
    return 0


if __name__ == "__main__":
    sys.exit(main())
