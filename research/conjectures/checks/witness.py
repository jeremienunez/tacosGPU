"""The WebGPU witness of the 4B and the 9B against its references, read in the tables of its page."""
import re

from evidence import found, reading
from records import document, french, page

from . import check

WITNESS = "research/hybrid/engine/EXACTITUDE.md"
SETTINGS = "research/hybrid/engine/settings.json"
MODELS = ("4B", "9B")
FIELDS = ("row", "against", "input", "place", "parts", "margin", "best", "class", "float", "int8")
EQUAL = re.compile(r"^\| Rows equal to the CUDA runtime \| (\d+) of (\d+) \| (\d+) of (\d+) \|", re.M)
REPLAYED = re.compile(r"^\| Two replays, .* \| same tokens on (\d+) of (\d+) rows \| same tokens on (\d+) of (\d+) rows \|", re.M)
FIRST_PLAYS = 8      # rows 0 to 7 play the first request again: eight repeats, one request


def near_tie():
    """The margin under which a gap is a near tie; without one, no gap could be judged."""
    limit = document(SETTINGS)["near_tie"]
    if not limit > 0:
        raise ValueError(f"{SETTINGS} gives no near tie")
    return limit


def pair(path, pattern, model):
    """The "n of m" of a model in one line of a page."""
    line, index = pattern.search(page(path)), 2 * MODELS.index(model)
    return tuple(map(int, line.groups()[index:index + 2])) if line else (0, 0)


def numbered(path, title, fields):
    """The lines that start with a number in the table under one title of a page."""
    section = re.search(rf"^### {title}\n(.*?)(?=^##|\Z)", page(path), re.M | re.S)
    lines = [line for line in (section.group(1) if section else "").splitlines() if re.match(r"\| *\d", line)]
    return [dict(zip(fields, (cell.strip() for cell in line.strip("|").split("|")))) for line in lines]


def _gaps(model, against):
    """The first gaps of a model against one reference, row by row."""
    return {int(gap["row"]): gap for gap in numbered(WITNESS, model, FIELDS) if gap["against"] == against}


def _explained(gap, limit):
    """A near tie: a margin under the limit, between the two best candidates of the reference."""
    return float(gap["margin"]) < limit and gap["class"] == "near tie"


def request(row):
    return max(0, row - FIRST_PLAYS + 1)


def _against_cuda(model):
    """Every row of a model against CUDA. The page lists the gaps and counts the equal rows: both must add up."""
    limit, gaps, (equal, total) = near_tie(), _gaps(model, "CUDA"), pair(WITNESS, EQUAL, model)
    listed = range(total) if equal + len(gaps) == total else sorted(gaps)
    readings = [reading(row in gaps and not _explained(gaps[row], limit), device="nvidia",
                        session=f"requête {request(row)}", row=row) for row in listed]
    return limit, gaps, total, readings


@check("exactness.witness_4b")
def witness_4b():
    limit, gaps, total, readings = _against_cuda("4B")

    def text():
        margins = sorted(float(gap["margin"]) for gap in gaps.values() if not _explained(gap, limit))
        return (f"{len(margins)} écarts à expliquer sur {total} lignes, marges {margins[0]:.4f} à {margins[-1]:.4f} "
                f"pour une quasi-égalité sous {limit}".replace(".", ",") if margins else "aucun écart à expliquer")
    return found(readings, text, WITNESS, SETTINGS)


@check("exactness.witness_9b")
def witness_9b():
    limit, gaps, total, readings = _against_cuda("9B")

    def text():
        if not gaps:
            return f"0 écart sur {total} lignes"
        return (f"{len(gaps)} écart sur {total} lignes, marge "
                f"{french(max(float(gap['margin']) for gap in gaps.values()), 4)} pour une limite de {french(limit)}")
    return found(readings, text, WITNESS, SETTINGS)


@check("exactness.gap_9b_is_a_defect")
def gap_9b_is_a_defect():
    limit, gap, (same, total) = near_tie(), _gaps("9B", "BitGPU").get(8), pair(WITNESS, REPLAYED, "9B")
    # A near tie where the witness takes the reference's best candidate is what a defect forbids.
    replays = (1, 2) if total and same == total else (1,)
    readings = [reading(_explained(gap, limit) and gap["best"] == "the witness", device="nvidia",
                        session=f"rejeu {replay}", row=8, replay=replay) for replay in replays if gap]

    def text():
        if not gap:
            return "aucun écart relevé"
        best = " : le témoin prend le premier candidat du runtime CUDA, deux rejeux" if gap["best"] == "the witness" else ""
        return f"écart à la position {gap['place']}, marge {gap['margin']} pour une limite de {limit}".replace(".", ",") + best
    return found(readings, text, WITNESS, SETTINGS)


def _takes_the_best(gap, rule):
    return gap[rule] == f"as {gap['best']}"


@check("exactness.engine_takes_first_candidate")
def engine_takes_first_candidate():
    limit = near_tie()
    gaps = {row: gap for row, gap in _gaps("4B", "CUDA").items() if not _explained(gap, limit)}
    followed = [gap for gap in gaps.values() if not gap["int8"].startswith("left")]
    readings = [reading(not _takes_the_best(gap, "float"), device="desk", session=f"requête {request(row)}", row=row)
                for row, gap in gaps.items()]
    return found(readings, lambda: f"{sum(_takes_the_best(gap, 'float') for gap in gaps.values())} lignes sur {len(gaps)} "
                 f"sous la règle float ; sous int8, {sum(_takes_the_best(gap, 'int8') for gap in followed)} sur "
                 f"{len(followed)} là où le préfixe est suivi", WITNESS, SETTINGS)
