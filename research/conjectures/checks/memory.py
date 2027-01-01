"""The KV cache: what each rounding keeps of the model's choices, and what it weighs."""
import math

from evidence import found, reading
from records import document, french, rows

from . import check
from .witness import numbered

FIRST, SECOND, SELECTION, CONTROL = (f"research/edge/data/{name}.json" for name in (
    "probe512", "probe512_holdout", "refine", "holdout"))
BYTES = "research/edge/data/memory.csv"
ROOM = "research/hybrid/engine/KV-ROOM.md"
GROWTH = ("run", "model", "pieces", "tokens", "other tokens", "other scores", "under", "over")
PROTECTED = ("kv8_first1", "kv8_first8")      # the first position, or the eight first, kept in FP16
AGREEMENT, DIVERGENCE = 0.985, 0.002          # NFR-02 of docs/PO.md
POSITIONS = 512                               # positions of a text in these probes
PER_POSITION = 2 * 28 * 8 * 128               # values a position stores
# bits per value and values per FP16 scale; None: no scale
LAYOUTS = {"fp32": (32, None), "kv16": (16, None), "kv8": (8, 32), "kv8_g16": (8, 16),
           "kv8_g8": (8, 8), "kv8_g4": (8, 4), "kv4": (4, 32)}


def texts_of(path, mode):
    """Agreements and divergence of one rounding, on each text of a probe."""
    probe = document(path)
    entry = next((entry for entry in probe["quality"] if entry["mode"] == mode), {"matches": [], "mean_kl": []})
    return [(name.split("/")[-1], agreed, divergence)
            for name, agreed, divergence in zip(probe["corpora"], entry["matches"], entry["mean_kl"])]


def _needed(texts=1):
    return math.ceil(AGREEMENT * POSITIONS * texts)


def pooled(path, mode):
    """Agreements, agreements required and mean divergence on the texts of a probe taken together."""
    texts = texts_of(path, mode)
    return sum(agreed for _, agreed, _ in texts), _needed(len(texts)), sum(kl for _, _, kl in texts) / len(texts)


def under(agreed, needed, divergence):
    """Whether a rounding misses NFR-02; a divergence that is not a number misses it."""
    return agreed < needed or not divergence <= DIVERGENCE


def _by_pair(mode, *paths):
    """The requirement on each pair of texts: one reading for each text that the pair holds."""
    return [reading(under(*pooled(path, mode)), device="simulation", session=path.split("/")[-1], text=name)
            for path in paths for name, _, _ in texts_of(path, mode)]


def _by_text(mode, *paths):
    return [reading(under(agreed, _needed(), divergence), device="simulation", session=name, text=name)
            for path in paths for name, agreed, divergence in texts_of(path, mode)]


@check("memory.q8_by_16_pooled")
def q8_by_16pooled():
    def text():
        pairs = [pooled(path, "kv8_g16") for path in (SELECTION, CONTROL)]
        return (" puis ".join(f"{agreed} accords pour {needed} exigés, KL {french(divergence, 6)}"
                              for agreed, needed, divergence in pairs)
                + f" : marge de {pairs[1][0] - pairs[1][1]} position sur le contrôle")
    return found(_by_pair("kv8_g16", SELECTION, CONTROL), text, SELECTION, CONTROL)


@check("memory.q8_by_16_on_every_text")
def q8_by_16_on_every_text():
    return found(_by_text("kv8_g16", SELECTION, CONTROL),
                 lambda: "accords par texte : " + ", ".join(str(agreed) for path in (SELECTION, CONTROL)
                                                            for _, agreed, _ in texts_of(path, "kv8_g16"))
                 + f" pour {_needed()} exigés", SELECTION, CONTROL)


@check("memory.q8_by_32_pooled")
def q8_by_32pooled():
    return found(_by_pair("kv8", SELECTION, CONTROL),
                 lambda: " puis ".join("{} accords pour {} exigés".format(*pooled(path, "kv8"))
                                       for path in (SELECTION, CONTROL)), SELECTION, CONTROL)


def _whole(path, modes):
    """Agreements of each rounding that holds every text of a probe; a missing one is not a score of zero."""
    expected = [name.split("/")[-1] for name in document(path)["corpora"]]
    found_in = {mode: texts_of(path, mode) for mode in modes}
    return expected, {mode: sum(agreed for _, agreed, _ in table) for mode, table in found_in.items()
                      if expected and [name for name, _, _ in table] == expected
                      and all(agreed is not None for _, agreed, _ in table)}


@check("memory.early_positions_in_fp16")
def early_positions_in_fp16():
    readings, parts = [], []
    for path in (FIRST, SECOND):
        names, agreed = _whole(path, ("kv8", *PROTECTED))
        if len(agreed) <= len(PROTECTED):
            parts.append("relevé incomplet")
            continue
        # Both protections were tried on one pair of texts: one observation for each pair.
        readings += [reading(agreed[mode] <= agreed["kv8"], device="simulation", session=path.split("/")[-1],
                             mode=mode, text=name) for mode in PROTECTED for name in names]
        alone, first, eight = (agreed[mode] for mode in ("kv8", *PROTECTED))
        parts.append(f"{alone} accords sans protection, {first} et {eight} avec")
    return found(readings, lambda: " puis ".join(parts), FIRST, SECOND)


@check("memory.keys_before_values")
def keys_before_values():
    readings, parts = [], []
    for path in (SELECTION, CONTROL):
        names = [name for name, _, _ in texts_of(path, "k16v8")]
        if not names or len(texts_of(path, "k8v16")) != len(names):
            continue
        keys, values = pooled(path, "k16v8"), pooled(path, "k8v16")
        lost = not (keys[0] > values[0] and keys[2] < values[2])
        readings += [reading(lost, device="simulation", session=path.split("/")[-1], text=name) for name in names]
        parts.append((keys, values))
    return found(readings, lambda: "clés protégées contre valeurs protégées : " + " ; ".join(
        f"{keys[0]} contre {values[0]} accords, KL {french(values[2] / keys[2], 0)} fois plus faible"
        for keys, values in parts), SELECTION, CONTROL)


@check("memory.four_bits_hold")
def four_bits_hold():
    return found(_by_text("kv4", FIRST),
                 lambda: "4 bits simples : " + " et ".join(str(agreed) for _, agreed, _ in texts_of(FIRST, "kv4"))
                 + f" accords par texte pour {_needed()} exigés ; clés 8 bits et valeurs 4 bits : "
                 f"{pooled(FIRST, 'k8v4')[0]} sur 1 024", FIRST)


@check("memory.bytes_follow_the_formula")
def bytes_follow_the_formula():
    readings = []
    for row in rows(BYTES):
        if row["mode"] in LAYOUTS:
            bits, group = LAYOUTS[row["mode"]]
            expected = PER_POSITION * int(row["context"]) * (bits / 8 + (2 / group if group else 0))
            readings.append(reading(int(row["kv_bytes"]) != round(expected), device="calcul", session="analyze.py",
                                    source="calcul", mode=row["mode"], context=row["context"]))
    # analyze.py wrote these sizes with the same formula: they can expose a slip, and confirm nothing.
    return found(readings, lambda: f"{sum(not entry.against for entry in readings)} tailles sur {len(readings)} égales à "
                 "57 344 × S × (b/8 + 2/G), toutes calculées par la même formule et aucune relevée", BYTES)


@check("memory.places_follow_the_text")
def places_follow_the_text():
    runs = numbered(ROOM, "Growth", GROWTH)
    # A count that is missing or that is not zero contradicts; a run without a token compared nothing.
    readings = [reading(any(run.get(count) != "0" for count in GROWTH[4:]), device="nvidia", session=run["model"],
                        model=run["model"], pieces=run["pieces"]) for run in runs if int(run["tokens"]) > 0]
    return found(readings, lambda: f"{sum(not entry.against for entry in readings)} textes sur {len(readings)} avec les mêmes "
                 f"tokens et les mêmes scores au bit près, {min(int(run['tokens']) for run in runs)} à "
                 f"{max(int(run['tokens']) for run in runs)} tokens, sans jamais tenir plus du double du texte", ROOM)
