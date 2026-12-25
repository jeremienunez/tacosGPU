"""model_configuration.py reproduces the two records and refuses what contradicts them.

No model file: the script reads the reference manifest of the pinned model and the small
manifest of fixtures/configuration. Each case alters a copy of the reference manifest, or
of a record, at one place, so that each part of each control is seen to refuse alone.
The last cases give the exact checks of the two plans a wrong word.
"""
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import attention_mirror  # noqa: E402
import model_configuration  # noqa: E402
import position_mirror  # noqa: E402
from model_census import tensor_kinds  # noqa: E402
from operator_float32 import bits, from_bits  # noqa: E402

FIXTURES = SCRIPTS.parent / "fixtures"
PINNED = FIXTURES / "bonsai-1.7b" / "configuration.tsv"
SMALL_MANIFEST = FIXTURES / "configuration" / "small_manifest.tsv"
SMALL = FIXTURES / "configuration" / "small_model.tsv"
MANIFEST = (FIXTURES / "bonsai-1.7b" / "reference_directory.tsv").read_text(encoding="utf-8")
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

    # Written again from the two manifests, the records are the committed ones, byte for byte.
    for committed, source in ((PINNED, ()), (SMALL, ("--manifest", SMALL_MANIFEST))):
        written = run(*source, "--write", record)
        assert written.returncode == 0 and record.read_bytes() == committed.read_bytes(), written

wrong_words = exact_checks_refuse()
print(f"model_configuration.py: both records reproduced; {len(incoherent)} incoherent manifests, "
      f"{len(OTHER_MODEL)} other models, {len(lines) + 2} altered records and 2 overlong files "
      f"refused; {len(ACCEPTED)} values at an edge written; {wrong_words} wrong words of the two "
      f"plans refused by their exact checks.")
