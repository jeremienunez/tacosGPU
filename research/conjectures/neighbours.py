"""Tables built from passage and conjecture vectors."""
import argparse
import csv
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import corpus  # noqa: E402


def _round4(value):
    return round(float(value), 4) + 0.0


def _format(value):
    return f"{_round4(value):.4f}"


def nearest(leaves, leaf_vectors, passages, passage_vectors, count=8):
    """For each leaf, the closest passages, best first."""
    if count <= 0 or not leaves or not passages:
        return []
    sims = np.asarray(leaf_vectors) @ np.asarray(passage_vectors).T
    rows = []
    for index, leaf in enumerate(leaves):
        scores = sims[index]
        order = sorted(
            range(len(passages)),
            key=lambda j: (-_round4(scores[j]), passages[j].id),
        )
        for rank, j in enumerate(order[:count], start=1):
            rows.append((leaf["id"], rank, _round4(scores[j]), passages[j]))
    return rows


SET_ASIDE = ("CHANGELOG", "TODO", "README.md")


def _decimals(passage):
    return set(corpus.decimals(passage.text, passage.path.endswith(".fr.md") or None))


def _eligible(passage):
    """A passage that reports measurements: a unit, two decimal numbers, and not a journal page."""
    if passage.path.startswith(SET_ASIDE) or passage.path.endswith(".check.md"):
        return False
    return corpus.measured(passage.text, passage.path.endswith(".fr.md") or None)


def uncovered(leaves, leaf_vectors, passages, passage_vectors, count=60):
    """The measured passages farthest from every leaf, farthest first."""
    indices = [i for i, passage in enumerate(passages) if _eligible(passage)]
    if count <= 0 or not leaves or not indices:
        return []
    sims = np.asarray(leaf_vectors) @ np.asarray(passage_vectors)[indices].T
    rows = []
    for column, index in enumerate(indices):
        best = min(((-_round4(sims[row, column]), leaf["id"]) for row, leaf in enumerate(leaves)))
        rows.append((-best[0] + 0.0, best[1], passages[index]))
    rows.sort(key=lambda row: (row[0], row[2].id))
    return rows[:count]


def _tension(one, other, similarity, floor):
    (a, in_a), (b, in_b) = one, other
    if similarity < floor or a.path == b.path or a.id == b.id or not in_a & in_b:
        return None
    if not in_a - in_b or not in_b - in_a:
        return None
    if b.id < a.id:
        a, b, in_a, in_b = b, a, in_b, in_a
    return (similarity, a, b, tuple(sorted(in_a - in_b)), tuple(sorted(in_b - in_a)))


def tensions(passages, passage_vectors, floor=0.80, count=80, block=512):
    """Close measured passages of different pages that share a figure and differ on others."""
    indices = [i for i, passage in enumerate(passages) if _eligible(passage)]
    if count <= 0 or len(indices) < 2:
        return []
    kept = [(passages[i], _decimals(passages[i])) for i in indices]
    vectors = np.asarray(passage_vectors)[indices]
    block = max(1, int(block))
    rows = []
    for start in range(0, len(kept), block):
        for local, scores in enumerate(vectors[start:start + block] @ vectors.T):
            i = start + local
            for j in np.nonzero(scores >= float(floor) - 1e-4)[0]:
                row = _tension(kept[i], kept[j], _round4(scores[j]), floor) if j > i else None
                if row:
                    rows.append(row)
    rows.sort(key=lambda row: (-row[0], row[1].id, row[2].id))
    return rows[:count]


def excerpt(text, length=160):
    """One line, white space collapsed, cut with an ellipsis when needed."""
    flat = " ".join(text.split())
    length = max(0, int(length))
    if len(flat) <= length:
        return flat
    return flat[:length] + "…"


def _write(path, header, rows):
    with open(path, "w", encoding="utf-8", newline="") as handle:
        writer = csv.writer(handle, lineterminator="\n")
        writer.writerow(header)
        writer.writerows(rows)


def main(argv=None):
    parser = argparse.ArgumentParser(description="Write passage tables from vectors.")
    parser.add_argument("--also", nargs="+", action="extend", default=[],
                        metavar="DIR", help="extra directory to read pages from")
    args = parser.parse_args(argv)
    import embed  # here: the tables can be tested without the vectors
    also = tuple(args.also)
    passages, passage_vectors = embed.passages_and_vectors(also, send=False)
    leaves, leaf_vectors = embed.conjectures_and_vectors(send=False)

    link_rows = []
    for leaf_id, rank, similarity, passage in nearest(
            leaves, leaf_vectors, passages, passage_vectors):
        link_rows.append((
            leaf_id, rank, _format(similarity), passage.path, passage.heading,
            passage.id, excerpt(passage.text),
        ))

    coverage_rows = []
    for similarity, leaf_id, passage in uncovered(
            leaves, leaf_vectors, passages, passage_vectors):
        coverage_rows.append((
            _format(similarity), leaf_id, passage.path, passage.heading,
            passage.id, excerpt(passage.text),
        ))

    tension_rows = []
    for similarity, a, b, only_a, only_b in tensions(passages, passage_vectors):
        tension_rows.append((
            _format(similarity), a.path, b.path,
            " ".join(only_a[:8]), " ".join(only_b[:8]),
            a.id, b.id, excerpt(a.text), excerpt(b.text),
        ))

    _write(HERE / "links.csv",
           ("conjecture", "rank", "similarity", "path", "heading",
            "passage", "excerpt"), link_rows)
    _write(HERE / "coverage.csv",
           ("similarity", "nearest_conjecture", "path", "heading",
            "passage", "excerpt"), coverage_rows)
    _write(HERE / "tensions.csv",
           ("similarity", "path_a", "path_b", "only_a", "only_b",
            "passage_a", "passage_b", "excerpt_a", "excerpt_b"),
           tension_rows)

    print(f"links.csv: {len(link_rows)} rows")
    print(f"coverage.csv: {len(coverage_rows)} rows")
    print(f"tensions.csv: {len(tension_rows)} rows")


if __name__ == "__main__":
    main()
