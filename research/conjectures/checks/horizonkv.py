"""The KV caches of HorizonKV on the real weights: fewer bits, or scales laid along the positions.

The rule is research/horizonkv/criteria.md, written before the run. Its two controls come first: a
run that does not give them again is discarded, and nothing is read in it.
"""
from evidence import found, reading
from records import french

from . import check
from .memory import CONTROL, FIRST, SELECTION, pooled, texts_of, under

RUNS = tuple(f"research/horizonkv/data/{name}.json" for name in ("selection", "holdout"))
FILES = (*RUNS, FIRST, SELECTION, CONTROL)
TURNED = ("rot4", "c4", "hkv4")               # four bits: turned, centred, or both with the levels of Lloyd and Max
BY_PAGE = ("kv8_t16", "kv8_t64")              # eight bits, one scale for each channel and page of 16 or 64 positions
BY_GROUP = "kv8_g16"                          # eight bits, one scale for 16 values: the cache of the edge study
CONTROLS = ((SELECTION, RUNS[0], BY_GROUP), (CONTROL, RUNS[1], BY_GROUP), (FIRST, RUNS[0], "kv4"))
POSITION, LOSS = 1, 0.02                      # rule 1: what a run may move a control by


def _controlled():
    """Whether the run gives again what the edge study recorded. Rule 1 asks the loss of `kv8_g16` only."""
    for recorded, run, mode in CONTROLS:
        if not (texts_of(recorded, mode) and texts_of(run, mode)):
            return False
        before, after = pooled(recorded, mode), pooled(run, mode)
        if abs(after[0] - before[0]) > POSITION or (mode == BY_GROUP and abs(after[2] / before[2] - 1) > LOSS):
            return False
    return True


def _read(modes, contradicted):
    """One reading for each form and text. What it says is judged on the pair of texts, as the rule asks."""
    return [reading(contradicted(path, mode), device="simulation", session=path.split("/")[-1], mode=mode, text=name)
            for path in RUNS for mode in modes for name, _, _ in texts_of(path, mode)] if _controlled() else []


def _said(modes):
    if not _controlled():
        return "passage écarté : il ne redonne pas ses deux contrôles"
    parts = []
    for path in RUNS:
        held = [(mode, pooled(path, mode)) for mode in modes if texts_of(path, mode)]
        parts.append(", ".join(f"{mode} {agreed} accords KL {french(loss, 6)}" for mode, (agreed, _, loss) in held))
    return " ; puis ".join(parts)


@check("horizonkv.four_bits_turned_or_centred")
def four_bits_turned_or_centred():
    def missed(path, _):
        """One form that holds is enough for the conjecture: all of them must miss to contradict it."""
        return all(texts_of(path, mode) and under(*pooled(path, mode)) for mode in TURNED)
    return found(_read(TURNED, missed), lambda: _said(TURNED), *FILES)


@check("horizonkv.scale_per_channel_and_page")
def scale_per_channel_and_page():
    def worse(path, mode):
        (agreed, _, loss), (other_agreed, _, other_loss) = pooled(path, mode), pooled(path, BY_GROUP)
        return agreed < other_agreed or not loss <= other_loss
    return found(_read(BY_PAGE, worse), lambda: _said((BY_GROUP, *BY_PAGE)), *FILES)
