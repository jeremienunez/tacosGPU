"""The passes of one series: their roles, the reduced series, and the time left to its engine.

The engine of a series may run for `series.max_seconds`. Each pass spends its own time,
and what is left is judged again after each pass: nothing is estimated once for all."""

FIRST = "first_after_install"
OVER = "even the reduced series exceeds series.max_seconds"


def roles(series, fresh, reduced):
    size = "reduced_" if reduced else ""
    first = [FIRST] if fresh and series["discard_first_after_install"] else []
    return first + ["warmup"] * series[size + "warmups"] + ["measure"] * series[size + "measures"]


def shortened(series, done):
    """What the reduced series still asks once the roles of `done` are run. A warm-up comes
    only before the first measure."""
    measures = done.count("measure")
    warmups = 0 if measures else max(series["reduced_warmups"] - done.count("warmup"), 0)
    return ["warmup"] * warmups + ["measure"] * max(series["reduced_measures"] - measures, 0)


class Plan:
    """The passes of one series, run and to run, and the time its engine may still run."""

    def __init__(self, series, fresh):
        self.series, self.left = series, series["max_seconds"]
        self.roles, self.done = roles(series, fresh, False), []
        self.reduced = self.judged = False

    def next(self):
        """The role of the pass to run, or None when the series is over."""
        return self.roles[len(self.done)] if len(self.done) < len(self.roles) else None

    def late(self, seconds):
        """Whether the passes still to run, each as long as the last one, exceed the time left."""
        return seconds * (len(self.roles) - len(self.done)) > self.left

    def after(self, role, seconds):
        """Count a pass that ran. Returns why the series must stop, or None.

        Its time is taken from what is left. A slow first pass, or passes to run that no
        longer fit, reduce the series, once. The first launch after an install spends its
        time and says nothing of the passes to come."""
        self.done.append(role)
        self.left -= seconds
        if role == FIRST:
            return None
        slow, self.judged = not self.judged and seconds > self.series["slow_pass_seconds"], True
        if not self.reduced and (slow or self.late(seconds)):
            self.roles, self.reduced = self.done + shortened(self.series, self.done), True
        return OVER if self.late(seconds) else None
