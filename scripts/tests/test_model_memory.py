"""model_memory.py reproduces the recorded figures and refuses what contradicts them.

No model file: the script reads the reference manifest kept in the repository.
Each case alters one place of a copy of that manifest, or of the recorded
figures. A small manifest written here pins, with Python arithmetic, the
figures that the Rust tests M04 to M07 expect of their synthetic model.
"""
import subprocess
import sys
import zlib
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
FIXTURES = SCRIPTS.parent / "fixtures" / "bonsai-1.7b"
MANIFEST = (FIXTURES / "reference_directory.tsv").read_text(encoding="utf-8")
RECORDED = (FIXTURES / "memory_plan.tsv").read_text(encoding="utf-8")

# One alteration of the manifest, and a part of the refusal it must cause.
INCONSISTENT = [
    ("qwen3.block_count\tUINT32\t28", "qwen3.block_count\tUINT32\t27", "blk.27.attn_k.weight"),
    ("qwen3.block_count\tUINT32\t28", "qwen3.block_count\tUINT32\t29", "blk.28.attn_k.weight"),
    ("head_count_kv\tUINT32\t8", "head_count_kv\tUINT32\t4", "blk.0.attn_k.weight"),
    ("key_length\tUINT32\t128", "key_length\tUINT32\t64", "blk.0.attn_k.weight"),
    ("value_length\tUINT32\t128", "value_length\tUINT32\t64", "blk.0.attn_v.weight"),
    ("embedding_length\tUINT32\t2048", "embedding_length\tUINT32\t1024", "token_embd.weight"),
    ("STRING:151669:2583175", "STRING:151670:2583175", "token_embd.weight"),
    ("tokenizer.ggml.tokens\tARRAY\tSTRING:", "tokenizer.ggml.tokens\tARRAY\tINT32:", "list of texts"),
    ("general.architecture\tSTRING\t5:feca88b3", "general.architecture\tSTRING\t5:feca88b4",
     "architecture"),
    ("qwen3.context_length\tUINT32\t32768", "qwen3.context_length\tUINT64\t32768",
     "qwen3.context_length"),
    ("qwen3.context_length\tUINT32\t32768", "qwen3.context_length\tUINT32\t0",
     "qwen3.context_length"),
    ("meta\tqwen3.attention.key_length\tUINT32\t128\n", "", "qwen3.attention.key_length: absent"),
    ("2048x1024\t49633984\t294912", "2048x1024\t49633984\t294930", "add up to the header"),
    ("294912\tpayload=829703df\tblocks=16384", "294912\tpayload=829703df\tblocks=16385",
     "blk.0.attn_k.weight: not whole blocks"),
    ("blk.27.attn_v.weight\tQ1_0\t2048x1024", "blk.27.attn_v.weight\tQ1_0\t1024x2048",
     "blk.27.attn_v.weight"),
    ("tensor_bytes=242357152", "tensor_bytes=242357153", "add up to the header"),
    # Block 28 is absent. Both projections must still be checked beyond it.
    ("output_norm.weight", "blk.29.attn_k.weight", "blk.29.attn_k.weight"),
    ("output_norm.weight", "blk.41.attn_v.weight", "blk.41.attn_v.weight"),
    ("output_norm.weight", "blk.18446744073709551616.attn_k.weight", "beyond the declared count"),
    ("STRING:151669:2583175:", "STRING:151669:-9000000:", "tokenizer.ggml.tokens"),
    ("STRING:151387:2731548:", "STRING:151387:-1:", "tokenizer.ggml.merges"),
    ("STRING\t4063:", "STRING\t-1:", "tokenizer.chat_template"),
]
# A manifest that stays coherent but is another model: the recorded line that no longer holds.
OTHER_MODEL = [
    ("tokenizer.chat_template\tSTRING\t4063:", "tokenizer.chat_template\tSTRING\t4064:",
     "recorded `item\ttokenizer\t5925480`, computed `item\ttokenizer\t5925481`"),
    ("qwen3.context_length\tUINT32\t32768", "qwen3.context_length\tUINT32\t16384",
     "trained_context=32768`, computed"),
    ("tokenizer.ggml.eos_token_id\tUINT32\t", "tokenizer.ggml.eos_token_id\tUINT64\t",
     "computed `item\ttokenizer\t5925484`"),
]
# A field after the sixth that gives the type, the size or the dimensions of a tensor
# again: the first one, declared as F32, would be counted as the 1-bit table of the second.
LAST_TENSOR = next(line for line in MANIFEST.splitlines()
                   if line.startswith("tensor\tblk.27.ffn_up.weight\tQ1_0\t"))
GIVEN_TWICE = [LAST_TENSOR.replace("\tQ1_0\t", "\tF32\t") + "\tkind=Q1_0", LAST_TENSOR + "\tkind=Q1_0",
               LAST_TENSOR + "\tbytes=1769472", LAST_TENSOR + "\tdims=2048x6144"]
# The same for a field after the sixth: the last one would be read, the first one dropped.
FIELD_TWICE = [LAST_TENSOR.replace("blocks=98304", "blocks=98305\tblocks=98304"),
               LAST_TENSOR + "\tblocks=98304", LAST_TENSOR + "\tpayload=99c6098a"]
# One alteration of the recorded figures.
ALTERED_FIGURES = [
    ("item\tweights\t215483648", "item\tweights\t215483649"),
    ("item\tscales\t26873504", "item\tscales\t26873505"),
    ("item\tlogits\t606676", "item\tlogits\t606672"),
    ("kv\tF32\t2048\t469762048", "kv\tF32\t2048\t469762049"),
    ("kv\tF16\t512\t58720256", "kv\tF16\t512\t117440512"),
    ("kv_heads=8", "kv_heads=16"),
]


def text_field(content):
    return f"STRING\t{len(content)}:{zlib.crc32(content):08x}"


def synthetic_manifest():
    """The model of crates/tacosgpu-core/tests/support/qwen3_directory.rs, as a manifest."""
    numbers = {"qwen3.block_count": 2, "qwen3.context_length": 4096,
               "qwen3.embedding_length": 256, "qwen3.attention.head_count": 4,
               "qwen3.attention.head_count_kv": 2, "qwen3.attention.key_length": 64,
               "qwen3.attention.value_length": 32, "tokenizer.ggml.eos_token_id": 2,
               "tokenizer_extra": 9}
    lines = [f"meta\t{key}\tUINT32\t{value}" for key, value in numbers.items()]
    lines += [f"meta\tgeneral.architecture\t{text_field(b'qwen3')}",
              f"meta\tgeneral.name\t{text_field(b'Synthetic')}",
              f"meta\ttokenizer.ggml.model\t{text_field(b'gpt2')}",
              f"meta\ttokenizer.chat_template\t{text_field(b'{{x}}')}",
              # Five texts of 1, 2, 0, 2 and 6 bytes, two of 3 bytes: each with 8 bytes of length.
              f"meta\ttokenizer.ggml.tokens\tARRAY\tSTRING:5:{5 * 8 + 11}:00000000",
              f"meta\ttokenizer.ggml.merges\tARRAY\tSTRING:2:{2 * 8 + 6}:00000000",
              f"meta\ttokenizer.ggml.token_type\tARRAY\tINT32:5:{5 * 4}:00000000",
              "meta\ttokenizer.ggml.add_bos_token\tBOOL\tfalse"]
    tensors = [("output_norm.weight", "F32", [256]), ("token_embd.weight", "Q1_0", [256, 5])]
    for block in range(2):
        tensors += [(f"blk.{block}.attn_k.weight", "Q1_0", [256, 128]),
                    (f"blk.{block}.attn_k_norm.weight", "F16", [64]),
                    (f"blk.{block}.attn_norm.weight", "F32", [256]),
                    (f"blk.{block}.attn_v.weight", "Q1_0", [256, 64])]
    total = 0
    for name, kind, dims in tensors:
        count = dims[0] * (dims[1] if len(dims) > 1 else 1)
        size = {"F32": count * 4, "F16": count * 2, "Q1_0": count // 128 * 18}[kind]
        blocks = f"\tblocks={count // 128}" if kind == "Q1_0" else ""
        lines.append(f"tensor\t{name}\t{kind}\t{'x'.join(map(str, dims))}\t0\t{size}\tpayload=0{blocks}")
        total += size
    return "\n".join([f"header\tversion=3\ttensor_bytes={total}"] + lines) + "\n"


def limit_memory():
    import resource
    limit = 48 * 1024 * 1024
    resource.setrlimit(resource.RLIMIT_AS, (limit, limit))


def run(*arguments, limit=False):
    return subprocess.run([sys.executable, str(SCRIPTS / "model_memory.py"), *map(str, arguments)],
                          capture_output=True, text=True,
                          preexec_fn=limit_memory if limit else None)


def altered(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    committed = run("--check", FIXTURES / "memory_plan.tsv")
    assert committed.returncode == 0 and "11 lines identical" in committed.stdout, committed
    assert run().returncode != 0

    manifest, figures = work / "manifest.tsv", work / "figures.tsv"
    for old, new, message in INCONSISTENT:
        manifest.write_text(altered(MANIFEST, old, new), encoding="utf-8")
        refused = run("--manifest", manifest, "--write", figures)
        assert refused.returncode != 0 and message in refused.stderr, (old, refused)
        assert not figures.exists(), old
    twice = [(line, "duplicate tensor field") for line in GIVEN_TWICE]
    for line, message in twice + [(line, "a field given twice") for line in FIELD_TWICE]:
        manifest.write_text(altered(MANIFEST, LAST_TENSOR, line), encoding="utf-8")
        refused = run("--manifest", manifest, "--write", figures)
        assert refused.returncode != 0, (line, refused)
        assert f"blk.27.ffn_up.weight: {message}" in refused.stderr, (line, refused)
        assert not figures.exists(), line
    for old, new, message in OTHER_MODEL:
        manifest.write_text(altered(MANIFEST, old, new), encoding="utf-8")
        refused = run("--manifest", manifest, "--check", FIXTURES / "memory_plan.tsv")
        assert refused.returncode != 0 and message in refused.stderr, (old, refused)
    for old, new in ALTERED_FIGURES:
        figures.write_text(altered(RECORDED, old, new), encoding="utf-8")
        refused = run("--check", figures)
        assert refused.returncode != 0 and new in refused.stderr, (old, refused)
    figures.write_text(RECORDED.rsplit("kv\t", 1)[0], encoding="utf-8")
    shorter = run("--check", figures)
    assert shorter.returncode != 0 and "10 recorded lines, 11 computed" in shorter.stderr, shorter
    # A check must never overwrite the reference it is supposed to verify.
    before = figures.read_bytes()
    for args in [("--check", figures, "--write", figures), ("--write", figures, "--check", figures)]:
        refused = run(*args)
        assert refused.returncode != 0 and "--write" in refused.stderr and "--check" in refused.stderr
        assert figures.read_bytes() == before

    # A file far longer than a manifest or a figures file is refused without being read in full.
    for option, other in (("--manifest", "--check"), ("--check", "--manifest")):
        with (work / "long.tsv").open("wb") as long:
            long.truncate(64 << 20)
        kept = FIXTURES / ("memory_plan.tsv" if other == "--check" else "reference_directory.tsv")
        refused = run(option, work / "long.tsv", other, kept, limit=True)
        assert refused.returncode != 0 and "longer than 1048576 bytes" in refused.stderr, refused

    manifest.write_text(synthetic_manifest(), encoding="utf-8")
    written = run("--manifest", manifest, "--write", figures)
    assert written.returncode == 0, written
    computed = [line for line in figures.read_text(encoding="utf-8").splitlines()
                if not line.startswith("#")]
    assert computed == [
        "shape\tblocks=2\tembedding=256\tkv_heads=2\tkey_length=64\tvalue_length=32"
        "\tvocabulary=5\ttrained_context=4096",
        "item\tweights\t15776", "item\tscales\t1556", "item\ttokenizer\t107", "item\tlogits\t20",
        "kv\tF32\t512\t786432", "kv\tF32\t2048\t3145728", "kv\tF32\t4096\t6291456",
        "kv\tF16\t512\t393216", "kv\tF16\t2048\t1572864", "kv\tF16\t4096\t3145728",
    ], computed

print(f"model_memory.py: recorded figures reproduced; {len(INCONSISTENT)} incoherent manifests, "
      f"{len(GIVEN_TWICE + FIELD_TWICE)} fields given twice, {len(OTHER_MODEL)} other models, "
      f"{len(ALTERED_FIGURES) + 1} altered figure files and 2 overlong files refused; the figures "
      "of the synthetic model pinned.")
