"""Native kernels measured on the phone: panels against scalar, helper threads kept or recreated.

These measurements live in the tables of two validation records, not in a CSV file:
the tests read the rows of those tables.
"""
import re

from evidence import found, reading
from records import french, page, span

from . import check

GENERATION = "icm/runs/s3-arm-generation/03-validation.md"
REUSE = "icm/runs/s3-thread-reuse/03-validation.md"
FIRST_BLOCK = "icm/runs/s3-arm-panels/03-validation.md"
# | 7 repeated | panel first | 0.70091 | 1.72111 | ...: pair, order, rate of the control, rate of the candidate
PAIR = re.compile(r"^\| *(\d+)(?: repeated)? *\| *\w+ first *\| *([\d.]+) *\| *([\d.]+) *\|", re.M)
# | 32 | 80.417657 ± 0.402918 | 20.355052 ± 0.013281 | 3.951 | ...: the ratio of the first block
BLOCK = re.compile(r"^\| *\d+ *\| *[\d.]+ ± [\d.]+ *\| *[\d.]+ ± [\d.]+ *\| *([\d.]+) *\|", re.M)
# The words themselves are not in the repository: the pages keep how many replays agreed.
REPLAYS = re.compile(r"(All|\d+ of) (\d+) replays across both lengths agreed with production")
STREAMS = re.compile(r"(All|\d+ of) (\d+) retained streams passed pin, position, projection count and ID checks")


def _ratios(path):
    """Rate of the candidate over rate of the control, for each measured pair of a record."""
    return {pair: float(candidate) / float(control) for pair, control, candidate in PAIR.findall(page(path))}


def _pairs(ratios, path, lost):
    """The pairs of one campaign, on one phone in one hour: repeats of one session."""
    return [reading(lost(ratio), device="oneplus", session=path.split("/")[2], pair=pair)
            for pair, ratio in ratios.items()]


@check("phone.panels_double_scalar")
def panels_double_scalar():
    ratios = _ratios(GENERATION)
    readings = _pairs(ratios, GENERATION, lambda ratio: ratio < 2.0)
    return found(readings, lambda: f"{len(ratios)} paires alternées, génération entière : le noyau à quatre lignes "
                 f"décode {span(ratios.values())} fois plus vite que le scalaire ; premier bloc seul, un thread : "
                 f"{span([float(value) for value in BLOCK.findall(page(FIRST_BLOCK))])} fois", GENERATION, FIRST_BLOCK)


@check("phone.kept_threads_beat_recreated")
def kept_threads_beat_recreated():
    ratios = _ratios(REUSE)
    readings = _pairs(ratios, REUSE, lambda ratio: ratio <= 1.0)
    return found(readings, lambda: f"{len(ratios)} paires alternées : les threads gardés décodent "
                 f"{span(ratios.values())} fois plus vite que les threads recréés, soit "
                 f"+{french(100 * (min(ratios.values()) - 1), 1)} % au moins", REUSE)


def _agreed(path, sentence, part):
    """Each replay that a page counts: "All 32" or, if some had failed, "31 of 32"."""
    line = sentence.search(" ".join(page(path).split()))
    if not line:
        return []
    total = int(line.group(2))
    same = total if line.group(1) == "All" else int(line.group(1).split()[0])
    return [reading(replay > same, device="oneplus", session=path.split("/")[2], part=part, replay=replay)
            for replay in range(1, total + 1)]


@check("phone.panels_same_bits")
def panels_same_bits():
    block = _agreed(FIRST_BLOCK, REPLAYS, "premier bloc")
    streams = _agreed(GENERATION, STREAMS, "génération")
    same = [sum(not entry.against for entry in part) for part in (block, streams)]
    return found(block + streams, lambda: f"{same[0]} rejeux sur {len(block)} du premier bloc, à 32 et 512 tokens visibles, "
                 f"identiques au bit près à la production ; {same[1]} générations retenues sur {len(streams)} aux mêmes "
                 "identifiants (comptes lus dans les pages)", FIRST_BLOCK, GENERATION)
