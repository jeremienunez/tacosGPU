"""Comparison of freshly computed reference outputs with the recorded file.

Two ways: the same lines, for the architecture that wrote the file; or the
same token ids with logits within the tolerances of reference_rows.py, for
another architecture. Used by reference_outputs.py.
"""
import sys

import reference_rows


def require(condition, message):
    if not condition:
        sys.exit(f"reference_outputs.py: {message}")


def kind(line):
    return line.split("\t", 1)[0]


def of_kind(lines, wanted):
    return [line for line in lines if kind(line) == wanted]


class RowDifferences:
    """What separates fresh rows of logits from the recorded ones."""

    def __init__(self, committed):
        self.recorded = {(fields[1], fields[2]): fields[4:] for fields in
                         (line.split("\t") for line in of_kind(committed, "row"))}
        self.messages, self.farthest, self.where, self.spread = [], 0.0, "no row", 0.0

    def add(self, name, position, row, fresh):
        """One fresh row and its summary, to compare with the recorded summary."""
        recorded = self.recorded.get((name, str(position)))
        if recorded is None:
            return
        place = f"{name}, position {position}"
        gap, spread = reference_rows.gaps(recorded, row, fresh)
        if gap > self.farthest:
            self.farthest, self.where = gap, place
        self.spread = max(self.spread, spread)
        self.messages += [f"{place}: {difference}" for difference in
                          reference_rows.differences(recorded, row, fresh)]


def first_difference(theirs, ours):
    different = [pair for pair in zip(theirs, ours) if pair[0] != pair[1]]
    return "" if len(theirs) == len(ours) and not different else (
        f"{len(ours)} lines instead of {len(theirs)}; first difference:\n"
        + "\n".join(different[0] if different else []))


def check(committed, fresh, rows, exact):
    if exact:
        require(not first_difference(committed, fresh), first_difference(committed, fresh))
        print(f"Reference outputs reproduced: {len(fresh)} lines identical.")
        return
    # Another architecture: the integers must agree, the logits nearly.
    for wanted in ("model", "tokens", "added"):
        difference = first_difference(of_kind(committed, wanted), of_kind(fresh, wanted))
        require(not difference, f"'{wanted}' lines differ: {difference}")
    positions = [line.split("\t")[1:4] for line in of_kind(fresh, "row")]
    require(positions == [line.split("\t")[1:4] for line in of_kind(committed, "row")],
            "the rows are not those of the recorded file")
    logit, row = reference_rows.TOLERANCE, reference_rows.ROW_TOLERANCE
    require(not rows.messages, f"{len(rows.messages)} differences over the tolerance, {logit} "
            f"on a logit and {row} on a mean or a deviation:\n" + "\n".join(rows.messages[:20]))
    digests = of_kind(fresh, "digest")
    print(f"Reference outputs reproduced: token ids identical, {len(positions)} rows of logits "
          f"within {logit}, their mean and deviation within {row}. Largest difference on a "
          f"recorded logit: {rows.farthest:.3g} ({rows.where}); on a mean or a deviation: "
          f"{rows.spread:.3g}. {len(set(committed) & set(digests))} of {len(digests)} prompts "
          "identical bit for bit.")
