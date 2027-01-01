"""Construit les jeux 'foreign' (8 x 512) et 'long' (4 x 2048, nombres enfouis puis redemandes)."""
import os
import re
from pathlib import Path
import struct
import unicodedata
import numpy as np
from common import DATA, p, weights

data = weights()
raw = data[:5945120].tobytes()
tag = b"tokenizer.ggml.tokens"
at = raw.index(tag) + len(tag) + 16
vocab = {}
for i in range(p.VOCAB):
    size = struct.unpack_from("<Q", raw, at)[0]
    vocab.setdefault(raw[at + 8:at + 8 + size].decode(), i)
    at += 8 + size


def ids(text):
    text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode()
    out = []
    for word in re.findall(r" ?[A-Za-z]+| ?[0-9]| ?[^A-Za-z0-9 ]+| +", " ".join(text.split())):
        word = word.replace(" ", "Ġ")
        while word:
            j = next(j for j in range(len(word), 0, -1) if word[:j] in vocab)
            out.append(vocab[word[:j]])
            word = word[j:]
    return out


def part(name, start, chars=14000):
    return ids((Path(os.environ["KV_PLANES_TEXTS"]) / f"{name}.txt").read_text(errors="ignore")[start:start + chars])



def main():
    rows = [part(n, s, 4000)[:512] for n, s in (("verne", 60000), ("verne", 250000), ("darwin", 90000), ("darwin", 500000),
                                              ("alice", 50000), ("gpl", 9000), ("argparse", 20000), ("argparse", 70000))]
    np.save(DATA / "foreign_ids.npy", np.array(rows, "<i4"))

    rng = np.random.default_rng(20270101)
    doors = ("blue", "red", "green", "yellow")
    long, digits = [], []
    for name, start in (("verne", 120000), ("darwin", 300000), ("alice", 20000), ("argparse", 40000)):
        numbers = ["".join(str(d) for d in rng.integers(1, 10, 7)) for _ in doors]
        facts = [ids(f" The secret number of the {d} door is {n}.") for d, n in zip(doors, numbers)]
        order = rng.permutation(4)
        asks = [ids(f" Question: what is the secret number of the {doors[i]} door? Answer: {numbers[i]}.") for i in order]
        tail = [t for a in asks for t in a]
        assert len(tail) <= 127
        fill = part(name, start)[:2048 - len(tail) - sum(map(len, facts))]
        seq, cuts = [], (150, 620, 1090, 1560)
        for i, fact in enumerate(facts):
            seq += fill[(cuts[i - 1] if i else 0):cuts[i]] + fact
        seq += fill[cuts[-1]:] + tail
        assert len(seq) == 2048, len(seq)
        mark = np.zeros(2048, np.int8)
        at = 2048 - len(tail)
        for i, a in zip(order, asks):
            last = at + len(a) - 1                         # le point final ; les 7 chiffres sont juste avant
            mark[last - 7:last] = i + 1
            at += len(a)
        long.append(seq)
        digits.append(mark)
    np.save(DATA / "long_ids.npy", np.array(long, "<i4"))
    np.save(DATA / "long_digits.npy", np.array(digits))
    inverse = {i: t for t, i in vocab.items()}
    print("".join(inverse[t] for t in long[0][-128:]).replace("Ġ", " "))
    print("chiffres marques", "".join(inverse[t] for t, m in zip(long[0], digits[0]) if m).replace("Ġ", " "))
    print(np.array(rows).shape, np.array(long).shape)


if __name__ == "__main__":
    main()
