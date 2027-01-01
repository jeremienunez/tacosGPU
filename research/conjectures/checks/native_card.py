"""The trial of the native card: its answers beside those of the page, and what the card held."""
import re

from evidence import found, reading
from records import exists, number, rows

from . import check
from .executor import EXECUTOR, GAP
from .witness import EQUAL, numbered, pair, request

CARD = "research/conjectures/trials/native_card.csv"
MODEL = "4B"         # the file whose 56 rows the page and the program both played
CONTEXT = "512"
TWICE = 2            # the growth of the keys and values at most doubles them
SIZE = re.compile(r"-([0-9.]+B)-")


def _size(row):
    return SIZE.search(row["file"]).group(1)


def _not_run():
    return found([], lambda: "essai pas encore conduit")


@check("trial.native_gives_the_page")
def native_gives_the_page():
    """A row that parts from the CUDA runtime must part where the page does, for the same token."""
    played = [row for row in rows(CARD, context=CONTEXT) if _size(row) == MODEL] if exists(CARD) else []
    if not played:
        return _not_run()
    page = {gap["row"]: (gap["place"], gap["executor"]) for gap in numbered(EXECUTOR, MODEL, GAP)}
    equal, total = pair(EXECUTOR, EQUAL, MODEL)
    if equal + len(page) != total:
        raise ValueError(f"{EXECUTOR} does not tell every row of the {MODEL}")
    readings = [reading((row["place"], row["token"]) != page.get(row["row"], ("", "")), device="nvidia",
                        session=f"requête {request(int(row['row']))}", row=row["row"]) for row in played]
    parted = sum(bool(row["place"]) for row in played)
    return found(readings, lambda: f"{sum(not one.against for one in readings)} lignes sur {len(readings)} comme dans "
                 f"Chrome, dont {parted} qui quittent le runtime CUDA", CARD, EXECUTOR)


@check("trial.native_memory_follows_the_text")
def native_memory_follows_the_text():
    """Above a model that opens, at most twice the keys and values of the tokens of the text."""
    played = [row for row in rows(CARD, context="file")] if exists(CARD) else []
    if not played:
        return _not_run()

    def share(row):
        room = TWICE * (number(row, "input") + number(row, "output")) * number(row, "per_token")
        return (number(row, "held") - number(row, "opening")) / room
    readings = [reading(share(row) > 1, device="nvidia", session=f"{_size(row)}, ligne {row['row']}",
                        file=_size(row), row=row["row"]) for row in played]
    return found(readings, lambda: f"{len(played)} textes au contexte entier, au plus "
                 f"{100 * max(map(share, played)):.0f} % de la borne", CARD)
