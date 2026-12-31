"""Read what the repository has recorded: rows, documents, digests, medians.

Every test of a conjecture goes through this file, so a verdict names the files
it read and can be bound to their bytes.
"""
import csv
import hashlib
import json
import statistics
from pathlib import Path
from typing import NamedTuple

REPO = Path(__file__).resolve().parents[2]

# refuted: the record holds what the conjecture forbids, seen at least twice
#   (sessions, prompts, texts, devices) or exact (a digest, a count, a sum).
# contested: the record holds it once, or through a comparison that is not paired.
# standing: the test could have refuted it on the recorded data and did not.
# untested: nothing recorded can refute it yet.
STATUSES = ("refuted", "contested", "standing", "untested")


class Verdict(NamedTuple):
    status: str
    observed: str
    units: int
    files: tuple


def verdict(status, observed, units, *files):
    if status not in STATUSES:
        raise ValueError(f"unknown status {status!r}")
    return Verdict(status, observed, int(units), tuple(files))


def seen(count, observed, *files, units=None):
    """What the conjecture forbids was seen `count` times: twice refutes, once contests."""
    status = "refuted" if count >= 2 else "contested" if count == 1 else "standing"
    return verdict(status, observed, count if units is None else units, *files)


def rows(path, **where):
    with open(REPO / path, newline="", encoding="utf-8") as handle:
        table = list(csv.DictReader(handle))
    return [row for row in table if all(row[key] == str(value) for key, value in where.items())]


def numbers(table, column):
    return [float(row[column]) for row in table]


def median(values):
    return statistics.median(values)


def gain(value, reference):
    """Relative change of `value` against `reference`, in percent."""
    return (value / reference - 1.0) * 100.0


def document(path):
    return json.loads((REPO / path).read_text(encoding="utf-8"))


def digest(path):
    return hashlib.sha256((REPO / path).read_bytes()).hexdigest()[:12]


def quoted(path, *texts):
    """Bind figures copied from a page to that page: each text must still be in it."""
    page = " ".join((REPO / path).read_text(encoding="utf-8").split())
    for text in texts:
        if " ".join(text.split()) not in page:
            raise LookupError(f"{path} no longer says: {text}")
    return path


def french(value, digits=2):
    """A number the way the French pages of the repository write it."""
    return f"{value:.{digits}f}".replace(".", ",")


def span(values, digits=2):
    """The lowest and the highest of a series, as the French pages write a range."""
    return f"{french(min(values), digits)} à {french(max(values), digits)}"
