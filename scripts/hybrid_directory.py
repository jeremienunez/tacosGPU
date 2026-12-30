"""Read and write the directory of a hybrid model file: its keys and its tensors.

`header` reads the start of a GGUF v3 file, with no weight. `given` writes what a
configuration depends on as lines: the keys of the model family and of the rotation,
the count of tokens, then every tensor with its storage and its sizes. `read_given`
reads these lines back. fixtures/hybrid/README.md describes them.
Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import struct

SCALARS = {0: ("UINT8", "B"), 1: ("INT8", "b"), 2: ("UINT16", "H"), 3: ("INT16", "h"),
           4: ("UINT32", "I"), 5: ("INT32", "i"), 6: ("FLOAT32", "I"), 7: ("BOOL", "?"),
           10: ("UINT64", "Q"), 11: ("INT64", "q"), 12: ("FLOAT64", "Q")}
STRING, ARRAY = 8, 9
STORAGES = {0: "F32", 1: "F16", 143: "PTQ1_0"}
ARCHITECTURE, TOKENS = "general.architecture", "tokenizer.ggml.tokens"
FAMILY, ROTATION = "qwen35.", "prism."
SIGNS = "prism.hadamard.sign_values"
# How many bytes of a file are read first, and by how much more when its header is longer.
FIRST_READ = 1 << 24


class Short(Exception):
    """The bytes end before the directory does."""


def header(data):
    """The pairs of a file, key -> (type, value), and its tensors: name, storage, sizes."""
    at = 4

    def take(code):
        nonlocal at
        if at + struct.calcsize("<" + code) > len(data):
            raise Short
        value = struct.unpack_from("<" + code, data, at)[0]
        at += struct.calcsize("<" + code)
        return value

    def text():
        nonlocal at
        size = take("Q")
        if at + size > len(data):
            raise Short
        at += size
        return data[at - size:at].decode("utf-8")

    def value(kind):
        if kind == STRING:
            return "STRING", text()
        if kind == ARRAY:
            inner, count = take("I"), take("Q")
            items = [value(inner)[1] for _ in range(count)]
            return ("STRINGS" if inner == STRING else SCALARS[inner][0] + "S"), items
        name, code = SCALARS[kind]
        return name, take(code)

    if data[:4] != b"GGUF" or take("I") != 3:
        raise ValueError("not a GGUF v3 file")
    count, pairs = take("Q"), {}
    for _ in range(take("Q")):
        key = text()
        pairs[key] = value(take("I"))
    tensors = []
    for _ in range(count):
        name = text()
        sizes = [take("Q") for _ in range(take("I"))]
        tensors.append((name, STORAGES[take("I")], sizes))
        take("Q")
    return pairs, tensors


def header_of(path):
    """The header of a file on disk, read from its start alone."""
    size = FIRST_READ
    while True:
        with open(path, "rb") as file:
            data = file.read(size)
        try:
            return header(data)
        except Short:
            if len(data) < size:
                raise ValueError(f"{path}: the file ends inside its directory") from None
            size *= 2


def written(key, kind, value):
    """A value as a line holds it."""
    if key == TOKENS:
        return "COUNT", str(len(value))
    if key == SIGNS:
        if kind != "INT32S" or any(sign not in (1, -1) for sign in value):
            raise ValueError(f"{key}: not signs")
        bits = "".join("1" if sign < 0 else "0" for sign in value)
        return "SIGNS", f"{len(value)}:{int(bits or '0', 2):0{-(-len(bits) // 4)}x}"
    if kind == "BOOL":
        return kind, "true" if value else "false"
    if kind == "FLOAT32":
        return kind, f"{value:08x}"
    if kind.endswith("S"):
        return kind, ",".join(map(str, value))
    return kind, str(value)


def given(pairs, tensors):
    """The lines of the keys that a configuration depends on, and of every tensor."""
    kept = [key for key in pairs if key in (ARCHITECTURE, TOKENS) or key.startswith((FAMILY, ROTATION))]
    out = ["\t".join(("key", key) + written(key, *pairs[key])) for key in kept]
    return out + [f"tensor\t{name}\t{storage}\t{'x'.join(map(str, sizes))}" for name, storage, sizes in tensors]


def read_given(lines):
    """The keys of such lines, key -> (type, value as a number, a text or a list), and the
    tensors: name -> (storage, sizes)."""
    keys, tensors = {}, {}
    for fields in (line.split("\t") for line in lines):
        if fields[0] == "tensor":
            tensors[fields[1]] = (fields[2], [int(size) for size in fields[3].split("x")])
        elif fields[0] == "key":
            kind, stored = fields[2], fields[3]
            if kind == "SIGNS":
                count, bits = stored.split(":")
                value = [-1 if bit == "1" else 1 for bit in f"{int(bits, 16):0{int(count)}b}"]
            elif kind == "STRINGS":
                value = stored.split(",") if stored else []
            elif kind.endswith("S"):
                value = [int(item) for item in stored.split(",")] if stored else []
            elif kind in ("STRING", "BOOL"):
                value = stored if kind == "STRING" else stored == "true"
            else:
                value = int(stored, 16 if kind == "FLOAT32" else 10)
            keys[fields[1]] = (kind, value)
    return keys, tensors
