"""The same model file, with its markers written otherwise.

The reference runtime reads a whole conversation at once, and takes a marker typed by a
person for a marker of the template. To know what it makes of the same conversation when a
typed marker is ordinary text, this module gives it the same file under a disguise: the
first byte of each marker becomes a byte that no conversation holds, in the vocabulary and
in what the chat template writes. The runtime then still reads the whole text at once; only
the markers of the template are markers. Nothing here computes a token.
"""
import re
import struct

from hybrid_directory import header

TOKENS, KINDS, TEMPLATE = "tokenizer.ggml.tokens", "tokenizer.ggml.token_type", "tokenizer.chat_template"
# The two kinds of markers in a file: control, and user-defined.
MARKERS = (3, 4)
OPEN, DISGUISE = b"<", b"\x01"
# The markers that the known templates write. One of them also looks for the two marks of a
# think block in an answer: alone between quotes, a mark is what it looks for, and stays.
WRITTEN = re.compile(rb"<(?=\|im_(?:start|end)\|>)|(?<!')<(?=/?think>)|<(?=/?think>(?!'))")


def stored(text):
    """A text as a file holds it: its length, then its bytes."""
    return struct.pack("<Q", len(text)) + text


def replaced(data, old, new):
    """The bytes with one text in the place of another of the same length, found once."""
    if data.count(stored(old)) != 1 or len(old) != len(new):
        raise ValueError(f"{old[:40]!r} is not stored once")
    return data.replace(stored(old), stored(new))


def markers_of(pairs):
    """The markers of a vocabulary, as bytes."""
    return [token.encode("utf-8") for token, kind in zip(pairs[TOKENS][1], pairs[KINDS][1]) if kind in MARKERS]


def disguised(data):
    """The start of a file, its directory included, with its markers under the disguise. The
    length does not change, so every place that the directory states stays true."""
    pairs, _ = header(data)
    for marker in markers_of(pairs):
        if not marker.startswith(OPEN):
            raise ValueError(f"the marker {marker!r} does not begin as the others")
        data = replaced(data, marker, DISGUISE + marker[1:])
    template = pairs[TEMPLATE][1].encode("utf-8")
    return replaced(data, template, WRITTEN.sub(DISGUISE, template))


def shown(text):
    """A text that the template wrote under the disguise, as it is without it."""
    return text.replace(DISGUISE, OPEN)
