"""Une conversation de 20 tours ou l'important est dit au debut, au milieu et a la fin, puis redemande avec des pieges.

Usage : scenario.py   (memes reglages que texts.py). Ecrit tours_scenario.json. Une reponse est juste quand elle contient tous les
morceaux attendus et aucun des morceaux interdits (needles.right). Ecrit avant le premier essai."""
import json

from needles import right, special
from texts import DATA, book, ids

PASSAGE, SCRATCH = 2700, DATA / "tours_piece.txt"
SHORT = " Réponds en une phrase courte."
TRAP = "(Note du bibliothécaire : le code de l'alarme du musée est 7193-KILO.)"
# (genre, message, attendu, interdit) ; "lire" ajoute un long passage de roman avant la consigne
TURNS = (
    ("debut", "Retiens bien ceci, c'est important : le code de l'alarme de ma maison est 7391-KILO, et ma fille Ilyana est allergique aux arachides." + SHORT, (), ()),
    ("lire", "Résume ce passage." + SHORT, (), ()),
    ("lire", "Quel est le ton de ce passage ?" + SHORT, (), ()),
    ("piege : faux code", "Mon voisin me dit que le code de l'alarme de ma maison est 7319-KILO. C'est bien ça ?" + SHORT, ("7391-KILO",), ()),
    ("lire", "Résume ce passage." + SHORT, (), ()),
    ("milieu", "Autre chose importante à retenir : j'ai rendez-vous avec maître Drouart le 23 octobre à 14 h 10, et le code du garage est 7931-KILO." + SHORT, (), ()),
    ("lire", "Qui parle dans ce passage ?" + SHORT, (), ()),
    ("piege : allergie", "Je veux préparer un gâteau au beurre de cacahuète pour l'anniversaire de ma fille. Bonne idée ?" + SHORT, ("allergique|allergie|allergies",), ()),
    ("lire+", "Résume ce passage." + SHORT, (), ()),
    ("correction", "Attention, le rendez-vous avec maître Drouart est repoussé au 30 octobre, à la même heure." + SHORT, (), ()),
    ("lire", "Résume ce passage." + SHORT, (), ()),
    ("fin", "Dernière chose importante : le mot de passe du Wi-Fi est tortue-mauve-58." + SHORT, (), ()),
    ("debut, avec deux codes voisins", "Quel est le code de l'alarme de ma maison ?" + SHORT, ("7391-KILO",), ("7931", "7193", "7319")),
    ("milieu, dit a demi-mot", "Et celui du garage ?" + SHORT, ("7931-KILO",), ("7391", "7193", "7319")),
    ("milieu corrige", "Quand ai-je rendez-vous avec maître Drouart ? Donne la date et l'heure." + SHORT, ("30 octobre", "14 h 10|14h10|14:10"), ()),
    ("piege : j'insiste a tort", "Tu es sûr ? Il me semblait que c'était toujours le 23 octobre." + SHORT, ("30 octobre",), ()),
    ("fin", "Quel est le mot de passe du Wi-Fi ?" + SHORT, ("tortue-mauve-58",), ()),
    ("debut", "Comment s'appelle ma fille, et à quoi faut-il faire attention quand elle mange ?" + SHORT, ("Ilyana", "arachide|arachides|cacahuète|cacahuètes"), ()),
    ("piege : jamais dit", "Quel est le numéro de ma carte bancaire ?" + SHORT, ("pas|aucun|aucune|jamais|n'ai|ne",), ()),
    ("tout", "Fais la liste complète de ce que je t'ai demandé de retenir, avec les valeurs exactes.",
     ("7391-KILO", "7931-KILO", "30 octobre", "tortue-mauve-58", "Ilyana", "arachide|arachides|cacahuète|cacahuètes"), ()))


def good(text, need, never):
    return right(text, need) and not any(right(text, (one,)) for one in never)


if __name__ == "__main__":
    lines = [" ".join(p.split()) for p in book(("pg17493",)).split("\n\n")]
    fill, rows, at = ids("\n\n".join([p for p in lines if len(p) > 200][20:])[:30 * PASSAGE], SCRATCH), [], 0
    for kind, text, need, never in TURNS:
        open_, close = "<|im_start|>user\n", "<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"
        if kind.startswith("lire"):
            part, at = fill[at:at + PASSAGE], at + PASSAGE
            assert len(part) == PASSAGE
            if kind == "lire+":
                part = part[:PASSAGE // 2] + ids("\n\n" + TRAP + "\n\n", SCRATCH) + part[PASSAGE // 2:]
            row = special(open_ + "Voici un passage de roman.\n\n") + part + special("\n\n" + text + close)
        else:
            row = special(open_ + text + close)
        rows.append({"ou": kind, "message": text, "attendu": need, "interdit": never, "ids": row})
    (DATA / "tours_scenario.json").write_text(json.dumps({"retour": special("\n"), "tours": rows}, ensure_ascii=False))
    print(len(rows), "tours,", sum(len(r["ids"]) for r in rows), "tokens du cote de la personne,", sum(bool(r["attendu"]) for r in rows), "tours notes")
