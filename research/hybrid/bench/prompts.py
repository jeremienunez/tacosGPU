"""Cut one public text to the length of a point, for one vocabulary. The table keeps
the fingerprint and the length, never the text."""
import functools
import hashlib
import pathlib

import engines

BENCH = pathlib.Path(__file__).parent
KEPT = ("sha256", "tokens", "gap")


class TooShort(engines.Unavailable):
    """The public text does not hold enough tokens. It is never repeated to fill a point."""


def prepare(text, length, encode):
    """The prefix of `text` that gives `length` tokens, or the nearest possible count."""
    total = len(encode(text))
    if total < length:
        raise TooShort(f"the public text gives {total} tokens, the point asks {length}")
    low, high = 0, len(text)  # the longest prefix that does not exceed the length
    while low < high:
        middle = (low + high + 1) // 2
        if len(encode(text[:middle])) <= length:
            low = middle
        else:
            high = middle - 1
    cut = min((low, min(low + 1, len(text))), key=lambda end: abs(len(encode(text[:end])) - length))
    return described(text[:cut], encode(text[:cut]), length)


def described(text, identifiers, length):
    mark = hashlib.sha256(" ".join(map(str, identifiers)).encode()).hexdigest()
    return {"text": text, "identifiers": identifiers, "sha256": mark,
            "tokens": len(identifiers), "gap": len(identifiers) - length}


@functools.cache  # one reading for a campaign, which forgets it when it starts
def public_text(name, encoding):
    if not name:
        raise engines.Unavailable("prompt.text is not set: name the public text to cut")
    path = pathlib.Path(name) if pathlib.Path(name).is_absolute() else BENCH / name
    if not path.is_file():
        raise engines.Unavailable(f"prompt.text names a file that is not on this machine: {name}")
    return path.read_text(encoding=encoding)


def for_point(settings, model, point):
    """The prompt of one point for the vocabulary of one model."""
    if not model.get("vocabulary"):
        raise engines.Unavailable("the model names no vocabulary")
    positions = getattr(engines.module(model["vocabulary"]), "positions", None)
    if positions:  # the tool fills its prompt itself: it is given a number, not a text
        return described("", positions(point["input"]), point["input"])
    text = public_text(settings["text"], settings["encoding"])
    return prepare(text, point["input"], engines.encoder(model["vocabulary"]))
