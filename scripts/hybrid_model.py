"""Read the file of a hybrid model for the reference: its keys, its tensors, its tables.

A table of these files is stored rotated: W_f = W D H, with D a row of signs and H a
normalized Walsh-Hadamard matrix by groups. `plain` gives W back: each stored row is
rotated, then multiplied by the signs. With W, every product of the graph is y = W x.
`stored` and `fold` give what the other writing needs: the rows as they are in the file
and the signs to put on the input. Keys and checks follow llama-model.cpp of PrismML
llama.cpp, commit cec1602. Shares no code with the engine. Needs Python 3.9 only.
"""
import struct

from hybrid_ptq import rotate, rows as ternary_rows

SCALARS = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "?", 10: "Q", 11: "q", 12: "d"}
STRING, ARRAY, PTQ, F32, ALIGNMENT = 8, 9, 143, 0, 32
FAMILY, ROTATION = "qwen35.", "prism.hadamard."
LOOKUP, OUTPUT, OUT_OF_MEMORY = "token_embd.weight", "output.weight", "ssm_out.weight"
DECAY_BIAS = "ssm_dt.bias"
TRANSFORM, AXIS = "normalized-sylvester-walsh-hadamard", "input-last-dimension"
# What this reference does not compute: a file that asks for it is refused, not guessed.
UNREAD = (FAMILY + "attention.recurrent_layers", FAMILY + "nextn_predict_layers",
          FAMILY + "rope.scaling.type", FAMILY + "rope.scaling.factor")
DEFAULT_INTERVAL, DEFAULT_BASE = 4, 10000.0


def parse(data):
    """The keys of a GGUF v3 file and its tensors: storage, sizes (input first), bytes."""
    at = 4

    def take(code):
        nonlocal at
        value = struct.unpack_from("<" + code, data, at)[0]
        at += struct.calcsize("<" + code)
        return value

    def text():
        nonlocal at
        size = take("Q")
        at += size
        return data[at - size:at].decode("utf-8")

    def value(kind):
        if kind == STRING:
            return text()
        if kind == ARRAY:
            inner, count = take("I"), take("Q")
            return [value(inner) for _ in range(count)]
        return take(SCALARS[kind])

    if data[:4] != b"GGUF" or take("I") != 3:
        raise ValueError("not a GGUF v3 file")
    tensors, pairs = take("Q"), take("Q")
    keys = {}
    for _ in range(pairs):
        key = text()
        keys[key] = value(take("I"))
    entries = []
    for _ in range(tensors):
        name = text()
        sizes = [take("Q") for _ in range(take("I"))]
        entries.append((name, sizes, take("I"), take("Q")))
    start, found = -(-at // ALIGNMENT) * ALIGNMENT, {}
    for name, sizes, storage, offset in entries:
        count = 1
        for size in sizes:
            count *= size
        size = count * 4 if storage == F32 else count // 128 * 28
        found[name] = (storage, sizes, data[start + offset:start + offset + size])
    return keys, found


class Model:
    def __init__(self, data):
        self.keys, self.tensors = parse(data)
        for name in list(self.keys) + list(self.tensors):
            extra = name.endswith((".scale", ".input_scale", ".bias")) and not name.endswith(DECAY_BIAS)
            if name in UNREAD or extra:
                raise ValueError(f"{name}: not computed by this reference")
        key = lambda name, default=None: self.keys.get(FAMILY + name, default)
        self.layers, self.width, self.ff = key("block_count"), key("embedding_length"), key("feed_forward_length")
        self.heads = key("attention.head_count")
        self.kv_heads = key("attention.head_count_kv", self.heads)
        self.head = key("attention.key_length", self.width // self.heads)
        if key("attention.value_length", self.head) != self.head:
            raise ValueError("attention.value_length is not attention.key_length")
        self.rot, self.sections = key("rope.dimension_count", self.head), key("rope.dimension_sections")
        self.theta, self.eps = key("rope.freq_base", DEFAULT_BASE), key("attention.layer_norm_rms_epsilon")
        self.kernel, self.state = key("ssm.conv_kernel"), key("ssm.state_size")
        self.key_heads, self.value_heads = key("ssm.group_count"), key("ssm.time_step_rank")
        self.interval = key("full_attention_interval", DEFAULT_INTERVAL)
        if key("ssm.inner_size") != self.state * self.value_heads or self.value_heads % self.key_heads:
            raise ValueError("the heads of the recurrent blocks do not fit ssm.inner_size")
        self.vocabulary = self.tensors[LOOKUP][1][1]
        self.rotation()
        self.cache = {}

    def rotation(self):
        """The keys of the rotation: its group, its signs by width, the tables that it covers."""
        key = lambda name, default=None: self.keys.get(ROTATION + name, default)
        self.version, self.tied = key("version"), key("tied_output", False)
        self.block, self.grouped = key("block_size"), key("gdn_v_grouped", False)
        self.folded, self.inverse = set(key("weight_names", [])), set(key("inverse_weight_names", []))
        if self.version not in (1, 2) or (self.version == 2) != self.tied:
            raise ValueError("prism.hadamard.version and tied_output do not agree")
        if key("transform") != TRANSFORM or key("axis") != AXIS or self.inverse - {LOOKUP}:
            raise ValueError("a rotation that this reference does not compute")
        if self.tied == (OUTPUT in self.tensors):
            raise ValueError("a shared output table and output.weight do not agree")
        self.signs, at, self.explicit = {}, 0, key("sign_mode") == "explicit"
        values = key("sign_values", []) if self.explicit else []
        for width in key("sign_widths", []) if self.explicit else []:
            self.signs[width], at = [float(sign) for sign in values[at:at + width]], at + width
        if at != len(values) or any(abs(sign) != 1.0 for row in self.signs.values() for sign in row):
            raise ValueError("prism.hadamard.sign_values does not hold one sign per width")

    def recurrent(self, block):
        return (block + 1) % self.interval != 0

    @property
    def output(self):
        """The table of the output scores: its own, or the table of the tokens."""
        return OUTPUT if OUTPUT in self.tensors else LOOKUP

    def gains(self, name):
        storage, sizes, payload = self.tensors[name]
        return list(struct.unpack(f"<{len(payload) // 4}f", payload))

    def matrix(self, name):
        """A table of 32-bit values: one row per output."""
        flat, width = self.gains(name), self.tensors[name][1][0]
        return [flat[at:at + width] for at in range(0, len(flat), width)]

    def ternary(self, name):
        return self.tensors[name][0] == PTQ

    def stored(self, name):
        """The rows of a ternary table as the file holds them."""
        if ("stored", name) not in self.cache:
            storage, sizes, payload = self.tensors[name]
            self.cache["stored", name] = ternary_rows(payload, sizes[1], sizes[0])
        return self.cache["stored", name]

    def signs_of(self, width):
        """One sign per column of a table of this width."""
        if not self.explicit:
            return [1.0] * width
        if width not in self.signs:
            raise ValueError(f"no signs for a table of width {width}")
        return self.signs[width]

    def fold(self, name):
        """The signs put on the input of a product by this table before it is rotated, or
        None when the table is used as it is stored."""
        if name in self.folded or (name == LOOKUP and self.tied):
            return self.signs_of(self.tensors[name][1][0])
        return None

    def plain(self, name):
        """The rows of a table brought back to the plain basis, in its own order of columns."""
        if ("plain", name) not in self.cache:
            signs = self.fold(name)
            if signs is None and name in self.inverse:
                signs = self.signs_of(self.tensors[name][1][0])
            rows = self.stored(name)
            if signs:
                rows = [[value * sign for value, sign in zip(rotate(row, self.block), signs)] for row in rows]
            self.cache["plain", name] = rows
        return self.cache["plain", name]

    def enter(self, name, x):
        """A vector in the order of the columns of a table. The output table of a recurrent
        block may hold its value heads grouped by key head, where the graph tiles them."""
        repeat = self.value_heads // self.key_heads
        if not (name.endswith(OUT_OF_MEMORY) and self.grouped and repeat > 1 and name in self.folded):
            return x
        size, out = self.state, []
        for head in range(self.key_heads):
            for copy in range(repeat):
                start = size * (head + self.key_heads * copy)
                out += x[start:start + size]
        return out
