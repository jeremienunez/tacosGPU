"""Reponses entieres d'un modele hybride dont le cache est compresse : ressort-il la bonne information ?

Usage : answers.py lire modele essai          lit le document de needles.py et garde son cache et ses memoires
        answers.py ecrire modele essai ...    ecrit la reponse a chaque question, mot par mot, et les note
L'essai s'applique des le premier token : une page de 128 positions est exacte tant qu'elle s'ecrit, compressee ensuite, et tout
le reste, memoires recurrentes comprises, suit. Le mot choisi est toujours le mieux note. L'ecriture s'arrete apres BUDGET
secondes et reprend au prochain lancement ; code de sortie 5 tant qu'elle n'est pas finie."""
import json
import os
import sys
import time

import cupy as cp
import numpy as np

from blocks import Layer, attend
from exact import BUDGET, CHUNK, DATA, half, opened
from formats import PAGE, Formats, Plan, read
from model import header, rms
from needles import LENGTH, right

NEW, ROOM = int(os.environ.get("NEW", 90)), 2 * PAGE


def place(tag, name):
    return DATA / "reponses" / f"{tag}_{name.replace('/', '_')}"


def parts(size, length=LENGTH):
    return [slice(lo, min(lo + size, length)) for lo in range(0, length, size)]


def read_attention(layer, h, plan, formats):
    """Le document sur son propre cache compresse ; rend les cles et les valeurs telles que la suite les lira."""
    m, share = layer.m, layer.m.heads // layer.m.kv
    made = [layer.project(h[part], part.start) for part in parts(CHUNK)]
    q, k, v = (cp.concatenate([row[j] for row in made], 1) for j in (0, 2, 3))
    gate, new, out = cp.concatenate([row[1] for row in made]), (half(k), half(v)), cp.empty_like(q)
    kept = [cp.empty_like(x) for x in new]
    for g in range(m.kv):
        rows = slice(share * g, share * (g + 1))
        for j in (0, 1):
            kept[j][g] = formats.code("kv"[j], plan.spec[j], layer.index, g, new[j][g])
        for part in parts(PAGE):
            y, _ = read(plan, q[rows, part].reshape(-1, m.head), [x[g, part] for x in new], [x[g, :part.start] for x in kept], None)
            out[rows, part] = y.reshape(share, PAGE, m.head)
    for part in parts(CHUNK):
        h[part] += layer.leave(out[:, part], gate[part])
    return kept


def read_document(tag, name):
    start, model, home, plan = time.time(), opened(tag), place(tag, name), Plan(name)
    assert not plan.fine, "relecture des details pas encore ecrite ici"
    home.mkdir(parents=True, exist_ok=True)
    formats, ids = Formats(DATA / f"hyb_matrices_{tag}.npz", model.head), np.load(DATA / "reponses_document.npy")
    h = cp.concatenate([model.lookup(ids[part]) for part in parts(CHUNK)])
    for index in range(model.layers):
        layer = Layer(model, index)
        if layer.attends:
            kept = dict(zip("kv", read_attention(layer, h, plan, formats)))
            np.savez(home / f"{index}.npz", **{n: cp.asnumpy(x.astype("e")) for n, x in kept.items()})
            formats.last.clear()
        else:
            kept = layer.fresh()
            for part in parts(CHUNK):
                h[part] += layer.recur(h[part], kept)
            np.savez(home / f"{index}.npz", **{n: cp.asnumpy(x) for n, x in kept.items()})
        for part in parts(CHUNK):
            h[part] += layer.feed(h[part])
        del layer, kept
        cp.get_default_memory_pool().free_all_blocks()
    print("lu", tag, name, round(time.time() - start), "s", cp.get_default_memory_pool().total_bytes() >> 20, "Mio", flush=True)


class Answer:
    """Une question posee a un essai : ses memoires, ses propres cles et valeurs, et les tokens deja ecrits."""
    def __init__(self, name, asked, said, ends):
        self.name, self.plan, self.asked, self.said, self.ends = name, Plan(name), asked, said, ends
        self.waiting, self.count, self.states, self.own = asked["ids"] + said, 0, {}, {}

    def over(self):
        return len(self.said) >= NEW or bool(self.said) and self.said[-1] in self.ends

    def take(self):
        """Prochains tokens a lire, sans jamais chevaucher deux pages."""
        size = PAGE - self.count % PAGE
        now, self.waiting = self.waiting[:size], self.waiting[size:]
        return now


def attention(layer, one, x, known, formats):
    """Les tokens x d'une reponse sur le document puis sur la reponse elle-meme, dont la page pleine est compressee."""
    a, b = one.count, one.count + len(x)
    q, gate, *new = layer.project(x, LENGTH + a)
    for j in (0, 1):
        own = one.own.setdefault((layer.index, j), cp.zeros((layer.m.kv, ROOM, layer.m.head), "f"))
        if a == PAGE:
            for g in range(len(own)):                     # la page est doublee : les 4 premieres positions d'un cache restent exactes, pas les siennes
                own[g, :PAGE] = formats.code("kv"[j], one.plan.spec[j], layer.index, g, cp.concatenate([own[g, :PAGE]] * 2))[PAGE:]
        own[:, a:b] = half(new[j])
        known[j][:, LENGTH:LENGTH + b] = own[:, :b].astype("e")
    return layer.leave(attend(q, *(x[:, :LENGTH + b].astype("f") for x in known), LENGTH + a), gate)


def forward(model, answers, caches, formats):
    """Lit les tokens en attente de chaque reponse ; rend le mieux note apres le dernier."""
    now = [one.take() for one in answers]
    edges = np.cumsum([0, *map(len, now)])
    h = model.lookup(np.concatenate(now))
    for index in range(model.layers):
        layer = Layer(model, index)
        for one, a, b in zip(answers, edges, edges[1:]):
            known = caches[one.name][index]
            if layer.attends:
                h[a:b] += attention(layer, one, h[a:b], known, formats)
            else:
                if index not in one.states:
                    one.states[index] = {n: x.copy() for n, x in known.items()}
                h[a:b] += layer.recur(h[a:b], one.states[index])
        h += layer.feed(h)
    for one, ids in zip(answers, now):
        one.count += len(ids)
    return cp.asnumpy(model.scores(rms(h[edges[1:] - 1], model.table("output_norm.weight"), model.eps)).argmax(-1))


def cache(model, home):
    """Le cache lu du document, avec la place de la suite ; en 16 bits sur la carte, comme dans llama.cpp."""
    found = []
    for index in range(model.layers):
        file = np.load(home / f"{index}.npz")
        if model.attends(index):
            found.append([cp.zeros((model.kv, LENGTH + ROOM, model.head), "e") for _ in "kv"])
            for x, n in zip(found[-1], "kv"):
                x[:, :LENGTH] = cp.asarray(file[n])
        else:
            found.append({n: cp.asarray(file[n]) for n in file.files})
    return found


def words(keys):
    """Ce qui rend le texte d'une suite de tokens : le codage par octets de GPT-2."""
    plain = [*range(33, 127), *range(161, 173), *range(174, 256)]
    back = {chr(b): b for b in plain} | {chr(256 + i): b for i, b in enumerate(b for b in range(256) if b not in plain)}
    table = keys["tokenizer.ggml.tokens"]
    return lambda ids: b"".join(bytes(back[c] for c in table[i]) if all(c in back for c in table[i]) else table[i].encode() for i in ids).decode(errors="replace")


def write(tag, names):
    start, model, asked = time.time(), opened(tag), json.loads((DATA / "reponses_questions.json").read_text())
    keys = header(model.data)[0]
    ends = {keys["tokenizer.ggml.eos_token_id"], keys["tokenizer.ggml.tokens"].index("<|im_end|>")}
    formats, text = Formats(DATA / f"hyb_matrices_{tag}.npz", model.head), words(keys)
    files = {name: place(tag, name) / "ecrit.json" for name in names}
    said = {name: json.loads(f.read_text()) if f.exists() else [[] for _ in asked] for name, f in files.items()}
    answers = [Answer(name, *pair, ends) for name in names for pair in zip(asked, said[name])]
    caches, steps = {name: cache(model, place(tag, name)) for name in names}, 0
    print("pret", round(time.time() - start), "s", flush=True)
    while (left := [one for one in answers if not one.over()]) and time.time() - start < BUDGET:
        for one, best in zip(left, forward(model, left, caches, formats)):
            if not one.waiting:
                one.said.append(int(best))
                one.waiting = [int(best)]
        steps += 1
        if steps == 2:
            print("deux pas faits", round(time.time() - start), "s", cp.get_default_memory_pool().total_bytes() >> 20, "Mio", flush=True)
    for name, f in files.items():
        f.write_text(json.dumps(said[name]))
    print(steps, "pas", round(time.time() - start), "s ; reponses en cours", len(left), flush=True)
    if left:
        return 5
    for name in names:
        rows = [{"ou": a["ou"], "question": a["question"], "reponse": text([i for i in s if i not in ends]).strip()} for a, s in zip(asked, said[name])]
        for row, a in zip(rows, asked):
            row["juste"] = right(row["reponse"], a["attendu"])
        (place(tag, name) / "reponses.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1))
        print(f"{tag} {name:8s} justes {sum(r['juste'] for r in rows)}/{len(rows)}", *("" if r["juste"] else f"| rate ({r['ou']}) : {r['reponse']}" for r in rows))
    return 0


if __name__ == "__main__":
    if sys.argv[1] == "lire":
        sys.exit(read_document(sys.argv[2], sys.argv[3]))
    sys.exit(write(sys.argv[2], sys.argv[3:]))
