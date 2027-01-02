"""The figures of the README, as printed there, each read from one file of the repository."""
import csv
import json
import re
from typing import NamedTuple

from roadmap.tasks import STAGES, parse, totals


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
    ("bench.rows", "crates/tacosgpu-bench/src/main.rs", r"let rows = parse\(args\.next\(\), \d+, (\d+)\)", lambda n: f"{int(n):,}"),
    ("bench.columns", "crates/tacosgpu-bench/src/main.rs", r"let cols = parse\(args\.next\(\), \d+, (\d+)\)", lambda n: f"{int(n):,}"),
    ("bench.iterations", "crates/tacosgpu-bench/src/main.rs", r"let iters = parse\(args\.next\(\), \d+, (\d+)\)", lambda n: f"{int(n):,}"),
    ("workspace", "docs/GENERATION.md", r"^\| Working \|[^|]*\| ([\d,]+) \|", lambda n: kibibytes(int(n.replace(",", "")))),
    ("peak", "icm/runs/s2-generation/03-validation.md", r"^\| even-numbers \|(?:[^|]*\|){7} (\d+) \|", lambda n: f"{int(n) / 2**20:.2f} MiB"),
    ("replays", "research/prefill/RTX.fr.md", r"^Les (\d+) sorties du correctif", str),
    ("rtx", "research/prefill/RTX.fr.md", r"^\+(\d+,\d+) % face à BitGPU", lambda n: n.replace(",", ".") + "%"),
    ("intel", "icm/runs/s6-architecture-policy/03-validation.md", r"^\| Intel Xe-LPG \|(?:[^|]*\|){4} \+([\d.]+)% \|", lambda n: n + "%"),
    ("s08.difference", "docs/SESSION.md", r"^\| each recorded score:.*at most ([\d.]+),", str),
    ("s08.scores", "docs/SESSION.md", r"^- S08 holds 12 tokens of one text, (\d+) scores of each", str),
    ("panels.scalar", "icm/runs/s3-arm-panels/03-validation.md", r"^\| 512 \| ([\d.]+) ±", lambda n: f"{float(n):.2f} ms"),
    ("panels.rows", "icm/runs/s3-arm-panels/03-validation.md", r"^\| 512 \| [\d.]+ ± [\d.]+ \| ([\d.]+) ±", lambda n: f"{float(n):.2f} ms"),
    ("s13.scores", "docs/LOGITS.md", r"Across ([\d,]+)\nscores", str),
    ("s13.choices", "docs/LOGITS.md", r"agreed on all (\d+) first choices", str),
    ("s13.error", "docs/LOGITS.md", r"^\| Maximum absolute error \| [^|]+ \| ([\d.]+)e-6 \|", lambda n: f"{float(n):.2f}"),
    ("texts.small", "fixtures/tokenizer/small_tokens.tsv", r"^count\ttexts\t(\d+)$", str),
    ("texts.real", "fixtures/bonsai-1.7b/token_ids.tsv", r"^count\ttexts\t(\d+)$", str),
    ("texts.campaign", "docs/TOKENIZER.md", r"^- its campaign of ([\d,]+) texts", str),
)
BASELINE = "research/baseline/README.md"
SHARING = "research/prefill/profile/sharing-sessions.csv"
FILE = "crates/tacosgpu-cli/src/model.rs"
PLAN = "fixtures/bonsai-1.7b/memory_plan.tsv"
KEYS = "fixtures/bonsai-1.7b/configuration.tsv"
MODELS = "web/site/models.mjs"
ADMITTED = "crates/tacosgpu-cli/src/admitted.rs"
BACKLOG = "TODO.md"
ROOM = "research/hybrid/engine/KV-ROOM.md"
CACHES = "crates/tacosgpu-core/tests/kv_sizes.rs"  # the whole context of each file, in each format
KV = "docs/KV_CACHE.md"
PROBE = "research/horizonkv/data"  # the two pairs of texts of the KV study
BUDGET = "research/horizonkv/budget.csv"
ROUNDED = "kv8_t16"  # 8 bits, one scale for each channel and page of 16 positions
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
    with (root / SHARING).open(encoding="utf-8", newline="") as stream:
        row = next(r for r in csv.DictReader(stream) if (r["device"], r["input_tokens"]) == ("oneplus", "128"))
    yield "sharing.taco", Fact(f"{float(row['decode_tps_shared']):.2f} tok/s", SHARING)
    yield "sharing.bit", Fact(f"{float(row['decode_tps_BitGPU']):.2f} tok/s", SHARING)


def model(root):
    size = int(find(root, FILE, r"const SIZE: usize = ([\d_]+);"))
    yield "file", Fact(mebibytes(size), FILE)
    for slots in (512, 2048):
        cache = int(find(root, PLAN, rf"^kv\tF32\t{slots}\t(\d+)$"))
        yield f"kv.{slots}", Fact(mebibytes(cache), PLAN)
        yield f"total.{slots}", Fact(mebibytes(size + cache), FILE)
    yield "slot", Fact(kibibytes(cache / slots), PLAN)
    yield "kv.trained", Fact(mebibytes(int(find(root, PLAN, r"^kv\tF32\t32768\t(\d+)$"))), PLAN)
    yield "scores", Fact(kibibytes(int(find(root, PLAN, r"^item\tlogits\t(\d+)$"))), PLAN)
    for name, key in (("blocks", "block_count"), ("hidden", "embedding_length"), ("trained", "context_length"), ("heads", "attention.head_count"),
                      ("kv_heads", "attention.head_count_kv"), ("key", "attention.key_length")):
        value = int(find(root, KEYS, rf"^key\tqwen3\.{re.escape(key)}\tUINT32\t(\d+)$"))
        yield name, Fact(f"{value:,}", KEYS)
        if name == "hidden":
            yield "state", Fact(kibibytes(value * 4), KEYS)
    tokens = int(find(root, KEYS, r"^key\ttokenizer\.ggml\.tokens\tSTRINGS\t(\d+)$"))
    yield "vocabulary", Fact(f"{tokens:,}", KEYS)


def hybrids(root):
    """The weight and the context of each hybrid file, and what a card holds of the 4B."""
    listed = re.findall(r'name: "Ternary-Bonsai-[\d.]+-(\w+)-PTQ1_0\.gguf",\n\s+size: ([\d_]+),', (root / ADMITTED).read_text(encoding="utf-8"))
    if not listed:
        raise ValueError(f"{ADMITTED}: no file is listed as expected. Update scripts/readme/facts.py.")
    for tag, size in ((name.lower(), int(size)) for name, size in listed):
        source = f"fixtures/hybrid/configuration_{tag}.tsv"
        yield f"file.{tag}", Fact(mebibytes(size), ADMITTED)
        yield f"context.{tag}", Fact(f"{int(find(root, source, r'^key.qwen35.context_length.UINT32.([0-9]+)$')):,}", source)
    for name, cell in (("held.4b", r"([\d,]+) \| [\d,]+"), ("whole.4b", r"[\d,]+ \| ([\d,]+)")):
        yield name, Fact(f"{int(find(root, ROOM, rf'^. 4B . [0-9,]+ . {cell} .$').replace(',', '')) / 1e9:.2f} GB", ROOM)


def caches(root):
    """The cache of the 9B at the context of its file, in 32 and in 4 bits, and what 4 bits keep."""
    for name, cell in (("cache.9b.f32", r"([\d_]+), [\d_]+, [\d_]+"), ("cache.9b.h4", r"[\d_]+, [\d_]+, ([\d_]+)")):
        yield name, Fact(f"{int(find(root, CACHES, rf'\("9b", \[{cell},')) / 1e9:.2f} GB", CACHES)
    yield "first.9b.h4", Fact(find(root, KV, r"positions: ([\d.]+) % of the first choices"), KV)


def probe(root):
    """What a shorter KV cache keeps of the first choices of F32, and its size."""
    for name, pair in (("first", "selection"), ("second", "holdout")):
        source = f"{PROBE}/{pair}.json"
        matches = {row["mode"]: sum(row["matches"]) for row in json.loads((root / source).read_text(encoding="utf-8"))["quality"]}
        yield f"probe.{name}", Fact(f"{matches[ROUNDED]:,}", source)
    # F32 agrees with itself everywhere: its count is the number of positions of a pair.
    yield "probe.positions", Fact(f"{matches['f32']:,}", source)
    with (root / BUDGET).open(encoding="utf-8", newline="") as stream:
        sizes = {row["cache"]: float(row["mib_at_2048"]) for row in csv.DictReader(stream)}
    yield "kv8.2048", Fact(f"{number(sizes[ROUNDED])} MiB", BUDGET)


def models(root):
    listed = re.findall(r'\{ id: "[^"]+", name: "([^"]+)".*engine: (null|"\w+")', (root / MODELS).read_text(encoding="utf-8"))
    for name, waits in (("models.run", False), ("models.wait", True)):
        names = [model for model, engine in listed if (engine == "null") == waits]
        yield name, Fact(series(names) if names else "None", MODELS, words=True)


def stages(root):
    """Points of the backlog, for each stage of the roadmap."""
    tasks = parse((root / BACKLOG).read_text(encoding="utf-8"))
    for stage in STAGES:
        done, total = totals(tasks, stage)
        yield f"stage.{stage.lower()}", Fact(f"{done} of {total}", BACKLOG, words=True)


def load(root):
    facts = {name: Fact(show(find(root, source, pattern)), source) for name, source, pattern, show in QUOTED}
    for part in (measured, model, hybrids, caches, probe, models, stages):
        facts.update(part(root))
    return facts
