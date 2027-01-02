"""The figures of the README, as printed there, each read from one file of the repository."""
import re
from typing import NamedTuple


class Fact(NamedTuple):
    text: str
    source: str
    words: bool = False  # the marker holds this whole text, not a figure inside a sentence


def number(value):
    """1,234.5 as the README prints it: thousands apart, no useless zero."""
    text = f"{value:,.1f}"
    return text[:-2] if text.endswith(".0") else text


def mebibytes(size):
    return f"{number(size / 2**20)} MiB"


def kibibytes(size):
    return f"{number(size / 1024)} KiB"


def duration(ms):
    return f"{number(ms)} ms" if ms < 1000 else f"{ms / 1000:.2f} s"


def series(names):
    return names[0] if len(names) == 1 else f"{', '.join(names[:-1])} and {names[-1]}"


# Name, file, pattern whose groups are the figures, how the README prints them.
QUOTED = (
    ("rust", "Cargo.toml", r'^rust-version = "([\d.]+)"$', str),
    ("context", "fixtures/bonsai-1.7b/memory_plan.tsv", r"^kv\tF32\t(2048)\t\d+$", lambda n: f"{int(n):,}"),
    ("s08.difference", "docs/SESSION.md", r"^\| each recorded score:.*at most ([\d.]+),", str),
    ("s13.scores", "docs/LOGITS.md", r"Across ([\d,]+)\nscores", str),
    ("s13.choices", "docs/LOGITS.md", r"agreed on all (\d+) first choices", str),
    ("texts.campaign", "docs/TOKENIZER.md", r"^- its campaign of ([\d,]+) texts", str),
)
BASELINE = "research/baseline/README.md"
FILE = "crates/tacosgpu-cli/src/model.rs"
PLAN = "fixtures/bonsai-1.7b/memory_plan.tsv"
KEYS = "fixtures/bonsai-1.7b/configuration.tsv"
MODELS = "web/site/models.mjs"
ADMITTED = "crates/tacosgpu-cli/src/admitted.rs"
CACHES = "crates/tacosgpu-core/tests/kv_sizes.rs"  # the whole context of each file, in each format
KV = "docs/KV_CACHE.md"
LANES = (("native", "Native ARM64"), ("wasm", "Chrome WASM"), ("generic.taco", "TacosGPU WebGPU, generic"),
         ("generic.bit", "BitGPU"), ("four.taco", "TacosGPU WebGPU, four-lane"), ("four.bit", "BitGPU"))


def find(root, source, pattern):
    match = re.search(pattern, (root / source).read_text(encoding="utf-8"), re.M)
    if not match:
        raise ValueError(f"{source}: nothing matches {pattern!r}. Update scripts/readme/facts.py.")
    return match[1]


def measured(root):
    rows = re.findall(r"^\| \d+ Dec[^|]*\| ([^|]+) \|[^|]*\| ([\d,.]+) \| ([\d,.]+) \| ([\d,.]+) \|$",
                      (root / BASELINE).read_text(encoding="utf-8"), re.M)
    if len(rows) != len(LANES) or not all(row[0].startswith(path) for row, (_, path) in zip(rows, LANES)):
        raise ValueError(f"{BASELINE}: the six paths changed. Update LANES in scripts/readme/facts.py.")
    for (name, _), row in zip(LANES, rows):
        first, rate, whole = (float(cell.replace(",", "")) for cell in row[1:])
        yield f"{name}.rate", Fact(f"{rate:.2f}", BASELINE)
        yield f"{name}.first", Fact(duration(first), BASELINE)
        yield f"{name}.whole", Fact(duration(whole), BASELINE)


def model(root):
    size = int(find(root, FILE, r"const SIZE: usize = ([\d_]+);"))
    yield "file", Fact(mebibytes(size), FILE)
    for slots in (512, 2048):
        cache = int(find(root, PLAN, rf"^kv\tF32\t{slots}\t(\d+)$"))
        yield f"kv.{slots}", Fact(mebibytes(cache), PLAN)
        yield f"total.{slots}", Fact(mebibytes(size + cache), FILE)
    yield "slot", Fact(kibibytes(cache / slots), PLAN)
    for name, key in (("blocks", "block_count"), ("trained", "context_length")):
        yield name, Fact(f"{int(find(root, KEYS, rf'^key.qwen3.{key}.UINT32.([0-9]+)$')):,}", KEYS)
    tokens = int(find(root, KEYS, r"^key\ttokenizer\.ggml\.tokens\tSTRINGS\t(\d+)$"))
    yield "vocabulary", Fact(f"{tokens:,}", KEYS)


def hybrids(root):
    """The weight and the context of each hybrid file."""
    listed = re.findall(r'name: "Ternary-Bonsai-[\d.]+-(\w+)-PTQ1_0\.gguf",\n\s+size: ([\d_]+),', (root / ADMITTED).read_text(encoding="utf-8"))
    if not listed:
        raise ValueError(f"{ADMITTED}: no file is listed as expected. Update scripts/readme/facts.py.")
    for tag, size in ((name.lower(), int(size)) for name, size in listed):
        source = f"fixtures/hybrid/configuration_{tag}.tsv"
        yield f"file.{tag}", Fact(mebibytes(size), ADMITTED)
        yield f"context.{tag}", Fact(f"{int(find(root, source, r'^key.qwen35.context_length.UINT32.([0-9]+)$')):,}", source)


def caches(root):
    """The cache of the 9B at the context of its file, in 32 and in 4 bits, and what 4 bits keep."""
    for name, cell in (("cache.9b.f32", r"([\d_]+), [\d_]+, [\d_]+"), ("cache.9b.h4", r"[\d_]+, [\d_]+, ([\d_]+)")):
        yield name, Fact(f"{int(find(root, CACHES, rf'\("9b", \[{cell},')) / 1e9:.2f} GB", CACHES)
    yield "first.9b.h4", Fact(find(root, KV, r"positions: ([\d.]+) % of the first choices"), KV)


def models(root):
    listed = re.findall(r'\{ id: "[^"]+", name: "([^"]+)".*engine: (null|"\w+")', (root / MODELS).read_text(encoding="utf-8"))
    for name, waits in (("models.run", False), ("models.wait", True)):
        names = [model for model, engine in listed if (engine == "null") == waits]
        yield name, Fact(series(names) if names else "None", MODELS, words=True)


def load(root):
    facts = {name: Fact(show(find(root, source, pattern)), source) for name, source, pattern, show in QUOTED}
    for part in (measured, model, hybrids, caches, models):
        facts.update(part(root))
    return facts
