"""Read what the repository has recorded: rows, documents, digests, medians.

Every test of a conjecture goes through this file, so a verdict names the files
it read and can be bound to their bytes.
"""
import csv
import hashlib
import json
import math
import statistics
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]


def exists(path):
    return (REPO / path).exists()


def page(path):
    return (REPO / path).read_text(encoding="utf-8")


def rows(path, **where):
    with open(REPO / path, newline="", encoding="utf-8") as handle:
        table = list(csv.DictReader(handle))
    return [row for row in table if all(row[key] == str(value) for key, value in where.items())]


def number(row, column):
    """A cell as a finite number: every comparison with a NaN is false, and would contradict nothing."""
    value = float(row[column])
    if not math.isfinite(value):
        raise ValueError(f"{column} holds {row[column]}")
    return value


def median(values):
    return statistics.median(values)


def gain(value, reference):
    """Relative change of `value` against `reference`, in percent."""
    return (value / reference - 1.0) * 100.0


def document(path):
    return json.loads(page(path))


def digest(path):
    return hashlib.sha256((REPO / path).read_bytes()).hexdigest()[:12]


def quoted(path, *texts):
    """Bind figures copied from a page to that page: each text must still be in it."""
    words = " ".join(page(path).split())
    for text in texts:
        if " ".join(text.split()) not in words:
            raise LookupError(f"{path} no longer says: {text}")
    return path


def french(value, digits=2):
    """A number the way the French pages of the repository write it."""
    return f"{value:.{digits}f}".replace(".", ",")


def span(values, digits=2):
    """The lowest and the highest of a series, as the French pages write a range."""
    return f"{french(min(values), digits)} à {french(max(values), digits)}"
