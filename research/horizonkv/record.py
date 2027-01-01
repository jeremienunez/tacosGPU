"""Keep the printed lines of a probe as the record that the tree of conjectures reads.

    python3 research/horizonkv/record.py LOG > research/horizonkv/data/NAME.json

It copies what the probe printed and computes nothing. The edge probe prints the same lines
without `PLACES`, `BIAS` and `MASS`. A log without an `QUALITY` line is refused.
"""
import json
import sys

LISTS = {"QUALITY": "quality", "PLACES": "places", "BIAS": "bias", "MASS": "mass"}


def record(lines):
    kept = {"processor": None, "probe": [], "corpora": {}, "last_top_ids": []}
    for line in lines:
        name, _, rest = line.rstrip("\n").partition(" ")
        if name == "Core:":                   # the kernels that OpenBLAS chose on that processor
            kept["processor"] = rest
        elif name == "PROBE":                 # hash of the model, hash of the tokens, version of NumPy
            kept["probe"] = rest.split()
        elif name == "CORPUS":
            path, digest = rest.split()
            kept["corpora"][path] = digest
        elif name == "TOP_REFERENCE":
            kept["last_top_ids"] = json.loads(rest)
        elif name in LISTS:
            kept.setdefault(LISTS[name], []).append(json.loads(rest))
    if not kept.get("quality"):
        raise SystemExit("no QUALITY line: this is not the log of a probe that ended")
    return kept


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8") as log:
        document = record(log)
    # One line per condition, so that a reader can compare two records.
    rows = [f" {json.dumps(key)}: " + ("[\n  " + ",\n  ".join(map(json.dumps, value)) + "\n ]"
                                       if key in LISTS.values() else json.dumps(value))
            for key, value in document.items()]
    print("{\n" + ",\n".join(rows) + "\n}")
