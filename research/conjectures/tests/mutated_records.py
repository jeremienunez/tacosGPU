"""Changed copies of the recorded files, one entry per leaf: tests/test_mutations.py feeds them to the checks.

RED contradicts a leaf that stands; HEALED removes the contradiction of a leaf that the record
contradicts, which shows that its verdict is read and not written in advance. An entry is the
status expected, then the edits. CANNOT_TURN_RED names the leaves left out, each with its reason.
"""
import csv
import json

BASELINE = "research/baseline/oneplus.csv"
PROFILE = "research/prefill/profile/"
RTX, RTX_FOUR = PROFILE + "rtx-sessions.csv", PROFILE + "architecture-rtx4.csv"
ARCHITECTURE, SHARING = PROFILE + "architecture-sessions.csv", PROFILE + "sharing-sessions.csv"
CALIBRATION, ONE_WORKER = PROFILE + "calibration.csv", PROFILE + "one-worker.csv"
SELECTION, PAIRS = PROFILE + "selection.csv", PROFILE + "impact-pairs.csv"
DECODE, PREFILL = "research/prefill/decode.csv", "research/prefill/oneplus.csv"
WITNESS, EXECUTOR = "research/hybrid/engine/EXACTITUDE.md", "research/hybrid/engine/EXECUTOR.md"
ROOM = "research/hybrid/engine/KV-ROOM.md"
FIRST, SECOND, SELECTED, CONTROL = (f"research/edge/data/{name}.json" for name in (
    "probe512", "probe512_holdout", "refine", "holdout"))
TIERS = [f"research/horizonkv/data/{name}.json" for name in ("selection", "holdout")]
SUMMARY, POLICIES, BYTES = (f"research/edge/data/{name}.csv" for name in ("summary", "policies", "memory"))
FLOORS, AGAIN = "research/magnitude/floors.csv", "research/conjectures/trials/floors.csv"
CROSSOVER = "research/conjectures/trials/crossover.csv"
NATIVE_CARD = "research/conjectures/trials/native_card.csv"
FIRST_BLOCK = "icm/runs/s3-arm-panels/03-validation.md"
GENERATION, REUSE = "icm/runs/s3-arm-generation/03-validation.md", "icm/runs/s3-thread-reuse/03-validation.md"
HYBRID, TIMINGS, SCALING = "research/hybrid/oneplus.csv", "research/scaling/timings.csv", "research/scaling/README.md"


def table(path):
    with open(path, newline="", encoding="utf-8") as handle:
        reader = csv.DictReader(handle)
        return reader.fieldnames, list(reader)


def write(path, fields, rows):
    with open(path, "w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fields, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def cells(path, where, **changes):
    """Write these cells in every row that matches `where`."""
    def edit(root):
        fields, rows = table(root / path)
        chosen = [row for row in rows if all(row[key] == value for key, value in where.items())]
        assert chosen and set(changes) <= set(fields), (path, where, changes)
        for row in chosen:
            row.update(changes)
        write(root / path, fields, rows)
    return edit


def page(path, *changes):
    """Replace sentences of a page; each must be there."""
    def edit(root):
        text = (root / path).read_text(encoding="utf-8")
        for old, new in changes:
            assert old in text, (path, old)
            text = text.replace(old, new)
        (root / path).write_text(text, encoding="utf-8")
    return edit


def quality(path, mode, matches, divergence=None):
    """What a probe says of one rounding of the KV cache."""
    def edit(root):
        document = json.loads((root / path).read_text(encoding="utf-8"))
        entry = next(entry for entry in document["quality"] if entry["mode"] == mode)
        entry["matches"] = matches
        entry["mean_kl"] = divergence or entry["mean_kl"]
        (root / path).write_text(json.dumps(document), encoding="utf-8")
    return edit


def tops(path, values):
    """The first token that each of the four replayed kernels gives."""
    def edit(root):
        document = json.loads((root / path).read_text(encoding="utf-8"))
        document["rust_replay"]["top"] = values
        (root / path).write_text(json.dumps(document), encoding="utf-8")
    return edit


def empty(path):
    """The same file with nothing recorded in it."""
    def edit(root):
        target = root / path
        if path.endswith(".csv"):
            write(target, table(target)[0], [])
        elif path.endswith(".json"):
            document = json.loads(target.read_text(encoding="utf-8"))
            target.write_text(json.dumps({key: type(value)() for key, value in document.items()}), encoding="utf-8")
        else:
            target.write_text("", encoding="utf-8")
    return edit


def first_row(path):
    """The same file with one record left: the first row, or the first line of a page."""
    def edit(root):
        target = root / path
        if path.endswith(".csv"):
            fields, rows = table(target)
            write(target, fields, rows[:1])
        elif path.endswith(".json"):
            document = json.loads(target.read_text(encoding="utf-8"))
            target.write_text(json.dumps({key: value[:1] if isinstance(value, list) else value
                                          for key, value in document.items()}), encoding="utf-8")
        else:
            target.write_text(target.read_text(encoding="utf-8").split("\n", 1)[0], encoding="utf-8")
    return edit


def twice_as_fast(path, **where):
    """Our rate at twice BitGPU's in the paired rows of a table."""
    return [cells(path, {**where, "engine": "TacosGPU"}, decode_tps="200"),
            cells(path, {**where, "engine": "BitGPU"}, decode_tps="100")]


def parted(*lines):
    """The 9B of the executor with these first gaps, each a line of its table, and its equal rows counted again."""
    return page(EXECUTOR, ("| 52 of 56 | 56 of 56 |", f"| 52 of 56 | {56 - len(lines)} of 56 |"),
                ("No gap: the 56 rows are equal.", "\n".join(lines)))


PERFECT = ([512, 512], [0.0, 0.0])
FASTER = [cells(RTX, {}, decode_tps_fixed_vs_BitGPU_pct="30"), cells(ARCHITECTURE, {}, decode_tps_vs_BitGPU_pct="30"),
          cells(SHARING, {}, decode_tps_vs_BitGPU_pct="30"), cells(CALIBRATION, {}, decode_tps_delta_pct="30"),
          *twice_as_fast(DECODE, campaign="paired"), *twice_as_fast(PREFILL, phase="measured")]


def follows(device, long):
    """The rate of a device at 384 input tokens against a rate of 100 at 128."""
    return [cells(CALIBRATION, {"version": "final", "device": device, "input_tokens": "128"}, decode_tps_tacos="100"),
            cells(CALIBRATION, {"version": "final", "device": device, "input_tokens": "384"}, decode_tps_tacos=long)]


RED = {
    "X1": ("refuted", cells(BASELINE, {"path": "wasm", "run": "5"}, output_sha256="0" * 64)),
    # The case of the review: the same three errors in both engines.
    "X2b": ("refuted", cells(RTX, {"session": "2", "scenario": "json"}, fixed_exact="3", BitGPU_exact="3")),
    "X2c": ("refuted", cells(RTX_FOUR, {"session": "1", "scenario": "fr"}, policy_exact="False")),
    "X2d": ("refuted", cells(ARCHITECTURE, {"device": "intel", "session": "1", "scenario": "fr"}, bit_exact="False")),
    "X3b": ("contested", page(WITNESS, ("| 0.0143 | the witness | near tie |", "| 0.1430 | the witness | **to explain** |"))),
    "X3c": ("refuted", page(WITNESS, ("| 0.0901 | the reference | **to explain** | as the reference |",
                                      "| 0.0901 | the reference | **to explain** | as the witness |"))),
    "X4a": ("refuted", tops(SELECTED, [409, 409, 11, 409])),
    "X4b": ("refuted", cells(FLOORS, {"method": "panel4", "threads": "8", "regime": "hot"}, rel_rms_vs_scalar="1.0e-7")),
    "X4d": ("refuted", cells(AGAIN, {"method": "panel4", "threads": "8", "regime": "hot"}, rel_rms_vs_scalar="1.0e-7")),
    "X4e": ("refuted", page(FIRST_BLOCK, ("All 32 replays", "31 of 32 replays"))),
    "X6b": ("refuted", parted("| 11 | 105 | 2 | 7 | 9 | 0.0900 | 7 | 9 |", "| 12 | 38 | 19 | 7 | 9 | 0.0500 | 7 | 9 |")),
    "X6c": ("refuted", page(EXECUTOR, ("| 38 | 0 | int8 | 16 |", "| 38 | 0 | int8 | 18 |"))),
    "X7": ("refuted", cells(NATIVE_CARD, {"context": "512", "row": "20"}, place="3", token="7")),
    "W1": ("refuted", cells(CALIBRATION, {"device": "intel", "version": "final"}, decode_tps_delta_pct="-3")),
    "W3a": ("refuted", cells(SHARING, {"device": "oneplus"}, decode_tps_vs_BitGPU_pct="10"),
            cells(CALIBRATION, {"device": "oneplus", "version": "final"}, decode_tps_delta_pct="10")),
    "W3b": ("refuted", cells(ARCHITECTURE, {"device": "intel"}, decode_tps_vs_BitGPU_pct="10"),
            cells(CALIBRATION, {"device": "intel", "version": "final"}, decode_tps_delta_pct="10")),
    "W6a": ("refuted", *follows("intel", "100")),
    "W7b1": ("refuted", cells(ARCHITECTURE, {"device": "intel"}, decode_tps_vs_other_pct="-1")),
    "W7d": ("refuted", cells(ONE_WORKER, {"name": "adaptive"}, duration_pct="1")),
    "N1": ("refuted", cells(SUMMARY, {"rows": "2048", "k": "2048", "method": "lut8_k128"}, median_us="1e9")),
    "N3": ("refuted", cells(POLICIES, {"budget_KiB": "16"}, overhead_pct="7")),
    "N4": ("refuted", cells(SUMMARY, {"rows": "16", "method": "lut4"}, median_us="1e9")),
    # Eight pairs of one session are one observation; the rule of N5b was written before its measure.
    "N5": ("contested", cells(FLOORS, {"method": "lut8-panel1024"}, gb_per_s="0.1")),
    "N5b": ("refuted", cells(AGAIN, {"method": "lut8-panel1024"}, gb_per_s="0.1")),
    "N9": ("contested", page(GENERATION, ("| 1.90346 |", "| 0.90346 |"), ("| 1.62664 |", "| 0.62664 |"))),
    "N10": ("contested", page(REUSE, ("| 2.60710 |", "| 1.10000 |"), ("| 2.59251 |", "| 1.10000 |"))),
    "M1": ("refuted", quality(SELECTED, "kv8_g16", [400, 400]), quality(CONTROL, "kv8_g16", [400, 400])),
    "M5": ("refuted", quality(SELECTED, "k16v8", [1, 1]), quality(CONTROL, "k16v8", [1, 1])),
    "M8": ("refuted", *(quality(path, "kv8_t16", [500, 500]) for path in TIERS)),
    "M9": ("refuted", cells(BYTES, {"mode": "kv8", "context": "512"}, kv_bytes="1")),
    "M12": ("refuted", page(ROOM, ("| hybrid b | 3 | 27 | 0 | 0 |", "| hybrid b | 3 | 27 | 0 | 1 |"))),
    "M13": ("refuted", cells(NATIVE_CARD, {"context": "file", "row": "0"}, held="9e9")),
    "H1": ("refuted", cells(HYBRID, {"phase": "timed"}, ttft_ms="1")),
}

HEALED = {
    "X2a": ("standing", cells(RTX, {"scenario": "fr"}, original_exact="6")),
    "X3a": ("standing", page(WITNESS, *((f"| {margin} | the reference | **to explain** |", "| 0.0201 | the reference | near tie |")
                                        for margin in ("0.0901", "0.0630", "0.1062")))),
    "X3d": ("standing", page(WITNESS, ("| 0.0092 | the witness | near tie |", "| 0.2092 | the reference | **to explain** |"))),
    "X6a": ("standing", page(EXECUTOR, ("| 242020 | 24111 | 0.0850 |", "| 242020 | 24111 | 0.0450 |"),
                             ("| 16 | 18 | 0.0656 |", "| 16 | 18 | 0.0456 |"))),
    "W2": ("standing", *FASTER),
    "W3c": ("standing", *twice_as_fast(DECODE, campaign="paired")),
    # Without the loss on two GPUs, the third that the sentence names is still not measured.
    "W4": ("untested", *twice_as_fast(PREFILL, campaign="1", phase="measured"),
           cells(RTX_FOUR, {}, decode_tps_vs_BitGPU_pct="30")),
    "W5": ("standing", cells(RTX, {}, ttft_ms_fixed_vs_BitGPU_pct="0"), cells(ARCHITECTURE, {}, ttft_ms_vs_BitGPU_pct="0")),
    "W6b": ("standing", *follows("oneplus", "83")),
    "W6c": ("standing", *follows("nvidia", "83")),
    "W7a": ("standing", cells(SHARING, {"device": "rtx"}, decode_tps_vs_control_pct="2")),
    "W7b2": ("standing", cells(ARCHITECTURE, {"device": "oneplus"}, decode_tps_vs_other_pct="1")),
    "W7c": ("standing", cells(PAIRS, {"reference": "shared"}, saved_ms="5", wins="8")),
    "W7e": ("standing", cells(DECODE, {"campaign": "rotation", "variant": "fusion"}, decode_tps="1000")),
    "N2": ("standing", cells(SUMMARY, {"method": "lut8_k128"}, median_us="0.001")),
    "N4b": ("standing", cells(CROSSOVER, {"rows": "225", "method": "lut8_k128"}, microseconds="1e9")),
    "N6": ("standing", cells(FLOORS, {"method": "panel4"}, fraction_of_floor="0.05")),
    "M2": ("standing", quality(SELECTED, "kv8_g16", *PERFECT), quality(CONTROL, "kv8_g16", *PERFECT)),
    "M3": ("standing", quality(SELECTED, "kv8", *PERFECT), quality(CONTROL, "kv8", *PERFECT)),
    "M4": ("standing", *(quality(path, mode, *PERFECT) for path in (FIRST, SECOND)
                         for mode in ("kv8_first1", "kv8_first8"))),
    "M6": ("standing", quality(FIRST, "kv4", *PERFECT)),
    # One of the three forms that holds is enough for the sentence.
    "M7": ("standing", *(quality(path, "hkv4", *PERFECT) for path in TIERS)),
    "H2": ("standing", cells(HYBRID, {}, decode_tps="30")),
    "H3": ("standing", cells(TIMINGS, {}, decode_tps="100")),
    "H4": ("standing", page(SCALING, ("differed on 4, 3 and 2 requests", "differed on 0, 0 and 0 requests"))),
    "B1": ("standing", cells(PREFILL, {"engine": "BitGPU"}, decode_tps="100"), cells(SHARING, {}, decode_tps_BitGPU="100"),
           cells(CALIBRATION, {}, decode_tps_bitgpu="100"), cells(DECODE, {"engine": "BitGPU"}, decode_tps="100")),
    "B2": ("standing", cells(ARCHITECTURE, {"device": "oneplus"}, decode_tps_vs_other_pct="1"),
           cells(SELECTION, {"vendor": "intel"}, duration_pct="-1")),
}

CANNOT_TURN_RED = {}

# Files that a check reads for the protocol and not for a measure: how many rounds a series has, which machine
# a file comes from, what a near tie is, whether two sessions were paired. Without them it stops: Unreadable.
PROTOCOL = {
    **{name: ("research/hybrid/engine/settings.json",) for name in ("X3a", "X3b", "X3c", "X3d", "X6a", "X6b", "X6c")},
    **{name: ("research/prefill/RTX.fr.md",) for name in ("X2a", "X2b")},
    **{name: ("research/edge/README.md",) for name in ("N1", "N2", "N3", "N4")},
    "H3": (SCALING,),
}
