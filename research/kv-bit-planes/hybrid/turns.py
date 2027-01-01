"""Conversation tour par tour sur un cache compresse qui n'est jamais relu depuis le texte : y a-t-il un oubli ?

Usage : turns.py modele essai ...   Le scenario est dans scenario.py. Chaque essai tient sa propre conversation : ses reponses entrent
dans son cache et pesent sur la suite. Une page de 128 positions est exacte tant qu'elle s'ecrit, puis compressee une seule fois.
L'essai s'arrete apres BUDGET secondes, garde son cache et reprend au prochain lancement ; code 5 tant qu'il n'est pas fini."""
import json
import os
import sys
import time

import cupy as cp
import numpy as np

from answers import words
from blocks import Layer, attend
from exact import BUDGET, DATA, half, opened
from formats import PAGE, Formats, Plan
from model import header, rms
from scenario import good

ROOM, LIMIT, LAST = int(os.environ.get("ROOM", 160)) * PAGE, 60, 160


class Talk:
    """Un essai : son cache, ses memoires recurrentes, le tour en cours et ce qu'il a dit a chaque tour."""
    def __init__(self, model, tag, name, script):
        self.name, self.plan, self.script = name, Plan(name), script
        assert not self.plan.fine, "relecture des details pas encore ecrite ici"
        self.home = DATA / "tours" / f"{tag}_{name.replace('/', '_')}"
        self.home.mkdir(parents=True, exist_ok=True)
        self.count, self.said, self.waiting, self.kept = 0, [[]], script["tours"][0]["ids"], {}
        self.file = self.home / "etat.npz"
        if self.file.exists():
            with np.load(self.file) as old:
                self.count, self.said, self.waiting = json.loads(str(old["suite"]))
                for index in range(model.layers):
                    self.kept[index] = self.fresh(model, index)
                    for n, x in self.kept[index].items():
                        x[(slice(None), slice(0, self.count)) if model.attends(index) else ...] = cp.asarray(old[f"{index}{n}"])
        else:
            self.kept = {index: self.fresh(model, index) for index in range(model.layers)}

    @staticmethod
    def fresh(m, index):
        if m.attends(index):
            return {n: cp.zeros((m.kv, ROOM, m.head), "f") for n in "kv"}
        return {"line": cp.zeros((3, (2 * m.key_heads + m.value_heads) * m.size), "f"), "memory": cp.zeros((m.value_heads, m.size, m.size), "f")}

    def save(self, model):
        parts = {f"{index}{n}": cp.asnumpy(x[:, :self.count] if model.attends(index) else x) for index, kept in self.kept.items() for n, x in kept.items()}
        np.savez(self.file, suite=json.dumps([self.count, self.said, self.waiting]), **parts)

    def over(self):
        return len(self.said) > len(self.script["tours"])

    def hear(self, best, end):
        """Le mot choisi est ecrit ; a la fin d'une reponse, le message suivant de la personne arrive."""
        now, last = self.said[-1], len(self.said) == len(self.script["tours"])
        now.append(best)
        self.waiting = [best]
        if best == end or len(now) >= (LAST if last else LIMIT):
            self.waiting += [] if best == end else [end]
            self.said.append([])
            if not last:
                self.waiting += self.script["retour"] + self.script["tours"][len(self.said) - 1]["ids"]


def close_page(layer, talk, stop, formats):
    """Compresse la page qui finit a `stop`. Seul le debut d'un cache garde ses 4 positions exactes : les autres pages passent doublees."""
    for n, spec in zip("kv", talk.plan.spec):
        for g, row in enumerate(talk.kept[layer.index][n]):
            page = row[stop - PAGE:stop].copy()
            row[stop - PAGE:stop] = formats.code(n, spec, layer.index, g, page if stop == PAGE else cp.concatenate([page, page]))[-PAGE:]
    formats.last.clear()


def attention(layer, talk, x, formats):
    a, b = talk.count, talk.count + len(x)
    assert b <= ROOM, "conversation plus longue que la place prevue"
    q, gate, k, v = layer.project(x, a)
    kept, out = talk.kept[layer.index], cp.empty_like(q)
    kept["k"][:, a:b], kept["v"][:, a:b] = half(k), half(v)
    edges = sorted({a, b, *range(-(-a // PAGE) * PAGE, b, PAGE)})
    for lo, hi in zip(edges, edges[1:]):
        if lo and lo % PAGE == 0:
            close_page(layer, talk, lo, formats)
        out[:, lo - a:hi - a] = attend(q[:, lo - a:hi - a], kept["k"][:, :hi], kept["v"][:, :hi], lo)
    return layer.leave(out, gate)


def forward(model, talks, formats):
    """Chaque conversation lit ce qui l'attend ; rend le mot le mieux note apres le dernier token de chacune."""
    edges = np.cumsum([0, *(len(one.waiting) for one in talks)])
    h = model.lookup(np.concatenate([one.waiting for one in talks]))
    for index in range(model.layers):
        layer = Layer(model, index)
        for one, a, b in zip(talks, edges, edges[1:]):
            h[a:b] += attention(layer, one, h[a:b], formats) if layer.attends else layer.recur(h[a:b], one.kept[index])
        h += layer.feed(h)
    for one in talks:
        one.count += len(one.waiting)
    return cp.asnumpy(model.scores(rms(h[edges[1:] - 1], model.table("output_norm.weight"), model.eps)).argmax(-1))


def run(tag, names):
    start, model, script = time.time(), opened(tag), json.loads((DATA / "tours_scenario.json").read_text())
    keys = header(model.data)[0]
    end, text = keys["tokenizer.ggml.tokens"].index("<|im_end|>"), words(keys)
    formats, talks, steps = Formats(DATA / f"hyb_matrices_{tag}.npz", model.head), [Talk(model, tag, n, script) for n in names], 0
    print("pret", round(time.time() - start), "s", flush=True)
    while (left := [one for one in talks if not one.over()]) and time.time() - start < BUDGET:
        for one, best in zip(left, forward(model, left, formats)):
            one.hear(int(best), end)
        steps += 1
        if steps in (1, 2, 30):
            print("pas", steps, round(time.time() - start, 1), "s", cp.get_default_memory_pool().total_bytes() >> 20, "Mio", flush=True)
    print(steps, "pas", round(time.time() - start), "s ; tours", [len(one.said) for one in talks], "positions", [one.count for one in talks], flush=True)
    for one in talks:
        if left:
            one.save(model)
            continue
        rows = [{"ou": t["ou"], "message": t["message"], "note": bool(t["attendu"]), "reponse": text([i for i in s if i != end]).strip()}
                for t, s in zip(script["tours"], one.said)]
        for row, t in zip(rows, script["tours"]):
            row["juste"] = good(row["reponse"], t["attendu"], t["interdit"])
        (one.home / "reponses.json").write_text(json.dumps({"positions": one.count, "tours": rows}, ensure_ascii=False, indent=1))
        one.file.unlink(missing_ok=True)
        noted = [r for r in rows if r["note"]]
        print(f"{tag} {one.name:8s} justes {sum(r['juste'] for r in noted)}/{len(noted)} sur {one.count} positions", *(f"| rate ({r['ou']}) : {r['reponse']}" for r in noted if not r["juste"]))
    return 5 if left else 0


if __name__ == "__main__":
    sys.exit(run(sys.argv[1], sys.argv[2:]))
