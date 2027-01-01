"""The control of the study: the mean losses that the edge study recorded, on its own texts.

    python3 control.py Bonsai-1.7B-Q1_0.gguf

The two pairs of texts of 512 tokens are made again by the program of that study, from the
documents of this repository at COMMIT, and their hash must be the recorded one. A loss that is
more than its NEAR away from its record ends the program with 1: the runs made with the same
kernels are then discarded. The agreements are printed and decide nothing.
"""
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
EDGE, TOP = HERE.parent / "edge", HERE.parents[1]
COMMIT, LENGTH = "f0d2a6c", 512
# How far a loss may be from its record. data/control.csv holds five reruns of the recorded program
# with other kernels of its library: they move the two first by 3 % at most and the third by 5.7 %.
# The last was never rerun. A form with other steps or other groups is 28 % away or more, one whose
# values stay exact 5.3 and 6.7 %: `kv8_g32` sees it, and the other forms come from the same code.
NEAR = {"kv8_g32": 0.05, "kv4_g32": 0.05, "a8": 0.15, "kv8_g16": 0.15}
# The bytes of the file that hold its vocabulary.
VOCABULARY = 5945120
# The records of each pair of texts, and the names of our conditions there.
RECORDS = {"first": ("refine", "probe512"), "held out": ("holdout",)}
NAMES = {"kv8_g16": "kv8_g16", "kv8_g32": "kv8", "kv4_g32": "kv4", "a8": "a8"}


def missed(found, recorded):
    """The losses that are too far from their record, or that were not read."""
    return sorted(key for key, loss in recorded.items()
                  if key not in found or not abs(found[key] / loss - 1) <= NEAR[key[0]])


def records(pair):
    """What was recorded for a pair of texts: the hash of its tokens, then the mean loss and the
    agreements of each of our conditions."""
    digest, losses = None, {}
    for name in RECORDS[pair]:
        record = json.loads((EDGE / "data" / f"{name}.json").read_text())
        digest = record["probe"][1]
        known = {row["mode"]: row for row in record["quality"]}
        for ours, theirs in NAMES.items():
            if theirs in known:
                row = known[theirs]
                losses.setdefault(ours, (sum(row["mean_kl"]) / len(row["mean_kl"]), sum(row["matches"])))
    return digest, losses


def texts(header):
    """The tokens of each pair. The program of the edge study reads its documents two folders
    above itself: it is told to stand in a folder that holds those of COMMIT."""
    sys.path.insert(0, str(EDGE))
    import model_probe as probe
    with tempfile.TemporaryDirectory() as folder:
        for name in (*probe.CORPUS, *probe.HELD_OUT):
            path = Path(folder) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(subprocess.run(("git", "-C", str(TOP), "show", f"{COMMIT}:{name}"), capture_output=True, check=True).stdout)
        probe.__file__, probe.LENGTH = str(Path(folder) / "research" / "edge" / "model_probe.py"), LENGTH
        for pair, corpus in zip(RECORDS, (probe.CORPUS, probe.HELD_OUT)):
            probe.CORPUS = corpus
            yield pair, probe.probes(header)


def main(path):
    # A card and its library are only needed here: the checks of the study read the rest.
    import conditions
    from dense import Dense
    from measure import against
    from weights import Weights
    model, found, recorded = Dense(Weights(path)), {}, {}
    wanted = (conditions.REFERENCE, conditions.YARDSTICKS[0], *conditions.KNOWN)
    with open(path, "rb") as file:
        header = file.read(VOCABULARY)
    for pair, ids in texts(header):
        digest, known = records(pair)
        if hashlib.sha256(ids.tobytes()).hexdigest() != digest:
            raise ValueError(f"{pair}: not the texts of the edge study")
        rows = model.last(ids, wanted)
        for condition, values in zip(wanted[1:], against(rows[0], rows[1:], ids, model.scorer())):
            if condition.name in known:
                loss, same = known[condition.name]
                found[condition.name, pair], recorded[condition.name, pair] = float(values[..., 1].mean()), loss
                print(f"{pair:9} {condition.name:8} loss {values[..., 1].mean():.3e}, recorded {loss:.3e}   "
                      f"agreements {int(values[..., 0].sum())}, recorded {same}")
    out = missed(found, recorded)
    print("control missed: " + ", ".join(map(" on ".join, out)) if out else f"control held, {len(recorded)} losses")
    return int(bool(out))


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
