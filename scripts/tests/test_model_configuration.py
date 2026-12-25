"""model_configuration.py reproduces the two records and refuses what contradicts them.

No model file: the script reads the reference manifest of the pinned model and the small
manifest of fixtures/configuration. Each case alters a copy of the reference manifest, or
of a record, at one place, so that each part of each control is seen to refuse alone.
The cases of the small manifest hold what a manifest says of the size of its tensors, of
its list of tokens and in its header line: a manifest that describes a file that the
reader of the engine refuses must give no record. The last cases give the exact checks of
the two plans a wrong word.
"""
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import attention_mirror  # noqa: E402
import model_configuration  # noqa: E402
import position_mirror  # noqa: E402
from model_census import census, header_counts, tensor_kinds  # noqa: E402
from model_memory import read_lines, read_manifest  # noqa: E402
from operator_float32 import bits, from_bits  # noqa: E402

FIXTURES = SCRIPTS.parent / "fixtures"
PINNED = FIXTURES / "bonsai-1.7b" / "configuration.tsv"
SMALL_MANIFEST = FIXTURES / "configuration" / "small_manifest.tsv"
SMALL = FIXTURES / "configuration" / "small_model.tsv"
MANIFEST = (FIXTURES / "bonsai-1.7b" / "reference_directory.tsv").read_text(encoding="utf-8")
SMALL_TEXT = SMALL_MANIFEST.read_text(encoding="utf-8")
RECORDED = PINNED.read_text(encoding="utf-8")
COUNTS = {"qwen3.block_count": 28, "qwen3.embedding_length": 2048,
          "qwen3.attention.head_count_kv": 8, "qwen3.attention.key_length": 128,
          "qwen3.attention.value_length": 128, "qwen3.context_length": 32768,
          "qwen3.feed_forward_length": 6144, "qwen3.attention.head_count": 16,
          "qwen3.rope.scaling.original_context_length": 8192}
WORDS = {"qwen3.attention.layer_norm_rms_epsilon": "358637bd", "qwen3.rope.freq_base": "49742400",
         "qwen3.rope.scaling.factor": "40800000"}
SCALING, TOKENS = "qwen3.rope.scaling.type", "tokenizer.ggml.tokens"
LAST_LINE = "general.file_type\tUINT32\t40\n"


def meta(key, kind, stored):
    return f"meta\t{key}\t{kind}\t{stored}\n"


def added(line):
    """One more line after the last pair of the manifest."""
    return [(LAST_LINE, LAST_LINE + line)]


def key_cases():
    """One alteration of a key, and a part of the refusal that it must cause."""
    cases = [([("general.architecture\tSTRING\t5:feca88b3", "general.architecture\tSTRING\t5:feca88b4")],
              "the architecture is not qwen3")]
    for key, value in COUNTS.items():
        line = meta(key, "UINT32", value)
        cases.append(([(line, "")], f"{key}: absent"))
        for other in (meta(key, "UINT64", value), meta(key, "UINT32", 0), meta(key, "UINT32", -1),
                      meta(key, "UINT32", 1 << 32), meta(key, "UINT32", "00000000128")):
            cases.append(([(line, other)], f"{key}: not a positive UINT32"))
    for key, word in WORDS.items():
        line = meta(key, "FLOAT32", word)
        cases.append(([(line, "")], f"{key}: absent"))
        for other in (meta(key, "FLOAT64", word), meta(key, "FLOAT32", word[:7]),
                      meta(key, "FLOAT32", word + "0"), meta(key, "FLOAT32", "1.0")):
            cases.append(([(line, other)], f"{key}: not a FLOAT32"))
    tokens = f"{TOKENS}\tARRAY\tSTRING:151669:"
    scaling = meta(SCALING, "STRING", "4:c965c636")
    return cases + [
        ([(f"meta\t{TOKENS}\tARRAY\tSTRING:151669:2583175:91f173c1\n", "")], f"{TOKENS}: absent"),
        ([(tokens, f"{TOKENS}\tARRAY\tINT32:151669:")], "not a list of texts"),
        ([(tokens, f"{TOKENS}\tSTRING\tSTRING:151669:")], "not a list of texts"),
        ([(tokens, f"{TOKENS}\tARRAY\tSTRING:0:")], f"{TOKENS}: empty"),
        ([(tokens, f"{TOKENS}\tARRAY\tSTRING:-5:")], f"{TOKENS}: invalid length"),
        ([(scaling, "")], f"{SCALING}: absent"),
        ([(scaling, meta(SCALING, "UINT32", 4))], f"{SCALING}: not a text"),
        ([(scaling, meta(SCALING, "STRING", "4:c965c637"))], f"{SCALING}: only yarn is read"),
        ([(scaling, meta(SCALING, "STRING", "6:c965c636"))], f"{SCALING}: only yarn is read"),
        (added(meta("qwen3.rope.dimension_count", "UINT32", 128)), "a key of the model that is not read"),
        (added(meta("qwen3.rope.scaling.yarn_beta_fast", "FLOAT32", "42000000")), "that is not read"),
        (added(meta("qwen3.", "UINT32", 1)), "qwen3.: a key of the model that is not read"),
        (added(meta("prism.hadamard.version", "UINT32", 1)), "folded weights are not read"),
        (added(meta("prism.", "UINT32", 1)), "prism.: folded weights are not read"),
    ]


def plan_cases():
    """One alteration that the keys survive and that the two plans refuse."""
    epsilon, base, factor = (meta(key, "FLOAT32", word) for key, word in WORDS.items())
    key, value = (meta(f"qwen3.attention.{name}_length", "UINT32", 128) for name in ("key", "value"))
    cases = [([(epsilon, epsilon.replace("358637bd", word))], "layer_norm_rms_epsilon: not zero or more")
             for word in ("b58637bd", "80000001", "7f800000", "ff800000", "7fc00000")]
    cases += [([(base, base.replace("49742400", word))], "qwen3.rope.freq_base: not over 1")
              for word in ("3f800000", "3f000000", "00000000", "c9742400", "7f800000", "7fc00000")]
    cases += [([(factor, factor.replace("40800000", word))], "qwen3.rope.scaling.factor: InvalidScale")
              for word in ("3f7fffff", "00000000", "c0800000", "7f800000", "7fc00000", "7f7fffff",
                           "7f7ffffe", "7f7ffffd")]
    return cases + [
        ([(value, value.replace("128", "64"))], "keys and values of different lengths"),
        ([(key, key.replace("128", "64"))], "keys and values of different lengths"),
        ([("head_count\tUINT32\t16", "head_count\tUINT32\t12")], "do not divide"),
        ([("head_count_kv\tUINT32\t8", "head_count_kv\tUINT32\t5")], "do not divide"),
        ([(key, key.replace("128", "127")), (value, value.replace("128", "127"))],
         "qwen3.attention.key_length: an odd number of values in a head"),
    ]


def tensor_cases():
    """Each sort of tensor absent, stored otherwise and with each dimension wrong alone, in
    the first and in the last block; then the tensors that are not read."""
    figures = {"embedding": 2048, "feed_forward": 6144, "head": 128, "heads": 16, "kv_heads": 8,
               "vocabulary": 151669}
    outside, block = tensor_kinds(figures)
    named = outside + [(f"blk.{index}.{name}", kind, dims) for index in (0, 27) for name, kind, dims in block]
    cases = []
    for name, kind, dims in named:
        shape = "x".join(map(str, dims))
        line = f"tensor\t{name}\t{kind}\t{shape}\t"
        other = {"Q1_0": "F32", "F32": "F16"}[kind]
        cases.append(([(line, f"tensor\t{name}x\t{kind}\t{shape}\t")], f"{name}: absent"))
        cases.append(([(line, f"tensor\t{name}\t{other}\t{shape}\t")], f"{name}: stored as {other}"))
        for wrong in ([dims[0] + 128] + dims[1:], dims[:-1] + [dims[-1] + 1], dims + [1], dims[::-1] + [1]):
            wrong = "x".join(map(str, wrong))
            cases.append(([(line, f"tensor\t{name}\t{kind}\t{wrong}\t")], f"{name}: [{wrong.replace('x', ', ')}]"))
        if len(dims) == 2:
            cases.append(([(line, f"tensor\t{name}\t{kind}\t{dims[0]}\t")], f"{name}: [{dims[0]}], the keys say"))
    assert len(named) == 2 + 2 * 11 and len(cases) == 6 * len(named) + 1 + 2 * 7, len(cases)
    unread = ["output.weight", "blk.0.attn_q.bias", "blk.3.attn_qkv.weight", "rope_freqs.weight",
              "blk.28.attn_q.weight", "blk.41.attn_k.weight", "blk.00.attn_q.weight",
              "blk.027.attn_q.weight", "blk.+1.attn_q.weight", "blk..attn_q.weight", "blk.1",
              "blk.1.attn_q.weightx", "blk.00000000001.attn_q.weight",
              "blk.18446744073709551616.attn_k.weight", "xblk.0.attn_norm.weight"]
    cases += [(added(f"tensor\t{name}\tF32\t2048\t0\t8192\tpayload=00000000\n"),
               f"{name}: a tensor that is not read") for name in unread]
    block_count = meta("qwen3.block_count", "UINT32", 28)
    return cases + [
        ([(block_count, block_count.replace("28", "29"))], "blk.28.attn_norm.weight: absent"),
        # The file lists the tensors of a block by name: the keys come first.
        ([(block_count, block_count.replace("28", "27"))], "blk.27.attn_k.weight: a tensor that is not read"),
        ([("STRING:151669:2583175", "STRING:151670:2583175")], "token_embd.weight: [2048, 151669]"),
    ]


# The values at the edge of what is read give a record: the key and the word that it holds.
ACCEPTED = [("attention.layer_norm_rms_epsilon", "358637bd", word) for word in
            ("00000000", "80000000", "00000001", "7f7fffff")]
ACCEPTED += [("rope.freq_base", "49742400", word) for word in ("3f800100", "7f7fffff")]
ACCEPTED += [("rope.scaling.factor", "40800000", word) for word in ("3f800000", "7f7ffffc")]
# The limit that docs/POSITIONS.md states: with an extension, a base this close to 1 is
# refused by the exact check of the plan, though the engine reads it.
TOO_CLOSE_TO_ONE = ("rope.freq_base\tFLOAT32\t49742400", "rope.freq_base\tFLOAT32\t3f800001",
                    "position oracle: plan: pairs")

# A manifest that stays coherent but is another model: the recorded line that no longer holds.
OTHER_MODEL = [
    ("qwen3.context_length\tUINT32\t32768", "qwen3.context_length\tUINT32\t16384",
     "recorded `key\tqwen3.context_length\tUINT32\t32768`, computed"),
    ("layer_norm_rms_epsilon\tFLOAT32\t358637bd", "layer_norm_rms_epsilon\tFLOAT32\t358637be",
     "computed `key\tqwen3.attention.layer_norm_rms_epsilon\tFLOAT32\t358637be`"),
    ("scaling.factor\tFLOAT32\t40800000", "scaling.factor\tFLOAT32\t40000000",
     "computed `key\tqwen3.rope.scaling.factor\tFLOAT32\t40000000`"),
]


def small(blocks=2, width=256, heads=6, kv_heads=2, head=64, feed_forward=512, tokens=5):
    """The manifest of a model of these figures, written here apart from the script: with
    no argument, the lines of fixtures/configuration/small_manifest.tsv. A 1-bit table
    takes 18 bytes for each 128 values, a gain 4 bytes; a text is stored after 8 bytes."""
    queries, keys = heads * head, kv_heads * head
    pairs = [("general.architecture", "STRING", "5:feca88b3"), ("general.name", "STRING", "5:b484c517"),
             ("qwen3.block_count", "UINT32", blocks), ("qwen3.context_length", "UINT32", 4096),
             ("qwen3.embedding_length", "UINT32", width),
             ("qwen3.feed_forward_length", "UINT32", feed_forward),
             ("qwen3.attention.head_count", "UINT32", heads),
             ("qwen3.attention.head_count_kv", "UINT32", kv_heads),
             (SCALING, "STRING", "4:c965c636"), ("qwen3.rope.scaling.factor", "FLOAT32", "40000000"),
             ("qwen3.rope.scaling.original_context_length", "UINT32", 1024),
             ("qwen3.rope.freq_base", "FLOAT32", "461c4000"),
             ("qwen3.attention.layer_norm_rms_epsilon", "FLOAT32", "3727c5ac"),
             ("qwen3.attention.key_length", "UINT32", head),
             ("qwen3.attention.value_length", "UINT32", head),
             ("tokenizer.ggml.model", "STRING", "4:50c09584"),
             (TOKENS, "ARRAY", f"STRING:{tokens}:{8 * tokens + 11}:00000000")]
    in_a_block = [("attn_k", "Q1_0", [width, keys]), ("attn_k_norm", "F32", [head]),
                  ("attn_norm", "F32", [width]), ("attn_output", "Q1_0", [queries, width]),
                  ("attn_q", "Q1_0", [width, queries]), ("attn_q_norm", "F32", [head]),
                  ("attn_v", "Q1_0", [width, keys]), ("ffn_down", "Q1_0", [feed_forward, width]),
                  ("ffn_gate", "Q1_0", [width, feed_forward]), ("ffn_norm", "F32", [width]),
                  ("ffn_up", "Q1_0", [width, feed_forward])]
    tensors = [("output_norm.weight", "F32", [width]), ("token_embd.weight", "Q1_0", [width, tokens])]
    tensors += [(f"blk.{block}.{name}.weight", kind, dims)
                for block in range(blocks) for name, kind, dims in in_a_block]
    lines, total = [], 0
    for name, kind, dims in tensors:
        count = dims[0] * (dims[1] if len(dims) > 1 else 1)
        size, more = (count // 128 * 18, f"\tblocks={count // 128}") if kind == "Q1_0" else (count * 4, "")
        shape = "x".join(map(str, dims))
        lines.append(f"tensor\t{name}\t{kind}\t{shape}\t0\t{size}\tpayload=00000000{more}\n")
        total += size
    header = (f"header\tversion=3\talignment=32\tpairs={len(pairs)}\ttensors={len(tensors)}"
              f"\ttensor_bytes={total}\n")
    return header + "".join(meta(*pair) for pair in pairs) + "".join(lines)


EMBD = "tensor\ttoken_embd.weight\tQ1_0\t256x5\t0\t180\tpayload=00000000\tblocks=10\n"
GAINS = "tensor\toutput_norm.weight\tF32\t256\t0\t1024\tpayload=00000000\n"
# The last tensor that the census looks at, and the last line of the manifest.
LAST_READ = "tensor\tblk.1.ffn_down.weight\tQ1_0\t512x256\t0\t18432\tpayload=00000000\tblocks=1024\n"
LAST_WRITTEN = "tensor\tblk.1.ffn_up.weight\tQ1_0\t256x512\t0\t18432\tpayload=00000000\tblocks=1024\n"


def size_cases():
    """One size of one tensor of the small model wrong alone: its bytes, or its blocks."""
    cases = [(EMBD, EMBD.replace("\t180\t", f"\t{size}\t"), "token_embd.weight: invalid byte count")
             for size in (0, 162, 179, 181, 198, 5120)]
    cases += [(EMBD, EMBD.replace("blocks=10", blocks), "token_embd.weight: invalid blocks")
              for blocks in ("blocks=11", "blocks=9", "blocks=010", "blocks=10.0", "blocks=", "block=10")]
    cases += [(EMBD, EMBD.replace("\tblocks=10", ""), "token_embd.weight: invalid blocks"),
              # Eleven blocks and their 198 bytes agree with each other, not with 256 x 5 values.
              (EMBD, EMBD.replace("\t180\t", "\t198\t").replace("blocks=10", "blocks=11"),
               "token_embd.weight: invalid blocks")]
    cases += [(GAINS, GAINS.replace("\t1024\t", f"\t{size}\t"), "output_norm.weight: invalid byte count")
              for size in (0, 512, 1023, 1025, 2048)]
    return cases + [
        (LAST_READ, LAST_READ.replace("\t18432\t", "\t18450\t"), "blk.1.ffn_down.weight: invalid byte count"),
        (LAST_READ, LAST_READ.replace("blocks=1024", "blocks=1025"), "blk.1.ffn_down.weight: invalid blocks"),
    ]


# A wrong size that the header line follows: its bytes add up, and the census alone refuses it.
SIZES_FOLLOWED = [
    ([(EMBD, EMBD.replace("\t180\t", "\t0\t")), ("tensor_bytes=190644", "tensor_bytes=190464")],
     "token_embd.weight: invalid byte count"),
    ([(GAINS, GAINS.replace("\t1024\t", "\t2048\t")), ("tensor_bytes=190644", "tensor_bytes=191668")],
     "output_norm.weight: invalid byte count"),
    ([(LAST_READ, LAST_READ.replace("\t18432\t", "\t18450\t")), ("tensor_bytes=190644", "tensor_bytes=190662")],
     "blk.1.ffn_down.weight: invalid byte count"),
]


def token_cases():
    """The list of tokens: a count, the bytes of its texts and their checksum, and no less."""
    four, checksum, short = "not four fields", "invalid checksum", "under 8 bytes for each text"
    cases = [("STRING:5", four), ("STRING:5:51", four), ("STRING:5:51:00000000:0", four),
             ("STRING:5:0:00000000", short), ("STRING:5:39:00000000", short),
             ("STRING:5::00000000", "invalid length"), ("STRING:5:-1:00000000", "invalid length")]
    cases += [(f"STRING:5:51:{word}", checksum)
              for word in ("", "0000000", "000000000", "0000000g", "0000000A", "0x000000")]
    return [("STRING:5:51:00000000", new, f"{TOKENS}: {message}") for new, message in cases]


# Five empty texts, and the largest size that a file can state: both are lists of 5 texts.
TOKENS_ACCEPTED = ("STRING:5:40:00000000", "STRING:5:18446744073709551615:ffffffff")


def duplicate_cases():
    """A field after the sixth that gives the type, the size or the dimensions again."""
    declared_otherwise = EMBD.replace("\tQ1_0\t", "\tF32\t")[:-1] + "\tkind=Q1_0\n"
    cases = [(EMBD, declared_otherwise, "token_embd.weight: duplicate tensor field")]
    cases += [(EMBD, EMBD[:-1] + f"\t{field}\n", "token_embd.weight: duplicate tensor field")
              for field in ("kind=Q1_0", "bytes=180", "dims=256x5")]
    # The same for a field after the sixth: the last one would be read, the first one dropped.
    cases += [(EMBD, EMBD.replace(field, twice), "token_embd.weight: a field given twice")
              for field, twice in (("blocks=10", "blocks=11\tblocks=10"), ("blocks=10", "blocks=10\tblocks=10"),
                                   ("payload=00000000", "payload=00000000\tpayload=00000000"))]
    return cases + [(LAST_WRITTEN, LAST_WRITTEN[:-1] + "\tkind=Q1_0\n",
                     "blk.1.ffn_up.weight: duplicate tensor field"),
                    (LAST_WRITTEN, LAST_WRITTEN[:-1] + "\tblocks=1024\n",
                     "blk.1.ffn_up.weight: a field given twice")]


HEADER_LINE = "header\tversion=3\talignment=32\tpairs=17\ttensors=24\ttensor_bytes=190644\n"
# A pair that the script does not read: with it the small model has 18 pairs.
ONE_MORE = "meta\tgeneral.file_type\tUINT32\t40\n"
ONE_MORE_COUNTED = [(GAINS, ONE_MORE + GAINS), ("pairs=17", "pairs=18")]


def header_cases():
    """The header line, once, counts what the other lines hold: the version of the file, its
    pairs, its tensors and the bytes of its tensors."""
    stated = (("version", 3, (2, 4, "03", "")), ("pairs", 17, (16, 18, 0, "017", "+17", "")),
              ("tensors", 24, (23, 25, 310, "")), ("tensor_bytes", 190644, (190643, 190645, 0, 190824)))
    cases = [(f"{name}={right}", f"{name}={wrong}", f"header: {name} is not {right}")
             for name, right, wrongs in stated for wrong in wrongs]
    cases += [(f"\t{name}={right}", "", f"header: {name} is not {right}") for name, right, _ in stated[:3]]
    # One more pair than the header counts.
    cases.append((GAINS, ONE_MORE + GAINS, "header: pairs is not 18"))
    cases += [(HEADER_LINE, twice, "header: 2 lines")
              for twice in (HEADER_LINE + HEADER_LINE,
                            HEADER_LINE.replace("pairs=17", "pairs=99") + HEADER_LINE,
                            HEADER_LINE + HEADER_LINE.replace("tensors=24", "tensors=99"))]
    cases.append((LAST_WRITTEN, LAST_WRITTEN + HEADER_LINE, "header: 2 lines"))
    return cases + [(field, twice, "header: a field given twice")
                    for field, twice in (("pairs=17", "pairs=99\tpairs=17"), ("pairs=17", "pairs=17\tpairs=17"),
                                         ("tensors=24", "tensors=24\ttensors=24"),
                                         ("alignment=32", "alignment=32\talignment=32"),
                                         ("tensor_bytes=190644", "tensor_bytes=190644\ttensor_bytes=190644"))]


# Heads of queries and values in a head, over the limit of the script: the first even
# number past it, then longer ones.
LONG_HEADS = ((64, 258), (1, 384), (1, 1024), (1, 4096))
# 216 models that a file can hold: every row of a 1-bit table is a multiple of 128 values.
WIDTHS = (128, 256, 384, 512, 1024, 2048)
FEED_FORWARDS = (128, 512, 640, 1536, 6144, 8192)
HEADS = ((2, 1, 64), (2, 2, 64), (6, 2, 64), (16, 8, 128), (1, 1, 128), (8, 4, 32))


def refusal(path, text):
    """What the script does of a manifest before it computes a table: the keys, the two
    plans, the census, the header. The refusal, or None."""
    path.write_text(text, encoding="utf-8")
    try:
        held = read_lines(path)
        pairs, tensors, _ = read_manifest(path, lines=held)
        read = model_configuration.read_keys(pairs)
        model_configuration.plans(read)
        census(read, tensors)
        header_counts(held, pairs, tensors)
    except SystemExit as refused:
        return str(refused.code)
    return None


def read_while_replaced(path, first, second):
    """What the script answers, and how many times it opens the manifest, when the file is
    replaced as soon as it is opened: the first opening still reads the first text, a later
    one would read the second. The lines, or the refusal."""
    path.write_text(first, encoding="utf-8")
    other = path.with_name("replacement.tsv")
    other.write_text(second, encoding="utf-8")
    opened, real = [], Path.open

    def counted(self, *arguments, **named):
        stream = real(self, *arguments, **named)
        if self == path:
            opened.append(arguments)
            if len(opened) == 1:
                os.replace(other, path)
        return stream

    Path.open = counted
    try:
        answer = model_configuration.lines(path)
    except SystemExit as refused:
        answer = str(refused.code)
    finally:
        Path.open = real
    return answer, len(opened)


def aligned_and_not(path):
    """Each of the 216 models is accepted. Each one with one row moved off a multiple of
    128, every size of the manifest following, is refused by naming the first such row:
    the width, the feed-forward and the queries in turn."""
    problems, models = [], [(width, feed_forward, shape) for width in WIDTHS
                            for feed_forward in FEED_FORWARDS for shape in HEADS]
    for index, (width, feed_forward, (heads, kv_heads, head)) in enumerate(models):
        figures = {"width": width, "feed_forward": feed_forward, "heads": heads, "kv_heads": kv_heads,
                   "head": head, "tokens": 5 + index}
        found = refusal(path, small(**figures))
        if found is not None:
            problems.append(f"aligned model {index} refused: {found}")
        off = (1, 64, 127)[index // 36 % 3]
        moved, name = [({"width": width + off}, "token_embd.weight"),
                       ({"feed_forward": feed_forward + off}, "blk.0.ffn_down.weight"),
                       ({"head": head + 2}, "blk.0.attn_output.weight")][(index + index // 6) % 3]
        found = refusal(path, small(**{**figures, **moved}))
        if found != f"model_configuration.py: {name}: invalid Q1_0 row":
            problems.append(f"model {index} with {moved}: {found}")
    return len(models), problems


def limit_memory():
    import resource
    limit = 96 * 1024 * 1024
    resource.setrlimit(resource.RLIMIT_AS, (limit, limit))


def run(*arguments, limit=False):
    script = str(SCRIPTS / "model_configuration.py")
    return subprocess.run([sys.executable, script, *map(str, arguments)], capture_output=True,
                          text=True, preexec_fn=limit_memory if limit else None)


def altered(text, places):
    for old, new in places:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    return text


def wrong_word(function, change):
    """The plan or the table of a mirror, with one word moved by one step."""
    return lambda *arguments: change(function(*arguments))


def one_step(value):
    return from_bits(bits(value) + 1)


def exact_checks_refuse():
    """A wrong word from the second writing never reaches a record."""
    manifest = FIXTURES / "bonsai-1.7b" / "reference_directory.tsv"
    assert len(model_configuration.lines(manifest)) == 38
    faults = [
        (attention_mirror, "plan", lambda shape: shape._replace(scale=one_step(shape.scale))),
        (position_mirror, "plan", lambda plan: plan._replace(theta_scale=one_step(plan.theta_scale))),
        (position_mirror, "plan", lambda plan: plan._replace(freq_scale=one_step(plan.freq_scale))),
        (position_mirror, "plan", lambda plan: plan._replace(ramp=(plan.ramp[0] + 1.0, plan.ramp[1]))),
        (position_mirror, "plan", lambda plan: plan._replace(magnitude=one_step(plan.magnitude))),
        (position_mirror, "table", lambda entries: entries[:-1] + [one_step(entries[-1])]),
        (position_mirror, "table", lambda entries: [one_step(entries[0])] + entries[1:]),
    ]
    for module, name, change in faults:
        right = getattr(module, name)
        setattr(module, name, wrong_word(right, change))
        try:
            model_configuration.lines(manifest)
        except SystemExit as refusal:
            assert str(refusal.code), (name, refusal)
        else:
            raise AssertionError(f"a wrong {name} of {module.__name__} was written")
        finally:
            setattr(module, name, right)
    assert len(model_configuration.lines(manifest)) == 38
    return len(faults)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    for record, source in ((PINNED, ()), (SMALL, ("--manifest", SMALL_MANIFEST))):
        committed = run(*source, "--check", record)
        assert committed.returncode == 0 and "38 lines identical" in committed.stdout, committed
    assert run().returncode != 0
    # The record of one model is not the record of the other.
    assert run("--check", SMALL).returncode != 0
    assert run("--manifest", SMALL_MANIFEST, "--check", PINNED).returncode != 0

    manifest, record = work / "manifest.tsv", work / "record.tsv"
    incoherent = key_cases() + plan_cases() + tensor_cases()
    for places, message in incoherent:
        manifest.write_text(altered(MANIFEST, places), encoding="utf-8")
        refused = run("--manifest", manifest, "--write", record)
        assert refused.returncode != 0 and message in refused.stderr, (places, refused)
        assert not record.exists(), places
    for old, new, message in OTHER_MODEL + [TOO_CLOSE_TO_ONE]:
        manifest.write_text(altered(MANIFEST, [(old, new)]), encoding="utf-8")
        refused = run("--manifest", manifest, "--check", PINNED)
        assert refused.returncode != 0 and message in refused.stderr, (old, refused)
    for key, old, new in ACCEPTED:
        manifest.write_text(altered(MANIFEST, [(f"{key}\tFLOAT32\t{old}", f"{key}\tFLOAT32\t{new}")]),
                            encoding="utf-8")
        written = run("--manifest", manifest, "--write", record)
        assert written.returncode == 0 and "38 lines" in written.stdout, (key, new, written)
        assert f"key\tqwen3.{key}\tFLOAT32\t{new}\n" in record.read_text(encoding="utf-8"), (key, new)
        record.unlink()

    lines = [line for line in RECORDED.splitlines() if not line.startswith("#")]
    assert len(lines) == 38
    for line in lines:
        record.write_text(altered(RECORDED, [(line + "\n", line + "0\n")]), encoding="utf-8")
        refused = run("--check", record)
        assert refused.returncode != 0 and f"recorded `{line}0`" in refused.stderr, (line, refused)
    record.write_text(RECORDED.rsplit("census\t", 1)[0], encoding="utf-8")
    shorter = run("--check", record)
    assert shorter.returncode != 0 and "37 recorded lines, 38 computed" in shorter.stderr, shorter
    record.write_text(RECORDED + "census\ttensors=310\n", encoding="utf-8")
    longer = run("--check", record)
    assert longer.returncode != 0 and "39 recorded lines, 38 computed" in longer.stderr, longer

    # A check must never overwrite the reference it is supposed to verify.
    before = record.read_bytes()
    for args in [("--check", record, "--write", record), ("--write", record, "--check", record)]:
        refused = run(*args)
        assert refused.returncode != 0 and "--write" in refused.stderr and "--check" in refused.stderr
        assert record.read_bytes() == before

    # A file far longer than a manifest or a record is refused without being read in full.
    for option, other, kept in (("--manifest", "--check", PINNED),
                                ("--check", "--manifest", FIXTURES / "bonsai-1.7b" / "reference_directory.tsv")):
        with (work / "long.tsv").open("wb") as long:
            long.truncate(256 << 20)
        refused = run(option, work / "long.tsv", other, kept, limit=True)
        assert refused.returncode != 0 and "longer than 1048576 bytes" in refused.stderr, refused

    # The small manifest, and what it says of the size of its tensors and of its tokens.
    assert small() == "".join(line + "\n" for line in SMALL_TEXT.splitlines() if not line.startswith("#"))
    problems = []

    def must_refuse(what, text, message, action, kept):
        manifest.write_text(text, encoding="utf-8")
        answer = run("--manifest", manifest, action, kept)
        if answer.returncode == 0 or message not in answer.stderr:
            problems.append(f"{what!r}: expected `{message}`: {(answer.stdout + answer.stderr).strip()}")

    # A feed-forward of 513 values, and every tensor that holds it following: the rows of
    # the output table are no longer whole blocks, and the reader of the engine refuses them.
    misaligned = altered(SMALL_TEXT, [("feed_forward_length\tUINT32\t512", "feed_forward_length\tUINT32\t513"),
                                      ("tensor_bytes=190644", "tensor_bytes=190860")])
    misaligned = misaligned.replace("256x512\t0\t18432\tpayload=00000000\tblocks=1024",
                                    "256x513\t0\t18468\tpayload=00000000\tblocks=1026")
    misaligned = misaligned.replace("512x256\t0\t18432\tpayload=00000000\tblocks=1024",
                                    "513x256\t0\t18468\tpayload=00000000\tblocks=1026")
    assert misaligned.endswith(small(feed_forward=513))
    record.unlink()
    must_refuse("feed-forward of 513", misaligned, "blk.0.ffn_down.weight: invalid Q1_0 row", "--write", record)
    if record.exists():
        problems.append("a record was written for a feed-forward of 513 values")
        record.unlink()
    for old, new, message in size_cases() + duplicate_cases() + token_cases() + header_cases():
        must_refuse(new, altered(SMALL_TEXT, [(old, new)]), message, "--check", SMALL)
    for places, message in SIZES_FOLLOWED:
        must_refuse(places[0][1], altered(SMALL_TEXT, places), message, "--check", SMALL)
    # Two lists at an edge, and one more pair that the header counts: the same 38 lines.
    for places in [[("STRING:5:51:00000000", stored)] for stored in TOKENS_ACCEPTED] + [ONE_MORE_COUNTED]:
        manifest.write_text(altered(SMALL_TEXT, places), encoding="utf-8")
        same = run("--manifest", manifest, "--check", SMALL)
        if same.returncode != 0 or "38 lines identical" not in same.stdout:
            problems.append(f"{places[-1][1]}: {same.stderr.strip()}")
    # A table of 2^63 values is one more than the reader of the engine counts; one row less is counted.
    largest = {"width": 1 << 31, "tokens": 1 << 32}
    found = refusal(manifest, small(**largest))
    if found != "model_configuration.py: token_embd.weight: element count exceeds int64":
        problems.append(f"a table of 2^63 values: {found}")
    found = refusal(manifest, small(**{**largest, "tokens": (1 << 32) - 1}))
    if found is not None:
        problems.append(f"a table of 2^63 - 2^31 values: {found}")
    # The limit of the script: over 256 values in a head, no record and no long computation.
    # Each of these models has rows of whole blocks: nothing else refuses it.
    too_long = "model_configuration.py: qwen3.attention.key_length: over 256 values in a head, the limit of this script"
    for heads, head in LONG_HEADS:
        found = refusal(manifest, small(heads=heads, kv_heads=1, head=head))
        if found != too_long:
            problems.append(f"a head of {head} values: {found}")
    manifest.write_text(small(heads=1, kv_heads=1, head=256), encoding="utf-8")
    at_the_limit = run("--manifest", manifest, "--write", record)
    if at_the_limit.returncode != 0 or "\thead=256\t" not in record.read_text(encoding="utf-8"):
        problems.append(f"a head of 256 values: {at_the_limit.stderr.strip()}")
    # A manifest replaced between two readings. Each version alone is refused: the first
    # states version 2, the second gives 1,020 bytes to a gain of 256 values. The lines of
    # the first under the header of the second would be the small model. The script opens
    # the file once: what it answers is what it answers of the first version.
    version_2 = altered(SMALL_TEXT, [("version=3", "version=2")])
    short_gain = altered(SMALL_TEXT, [(GAINS, GAINS.replace("\t1024\t", "\t1020\t"))])
    must_refuse("version 2, alone", version_2, "header: version is not 3", "--check", SMALL)
    must_refuse("a gain of 1,020 bytes, alone", short_gain, "output_norm.weight: invalid byte count",
                "--check", SMALL)
    small_record = [line for line in SMALL.read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    for what, first, second, expected in (
            ("version 2 replaced by a gain of 1,020 bytes", version_2, short_gain,
             "model_configuration.py: header: version is not 3"),
            ("the small manifest replaced by itself", SMALL_TEXT, SMALL_TEXT, small_record),
            # Lines that are given are the ones read, even when there is none.
            ("an empty file replaced by the small manifest", "", SMALL_TEXT,
             f"model_memory.py: {manifest}: not a reference manifest")):
        answer, opened = read_while_replaced(manifest, first, second)
        if answer != expected or opened != 1:
            found = "the record of the small model" if answer == small_record else answer
            problems.append(f"{what}: opened {opened} times, answered: {found}")
    swept, unaligned = aligned_and_not(manifest)
    assert not problems + unaligned, "\n".join([f"{len(problems + unaligned)} problems"] + problems + unaligned)

    # Written again from the two manifests, the records are the committed ones, byte for byte.
    for committed, source in ((PINNED, ()), (SMALL, ("--manifest", SMALL_MANIFEST))):
        written = run(*source, "--write", record)
        assert written.returncode == 0 and record.read_bytes() == committed.read_bytes(), written

wrong_words = exact_checks_refuse()
print(f"model_configuration.py: both records reproduced; {len(incoherent)} incoherent manifests, "
      f"{len(OTHER_MODEL)} other models, {len(lines) + 2} altered records and 2 overlong files "
      f"refused; {len(ACCEPTED)} values at an edge written; {wrong_words} wrong words of the two "
      f"plans refused by their exact checks. Small manifest: "
      f"{len(size_cases()) + len(SIZES_FOLLOWED) + 2} wrong sizes, "
      f"{len(duplicate_cases())} fields given twice, {len(token_cases())} wrong lists of tokens and "
      f"{len(header_cases())} wrong headers refused, {len(TOKENS_ACCEPTED)} lists at an edge and one "
      f"more pair that the header counts read; {swept} aligned models accepted, "
      f"each refused with one row off a multiple of 128; {len(LONG_HEADS)} heads over the limit of "
      f"the script refused, a head at the limit written; a manifest replaced once opened "
      f"answered as its first version, an empty one as empty, each manifest opened once.")
