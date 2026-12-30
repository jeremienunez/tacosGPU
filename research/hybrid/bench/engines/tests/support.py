"""What the scenario tests share: the rehearsal campaign, its values, and a few tools.
Every figure comes from the settings, so a changed default changes the tests with it."""
import math
import pathlib
import tempfile

import campaign
import run
from engines import factice, leftovers

HERE = pathlib.Path(run.__file__).parent
VALUES = campaign.load(run.REHEARSAL).values
SERIES, RULES, PHONE = VALUES["series"], VALUES["thermal"], VALUES["devices"]["oneplus"]
POLL, PASS = RULES["poll_seconds"], factice.DEFAULTS["pass_seconds"]
ALL = SERIES["warmups"] + SERIES["measures"]
ONE = {"point": SERIES["anchor_point"], "engine": "factice-a", "backend": "gpu"}
POINT = VALUES["points"][ONE["point"]]
A = "engines.factice-a."
# The locks of these tests are theirs: no bench of this machine is held or disturbed.
leftovers.SHARED = pathlib.Path(tempfile.mkdtemp())


def go(*sets, out=None, **script):
    """Rehearse series in a directory: by default one series of one engine."""
    out = pathlib.Path(out or tempfile.mkdtemp())
    made, phone = run.rehearse(out, sets=sets, **{"only": ONE, **script})
    return made, phone, out


def raises(kind, function, *arguments, **named):
    try:
        function(*arguments, **named)
    except kind as error:
        return error
    raise AssertionError(f"{kind.__name__} expected")


def during(index, changes):
    """An event seen by one reading only, in the middle of pass `index` of the first series."""
    return index * PASS + POLL, index * PASS + POLL * 2, changes


def edge(condition):
    """The value that reaches an inclusive stop, and the last value that does not."""
    (how, limit), = condition.items()
    return limit, math.nextafter(limit, -math.inf if how == "at_least" else math.inf)


def statuses(made):
    return [record["status"] for record in made]


class Cut(factice.Clock):
    """A clock whose power fails at a given simulated second."""

    def __init__(self, at):
        super().__init__()
        self.at = at

    def sleep(self, seconds):
        if self.time >= self.at:
            raise KeyboardInterrupt
        super().sleep(seconds)
