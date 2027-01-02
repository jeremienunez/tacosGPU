#!/usr/bin/env python3
"""Record what each pinned model asks of a card: its execution plan, buffer by buffer.

    gpu_plan.py --contexts 512,1024,2048,4096,8192 --steps 8 --lanes 16
                (--write|--check) fixtures/hybrid/gpu_plan.tsv

Reads only the configuration records of fixtures/hybrid and fixtures/bonsai-1.7b. To the
contexts given it adds the one that each file declares, and it leaves out those past it.
fixtures/hybrid/GPU_PLAN.md describes the lines. Shares no code with the engine. Needs
Python 3.9 and nothing else.
"""
import argparse
import sys
from pathlib import Path

import gpu_binds
import gpu_dense
import gpu_hybrid
import gpu_pages
from hybrid_directory import read_given
from hybrid_memory import context_list

ROOT = Path(__file__).resolve().parents[1]
DENSE, HYBRID = "1.7b", ("a", "b", "2b", "4b", "9b", "27b")
# What the WebGPU standard guarantees for one binding, on every card.
GUARANTEED = 134_217_728
HEADER = ("# What each pinned model asks of a card, buffer by buffer and kernel by kernel.",
          "# Written by scripts/gpu_plan.py: do not edit by hand.",
          "# The lines and their fields are described in fixtures/hybrid/GPU_PLAN.md.")


class Plan:
    """One model: its figures, and what follows from them for a context."""

    def __init__(self, name, settings):
        self.name, self.settings = name, settings
        if name == DENSE:
            self.figures = gpu_dense.read(ROOT / "fixtures/bonsai-1.7b/configuration.tsv")
            self.kernels = gpu_dense.kernels(self.figures, settings.lanes)
            self.calls = gpu_dense.calls(self.figures, settings.lanes)
            self.place, self.blocks, self.step = gpu_dense.place(self.figures)
        else:
            path = ROOT / f"fixtures/hybrid/configuration_{name}.tsv"
            lines = path.read_text(encoding="utf-8").splitlines()
            keys, self.tensors = read_given(
                [line for line in lines if line.startswith(("key\t", "tensor\t"))])
            self.figures = gpu_hybrid.read(keys)
            self.kernels = gpu_hybrid.kernels(self.figures, settings.lanes)
            self.calls = gpu_hybrid.calls(self.figures, settings.lanes)
            self.place, self.blocks, self.step = gpu_hybrid.place(self.figures)
        self.trained = self.figures["trained_context"]
        # The largest buffer but the keys and values. These go by pieces, and the largest piece
        # is as many steps as a binding takes: what the plan asks of the card for that buffer,
        # or what every card gives when that is more.
        self.largest = max(size for _, _, _, size in self.buffers(self.trained))
        self.piece = max(self.largest, GUARANTEED) // self.place // self.step * self.step

    def buffers(self, context):
        """Every buffer but the keys and values: (part, name, how many, bytes of one)."""
        if self.name == DENSE:
            return gpu_dense.buffers(self.figures, context, self.settings.steps)
        return gpu_hybrid.buffers(self.figures, self.tensors, context, self.settings.steps)

    def fixed(self, context):
        """What a context takes before any key or value."""
        return sum(count * size for _, _, count, size in self.buffers(context))

    def whole(self, context):
        """The same with the keys and values of every place."""
        return self.fixed(context) + gpu_hybrid.rounded(context, self.step) * self.blocks * self.place

    def contexts(self):
        return sorted({c for c in self.settings.contexts if c < self.trained} | {self.trained})


def line(*fields, **named):
    return "\t".join([*map(str, fields), *(f"{name}={value}" for name, value in named.items())])


def groups_text(groups):
    return "x".join(map(str, groups)) if isinstance(groups, tuple) else str(groups)


def model_lines(plan):
    """What does not depend on the context."""
    out = [line("buffer", plan.name, name, part=part, count=count, bytes=size)
           for part, name, count, size in plan.buffers(plan.trained) if part != "context"]
    for name, (lanes, memory, bindings, constants) in plan.kernels.items():
        out.append(line("kernel", plan.name, name, lanes=lanes, memory=memory, bindings=bindings,
                        **constants))
    for part, calls in plan.calls.items():
        out.append(line("calls", plan.name, part,
                        " ".join(f"{name}@{groups_text(groups)}" for name, groups in calls)))
    out += gpu_binds.of(plan)
    axes = [axis for calls in plan.calls.values() for _, groups in calls
            for axis in (groups if isinstance(groups, tuple) else (groups,))]
    out.append(line("limits", plan.name, binding=plan.largest, groups=max(axes),
                    lanes=max(kernel[0] for kernel in plan.kernels.values()),
                    memory=max(kernel[1] for kernel in plan.kernels.values()),
                    bindings=max(kernel[2] for kernel in plan.kernels.values())))
    out.append(line("place", plan.name, bytes=plan.place, blocks=plan.blocks, step=plan.step,
                    piece=plan.piece))
    return out


def zones_line(plan, buffer, *context):
    """The rows that share a buffer and the bytes of each. Those that every block has are named
    once, without their block."""
    rows = gpu_dense.zones(plan.figures, *context or [plan.trained])[buffer]
    rows = {name.split(".", 2)[2] if name.startswith("blk.") else name: size for name, size in rows}
    return line("zones", plan.name, buffer, *context, **rows)


def context_line(plan, context):
    """What a context takes: its own buffers, then the whole without and with its text."""
    own = {name: size for part, name, _, size in plan.buffers(context) if part == "context"}
    return line("context", plan.name, context, **own, fixed=plan.fixed(context), whole=plan.whole(context))


def build(settings):
    out = [*HEADER, line("settings", contexts=",".join(map(str, settings.contexts)),
                         steps=settings.steps, lanes=settings.lanes, guaranteed=GUARANTEED)]
    for name in (DENSE, *HYBRID):
        plan = Plan(name, settings)
        out += model_lines(plan)
        out += [context_line(plan, context) for context in plan.contexts()]
        if name == DENSE:
            out += [zones_line(plan, "gains")]
            out += [zones_line(plan, "arena", context) for context in plan.contexts()]
        else:
            out += gpu_pages.lines(plan, line)
    return out


def check(path, lines):
    """Zero when the file is the record, else one with the first line that differs."""
    kept = path.read_text(encoding="utf-8").splitlines()
    for number in range(max(len(lines), len(kept))):
        want, found = (part[number] if number < len(part) else "nothing" for part in (lines, kept))
        if want != found:
            print(f"{Path(sys.argv[0]).name}: {path}: line {number + 1}\n  expected: {want}\n  found:    {found}",
                  file=sys.stderr)
            return 1
    print(f"{Path(sys.argv[0]).name}: {path} is up to date")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--contexts", type=context_list, required=True, metavar="LIST")
    for name in ("steps", "lanes"):
        parser.add_argument(f"--{name}", type=int, required=True, metavar="N")
    what = parser.add_mutually_exclusive_group(required=True)
    what.add_argument("--write", action="store_true")
    what.add_argument("--check", action="store_true")
    parser.add_argument("record", type=Path)
    options = parser.parse_args()
    lines = build(options)
    if options.check:
        return check(options.record, lines)
    options.record.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"gpu_plan.py: {len(lines)} lines for {1 + len(HYBRID)} models")
    return 0


if __name__ == "__main__":
    sys.exit(main())
