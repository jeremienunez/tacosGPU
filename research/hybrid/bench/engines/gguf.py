"""What a GGUF file says of its context and of its cache, read from its header alone.

    context       the positions that the file declares for its model
    cache_values  the values that the KV cache holds for one position

A hybrid file keeps a cache for its attention layers alone: one layer out of
`full_attention_interval`. A file that is not read here gives None: nothing is assumed."""
import functools
import pathlib
import struct

from . import provenance

MAGIC, VERSIONS, WEIGHTS = b"GGUF", (2, 3), "weights"
CODES = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "?", 10: "Q", 11: "q", 12: "d"}
TEXT, LIST = 8, 9
ARCHITECTURE = "general.architecture"


class Header:
    """The keys of a file, one after the other."""

    def __init__(self, file):
        self.file = file

    def number(self, code):
        size = struct.calcsize("<" + code)
        return struct.unpack("<" + code, self.file.read(size))[0]

    def text(self):
        return self.file.read(self.number("Q")).decode("utf-8", "replace")

    def value(self, kind):
        if kind == TEXT:
            return self.text()
        if kind == LIST:
            inner, count = self.number("I"), self.number("Q")
            return [self.value(inner) for _ in range(count)]
        return self.number(CODES[kind])

    def keys(self):
        self.number("Q")  # the tensors, which nothing here reads
        return {self.text(): self.value(self.number("I")) for _ in range(self.number("Q"))}


def read(path):
    """The context and the cache of a file; None when it is not a GGUF file that says both."""
    state = pathlib.Path(path).stat()
    return once(str(path), state.st_size, state.st_mtime_ns)


@functools.lru_cache(maxsize=None)
def once(path, size, changed):
    """One reading for each state of a file: a vocabulary takes a moment to go through."""
    try:
        with open(path, "rb") as file:
            header = Header(file)
            if file.read(len(MAGIC)) != MAGIC or header.number("I") not in VERSIONS:
                return None
            return told(header.keys())
    except (KeyError, struct.error):
        return None


def told(keys):
    family = keys[ARCHITECTURE]
    layers, heads = keys[family + ".block_count"], keys[family + ".attention.head_count_kv"]
    if isinstance(heads, list):  # one count for each layer, zero where there is no cache
        heads = sum(heads)
    else:
        heads *= layers // keys.get(family + ".full_attention_interval", 1)
    values = heads * (keys[family + ".attention.key_length"] + keys[family + ".attention.value_length"])
    return {"context": keys[family + ".context_length"], "cache_values": values}


def of(job):
    """The same for the weights of a job, by its provenance record; None without them."""
    if not job["provenance"].get("record"):
        return None
    weights = provenance.admitted(job)[1]["files"].get(WEIGHTS)
    return weights and read(weights)
