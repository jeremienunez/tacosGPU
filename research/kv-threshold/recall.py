"""Numbers to find again, far back in a long text.

    python3 recall.py MODEL.gguf TOKENIZE SOURCES OUT

NUMBERS lines such as "The access code of the red fox is 4829137" are spread over a novel.
The text ends with the list of the codes in another order. A number is found when each of
its digits is the first choice of the model after the digits that come before it: that is
what the model would write if it were left to answer. Each animal comes in four colours, so
that a cache that blurs its keys mixes up two lines that look alike.
"""
import json
import random
import sys
from pathlib import Path

import numpy as np

from texts import LENGTH, Tokens, frozen, passage

DIGITS, SEED = 7, 20270101
WORDS = {
    "fr": (("renard", "héron", "castor", "lézard", "corbeau", "blaireau", "faucon", "hérisson"),
           ("rouge", "bleu", "vert", "jaune"), "Le code d'accès du {} est {}",
           "Les codes d'accès, dans un autre ordre :", "- le {} : {}", "{animal} {colour}"),
    "en": (("fox", "heron", "beaver", "lizard", "raven", "badger", "falcon", "hedgehog"),
           ("red", "blue", "green", "yellow"), "The access code of the {} is {}",
           "The access codes, in another order:", "- the {}: {}", "{colour} {animal}"),
}
# The passages are not those of the other trials, which start at 0.3 of each book.
PLACES = {"fr": (("pg5097.txt", 0.45), ("pg5097.txt", 0.6), ("pg5097.txt", 0.75), ("pg13951.txt", 0.45), ("pg13951.txt", 0.6)),
          "en": (("pg2701.txt", 0.45), ("pg2701.txt", 0.6), ("pg2701.txt", 0.75), ("pg1342.txt", 0.45), ("pg1342.txt", 0.6))}


def lines(language, seed):
    """The sentences that give the codes, then the title and the lines that ask for them."""
    animals, colours, told, title, asked, name = WORDS[language]
    draw = random.Random(f"{SEED}-{language}-{seed}")
    names = [name.format(animal=animal, colour=colour) for animal in animals for colour in colours]
    draw.shuffle(names)
    codes = ["".join(str(draw.randrange(10)) for _ in range(DIGITS)) for _ in names]
    order = list(range(len(names)))
    draw.shuffle(order)
    return [told.format(*pair) for pair in zip(names, codes)], title, \
        [asked.format(names[i], codes[i]) for i in order], order, codes


def pieces(tokens, rows):
    """The tokens of each line that ends with a digit, its line feed included."""
    feed = tokens("\n")[0]
    found, piece = [], []
    for token in tokens("\n".join(rows) + "\n"):
        piece.append(token)
        if token == feed:
            found.append(piece)
            piece = []
    if len(found) != len(rows) or piece:
        raise ValueError("a line feed is not a token of its own")
    return found, feed


def written(tokens, novel, language, seed):
    """The tokens of one text, where each answer starts, and where its number was told.
    `novel` holds the tokens of the passage that separates the lines."""
    told, title, asked, order, codes = lines(language, seed)
    rows, feed = pieces(tokens, told + asked)
    title, rows, asked = tokens("\n" + title + "\n"), rows[:len(told)], rows[len(told):]
    zero = tokens("0")[0]
    for row, code in zip(rows, codes):
        if [token - zero for token in row[-DIGITS - 1:-1]] != [int(digit) for digit in code]:
            raise ValueError("a digit is not a token of its own")
    share = (LENGTH - sum(map(len, (title, *rows, *asked))) - len(rows)) // len(rows)
    ids, places = [], []
    for n, row in enumerate(rows):
        ids += novel[n * share:(n + 1) * share] + [feed] + row
        places.append(len(ids) - DIGITS - 1)
    ids += title
    answers = []
    for row in asked:
        ids += row
        answers.append(len(ids) - DIGITS - 1)
    return ids, answers, [places[i] for i in order]


def main(model, program, sources, out):
    out, tokens = Path(out), Tokens(program, model)
    out.mkdir(parents=True, exist_ok=True)
    for language, places in PLACES.items():
        for seed, (book, where) in enumerate(places):
            novel = tokens(passage(Path(sources) / "books", book, where))
            ids, answers, told = written(tokens, novel, language, seed)
            name = f"recall-{language}-{seed + 1}"
            np.savez(out / f"{name}.npz", ids=np.asarray(ids, "<i8"), answers=answers, told=told)
            print(json.dumps({"text": name, "tokens": len(ids), "numbers": len(answers), "sha256": frozen(ids)}), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
