"""The file of a small vocabulary, written from its record.

The record lists the pairs of a GGUF v3 file that holds a tokenizer and no tensor: a few
keys, the tokens with their types, and the merges. An ordinary token and the two texts of
a merge are given as their bytes, in hexadecimal; a marker, or a token set aside, is given as its text. This
module writes the bytes of the file as llama.cpp lays it out: the header, then each pair.
Nothing here imports the Rust code or reads its output: the tests build the same file
from the same record.
"""
import re
import struct

from reference_record import stop

SCRIPT = "vocabulary_file.py"
# The types of tokens that a record may name, with their numbers in a file.
# `unused` is a token that a hybrid file sets aside: it is written as its text, like a marker.
TYPES = {"normal": 1, "control": 3, "user": 4, "unused": 5}
TOKENS, TOKEN_TYPES, MERGES = "tokenizer.ggml.tokens", "tokenizer.ggml.token_type", "tokenizer.ggml.merges"
BYTES = re.compile(r"(?:[0-9a-f]{2})+")
NUMBER = re.compile(r"[0-9]+")
# What the value of a pair may be, for each type that a record names.
ALLOWED = {
    "STRING": lambda value: True,
    "UINT32": lambda value: NUMBER.fullmatch(value) is not None and int(value) < 1 << 32,
    "BOOL": lambda value: value in ("false", "true"),
}
# A value of a pair: its type, then its bytes.
STORED = {
    "STRING": lambda value: struct.pack("<I", 8) + text(value),
    "UINT32": lambda value: struct.pack("<II", 4, int(value)),
    "BOOL": lambda value: struct.pack("<IB", 7, {"false": 0, "true": 1}[value]),
}


def require(condition, message):
    if not condition:
        stop(SCRIPT, message)


def text(value):
    data = value.encode("utf-8")
    return struct.pack("<Q", len(data)) + data


def alphabet():
    """The character that stands for each byte in the text of an ordinary token. The
    bytes that print, 0x21 to 0x7E, 0xA1 to 0xAC and 0xAE to 0xFF, stand for themselves;
    the 68 others take the code points from 256 on, in the order of the bytes."""
    plain = set(range(0x21, 0x7F)) | set(range(0xA1, 0xAD)) | set(range(0xAE, 0x100))
    others = [byte for byte in range(256) if byte not in plain]
    return [chr(byte) if byte in plain else chr(256 + others.index(byte)) for byte in range(256)]


def written(field, characters, what):
    """The text that a file stores for some bytes given in hexadecimal."""
    require(BYTES.fullmatch(field) is not None, f"{what}: `{field}` is not bytes in hexadecimal")
    return "".join(characters[byte] for byte in bytes.fromhex(field))


def described(record):
    """What a record describes: the pairs in the order of its lines, a list named where
    it stands; the types and the stored texts of the tokens, in the order of their
    numbers; the stored merges, in the order of their ranks."""
    fields = [line.split("\t") for line in record]
    kinds = {kind: [line[1:] for line in fields if line[0] == kind]
             for kind in ("key", "list", "token", "merge")}
    require(sum(map(len, kinds.values())) == len(fields), "a line of the record is of no known kind")
    pairs = [tuple(line[1:]) for line in fields if line[0] in ("key", "list")]
    require(all(len(pair) == 3 and pair[1] in STORED for pair in map(tuple, kinds["key"])),
            "a key of the record is not written as its name, its type and its value")
    for name, kind, value in kinds["key"]:
        require(ALLOWED[kind](value), f"the key {name} has a value that is not a {kind}: `{value}`")
    require(all(pair in ([TOKENS], [TOKEN_TYPES], [MERGES]) for pair in kinds["list"]),
            "a list of the record is not one of the three that a vocabulary stores")
    require(len({pair[0] for pair in pairs}) == len(pairs), "a key is written twice")
    characters, tokens, merges = alphabet(), [], []
    for place, line in enumerate(kinds["token"]):
        require(len(line) == 3 and line[0] == str(place) and line[1] in TYPES and line[2] != "",
                f"token {place} is not written as its number, its type and its text")
        stored = written(line[2], characters, f"token {place}") if line[1] == "normal" else line[2]
        tokens.append((line[1], stored))
    for rank, line in enumerate(kinds["merge"]):
        require(len(line) == 3 and line[0] == str(rank), f"merge {rank} is not written as its rank and two texts")
        merges.append(" ".join(written(side, characters, f"merge {rank}") for side in line[1:]))
    return pairs, tokens, merges


def strings(values):
    return struct.pack("<IIQ", 9, 8, len(values)) + b"".join(text(value) for value in values)


def build(record, more=()):
    """Every byte of the file: the header, then each pair of the record, then each pair
    of `more`, a key with its type and its value that the record does not hold: a text
    of several lines, which a line of a record cannot be. The file has no tensor."""
    pairs, tokens, merges = described(record)
    for name, kind, value in more:
        require(kind in STORED and ALLOWED[kind](value), f"the key {name} has a value that is not a {kind}")
        require(name not in {pair[0] for pair in pairs}, f"the key {name} is in the record already")
    require(len({name for name, _, _ in more}) == len(more), "a key is given twice")
    lists = {
        TOKENS: strings([stored for _, stored in tokens]),
        TOKEN_TYPES: struct.pack("<IIQ", 9, 5, len(tokens)) + b"".join(
            struct.pack("<i", TYPES[kind]) for kind, _ in tokens),
        MERGES: strings(merges),
    }
    out = b"GGUF" + struct.pack("<IQQ", 3, 0, len(pairs) + len(more))
    for pair in pairs:
        out += text(pair[0]) + (lists[pair[0]] if len(pair) == 1 else STORED[pair[1]](pair[2]))
    return out + b"".join(text(name) + STORED[kind](value) for name, kind, value in more)
