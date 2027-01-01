"""The WebGPU executor of the engine on the 4B and the 9B against the CUDA runtime, read in the tables of its page."""
from evidence import found, reading
from records import french, number, span

from . import check
from .witness import EQUAL, SETTINGS, near_tie, numbered, pair, request

EXECUTOR = "research/hybrid/engine/EXECUTOR.md"
GAP = ("row", "input", "place", "first", "second", "margin", "cuda", "executor")
OPINION = ("row", "place", "rule", "token", "margin")


def _explained(gap, limit):
    """A near tie: the two choices are the two best candidates of the reference, closer than the limit."""
    return ({gap["cuda"], gap["executor"]} == {gap["first"], gap["second"]}
            and 0 <= number(gap, "margin") < limit)


def _unexplained(gaps, limit):
    return {row: gap for row, gap in gaps.items() if not _explained(gap, limit)}


def _gaps(model):
    return {int(gap["row"]): gap for gap in numbered(EXECUTOR, model, GAP)}


def _against_cuda(model):
    """Every row of a model. The page lists the gaps and counts the equal rows: both must add up."""
    limit, gaps, (equal, total) = near_tie(), _gaps(model), pair(EXECUTOR, EQUAL, model)
    left = _unexplained(gaps, limit)
    whole = equal + len(gaps) == total and all(row < total for row in gaps)
    readings = [reading(row in left, device="nvidia", session=f"requête {request(row)}", row=row)
                for row in (range(total) if whole else sorted(gaps))]

    def text():
        said = f"{len(gaps)} écart{'s' if len(gaps) > 1 else ''} sur {total} lignes"
        if left:
            said += f", dont {len(left)} à expliquer, marges {span([number(gap, 'margin') for gap in left.values()], 4)}"
        return said + (f", pour une quasi-égalité sous {french(limit)}" if gaps else "")
    return found(readings, text, EXECUTOR, SETTINGS)


@check("exactness.executor_4b")
def executor_4b():
    return _against_cuda("4B")


@check("exactness.executor_9b")
def executor_9b():
    return _against_cuda("9B")


@check("exactness.processor_keeps_cuda")
def processor_keeps_cuda():
    left = _unexplained(_gaps("4B"), near_tie())
    # An opinion asked at another place than the gap says nothing of it.
    asked = [(left[int(entry["row"])], entry) for entry in numbered(EXECUTOR, "Processor path", OPINION)
             if int(entry["row"]) in left and left[int(entry["row"])]["place"] == entry["place"]]
    readings = [reading(entry["token"] != gap["cuda"], device="desk", session=f"requête {request(int(entry['row']))}",
                        row=entry["row"], rule=entry["rule"]) for gap, entry in asked]
    return found(readings, lambda: f"{sum(not entry.against for entry in readings)} choix du processeur sur {len(readings)} "
                 f"sont le token du runtime CUDA, à {len({entry.labels['row'] for entry in readings})} places", EXECUTOR, SETTINGS)
