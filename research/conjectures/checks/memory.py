"""The KV cache: what each rounding keeps of the model's choices, and what it weighs."""
import math

from records import document, french, rows, seen, verdict

from . import check

FIRST, SELECTION, CONTROL = (f"research/edge/data/{name}.json" for name in ("probe512", "refine", "holdout"))
BYTES = "research/edge/data/memory.csv"
ROUNDING = "research/horizonkv/rounding.csv"
AGREEMENT, DIVERGENCE = 0.985, 0.002          # NFR-02 of docs/PO.md
PER_POSITION = 2 * 28 * 8 * 128               # values a position stores
# bits per value and values per FP16 scale; None: no scale
LAYOUTS = {"fp32": (32, None), "kv16": (16, None), "kv8": (8, 32), "kv8_g16": (8, 16),
           "kv8_g8": (8, 8), "kv8_g4": (8, 4), "kv4": (4, 32)}


def _quality(path, mode):
    for entry in document(path)["quality"]:
        if entry["mode"] == mode:
            return entry["matches"], entry["mean_kl"]
    raise LookupError(f"{path} has no mode {mode}")


def _pooled(path, mode):
    matches, divergence = _quality(path, mode)
    needed = math.ceil(AGREEMENT * 512 * len(matches))
    return sum(matches), needed, sum(divergence) / len(divergence)


def _holds(path, mode):
    agreed, needed, divergence = _pooled(path, mode)
    return agreed >= needed and divergence <= DIVERGENCE


@check("memory.q8_by_16_pooled")
def q8_by_16_pooled():
    pairs = [_pooled(path, "kv8_g16") for path in (SELECTION, CONTROL)]
    failed = sum(not _holds(path, "kv8_g16") for path in (SELECTION, CONTROL))
    observed = " puis ".join(f"{agreed} accords pour {needed} exigés, KL {french(divergence, 6)}"
                             for agreed, needed, divergence in pairs)
    return seen(2 * failed, observed + f" : marge de {pairs[1][0] - pairs[1][1]} position sur le contrôle",
                SELECTION, CONTROL, units=2)


@check("memory.q8_by_16_on_every_text")
def q8_by_16_on_every_text():
    needed = math.ceil(AGREEMENT * 512)
    matches = [count for path in (SELECTION, CONTROL) for count in _quality(path, "kv8_g16")[0]]
    under = [count for count in matches if count < needed]
    return seen(len(under), f"accords par texte : {', '.join(map(str, matches))} pour {needed} exigés", SELECTION,
                CONTROL, units=len(matches))


@check("memory.q8_by_32_pooled")
def q8_by_32_pooled():
    pairs = [_pooled(path, "kv8") for path in (SELECTION, CONTROL)]
    failed = sum(not _holds(path, "kv8") for path in (SELECTION, CONTROL))
    return seen(failed, " puis ".join(f"{agreed} accords pour {needed} exigés" for agreed, needed, _ in pairs),
                SELECTION, CONTROL, units=2)


@check("memory.early_positions_in_fp16")
def early_positions_in_fp16():
    plain = _pooled(FIRST, "kv8")[0]
    kept = {mode: _pooled(FIRST, mode)[0] for mode in ("kv8_first1", "kv8_first8")}
    texts = [_quality(FIRST, mode)[0] for mode in ("kv8", "kv8_first1", "kv8_first8")]
    # One pair of texts, and the second text does not lose: a single contrary unit.
    lower = all(value < plain for value in kept.values())
    return verdict("contested" if lower else "standing",
                   f"{plain} accords sans protection, {kept['kv8_first1']} et {kept['kv8_first8']} avec ; "
                   f"par texte {texts[0]} puis {texts[1]} et {texts[2]}", 1, FIRST)


@check("memory.keys_before_values")
def keys_before_values():
    against, parts = 0, []
    for path in (SELECTION, CONTROL):
        keys, values = _pooled(path, "k16v8"), _pooled(path, "k8v16")
        against += not (keys[0] > values[0] and keys[2] < values[2])
        parts.append(f"{keys[0]} contre {values[0]} accords, KL {french(values[2] / keys[2], 0)} fois plus faible")
    return seen(2 * against, "clés protégées contre valeurs protégées : " + " ; ".join(parts), SELECTION, CONTROL,
                units=2)


@check("memory.four_bits_hold")
def four_bits_hold():
    needed = math.ceil(AGREEMENT * 512)
    matches = _quality(FIRST, "kv4")[0]
    mixed = _pooled(FIRST, "k8v4")[0]
    under = [count for count in matches if count < needed]
    return seen(len(under), f"4 bits simples : {' et '.join(map(str, matches))} accords par texte pour {needed} "
                f"exigés ; clés 8 bits et valeurs 4 bits : {mixed} sur 1 024", FIRST, units=len(matches))


@check("memory.scale_per_channel_and_page")
def scale_per_channel_and_page():
    table = [row for row in rows(ROUNDING) if not row["family"].startswith("least")]
    better = sum(float(row["paged8_16"]) < float(row["q8_g16"]) for row in table)
    worse = sum(float(row["paged8_16"]) > float(row["q8_g16"]) for row in table)
    return verdict("untested", f"valeurs synthétiques seulement : mieux dans {better} familles sur {len(table)}, "
                   f"moins bien dans {worse} ; la sonde sur les vrais poids n'a pas tourné", len(table), ROUNDING)


@check("memory.bytes_follow_the_formula")
def bytes_follow_the_formula():
    wrong, read = [], 0
    for row in rows(BYTES):
        if row["mode"] in LAYOUTS:
            bits, group = LAYOUTS[row["mode"]]
            expected = PER_POSITION * int(row["context"]) * (bits / 8 + (2 / group if group else 0))
            read += 1
            if int(row["kv_bytes"]) != round(expected):
                wrong.append((row["context"], row["mode"]))
    return seen(2 * len(wrong), f"{read - len(wrong)} tailles sur {read} égales à 57 344 × S × (b/8 + 2/G)", BYTES,
                units=read)
