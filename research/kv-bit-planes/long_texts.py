"""Quatre textes a la longueur de contexte que le fichier du modele declare, avec quatre nombres enfouis."""
import struct

import numpy as np

from common import DATA, weights
from texts import ids, part

TAIL = 128
DEPTHS = (0.07, 0.30, 0.53, 0.76)
DOORS = ("blue", "red", "green", "yellow")
SOURCES = (("verne", 120000), ("darwin", 300000), ("alice", 1000), ("pydecimal", 0))


def declared_length(data):
    """La longueur de contexte ecrite dans l'en-tete GGUF."""
    raw = data[:65536].tobytes()
    at = raw.index(b".context_length") + len(b".context_length")
    kind, value = struct.unpack_from("<II", raw, at)
    assert kind == 4, "entier de 32 bits attendu"
    return value


def build(name, start, length, rng):
    """Un texte de `length` identifiants et la marque des chiffres a retrouver (1 a 4, 0 ailleurs)."""
    numbers = ["".join(str(d) for d in rng.integers(1, 10, 7)) for _ in DOORS]
    facts = [ids(f" The secret number of the {d} door is {n}.") for d, n in zip(DOORS, numbers)]
    order = rng.permutation(len(DOORS))
    asks = [ids(f" Question: what is the secret number of the {DOORS[i]} door? Answer: {numbers[i]}.") for i in order]
    tail = [t for ask in asks for t in ask]
    assert len(tail) < TAIL
    room = length - len(tail) - sum(map(len, facts))
    fill = part(name, start, 8 * length)[:room]
    assert len(fill) == room, f"{name} : {len(fill)} identifiants pour {room}"
    cuts = [0] + [int(d * room) for d in DEPTHS]
    row = []
    for a, b, fact in zip(cuts, cuts[1:], facts):
        row += fill[a:b] + fact
    row += fill[cuts[-1]:] + tail
    mark = np.zeros(length, np.int8)
    at = length - len(tail)
    for i, ask in zip(order, asks):
        last = at + len(ask) - 1                       # le point final ; les 7 chiffres sont juste avant
        mark[last - 7:last] = i + 1
        at += len(ask)
    return row, mark


if __name__ == "__main__":
    length = declared_length(weights())
    rng = np.random.default_rng(20270102)
    rows, marks = zip(*(build(name, start, length, rng) for name, start in SOURCES))
    np.save(DATA / "max_ids.npy", np.array(rows, "<i4"))
    np.save(DATA / "max_digits.npy", np.array(marks))
    print(np.array(rows).shape, "chiffres marques", (np.array(marks) > 0).sum(1))
