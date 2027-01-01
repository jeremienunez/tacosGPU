"""The record of the batches, judged on its own: numbers worked out by hand, the calls of one
token that every batch must still make, and what the text of the shaders says of the lists and
numbers that the script copies from them. No Rust code runs and no card is asked. Needs Python
3.9 and nothing else.
"""
import re
import sys
from pathlib import Path
from types import SimpleNamespace

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import gpu_batch  # noqa: E402
import gpu_batch_calls  # noqa: E402
import gpu_hybrid  # noqa: E402
import gpu_plan  # noqa: E402

ROOT = SCRIPTS.parent
LINES = (ROOT / "fixtures/hybrid/gpu_batch.tsv").read_text(encoding="utf-8").splitlines()
KERNELS = ROOT / "crates/tacosgpu-gpu/kernels"
BYTES = {"f32": 4, "vec2f": 8}


def named(fields):
    return dict(field.split("=", 1) for field in fields if "=" in field)


def lines_of(*start):
    """The fields that follow these first ones, on each line that has them."""
    for line in LINES:
        fields = line.split("\t")
        if fields[:len(start)] == list(start):
            yield fields[len(start):]


def one_line(*start):
    found = list(lines_of(*start))
    assert len(found) == 1, (start, found)
    return found[0]


def settings():
    given = named(one_line("settings"))
    return SimpleNamespace(batches=[int(one) for one in given["batches"].split(",")],
                           tokens=[int(one) for one in given["tokens"].split(",")],
                           steps=int(given["steps"]))


def figures(model):
    return gpu_plan.Plan(model, SimpleNamespace(steps=settings().steps, lanes=None)).figures


def items(text):
    """The calls of a line, in order, a run made for each token written out that many times."""
    out = []
    for run, times, single in re.findall(r"\[([^\]]*)\]x(\d+)|([^\s\[\]]+)", text):
        out += run.split(" ") * int(times) if run else [single]
    return out


def check_record():
    assert LINES == gpu_batch.build(settings())


def check_extra_of_a_by_hand():
    """The rows of one token of `a`, in floats: hidden, normed and projected and convolved and
    rates have 256, 256, 256, 256 and 16; turned, gates and up 384; packed 3 blocks of 36; reads,
    mixed and query 128; key and value 64. Four bytes each: 11,248 bytes. 31 more tokens, and
    the host buffer: its count, then 32 places of 16 bytes every 256."""
    floats = 4 * 256 + 16 + 3 * 384 + 3 * 36 + 3 * 128 + 2 * 64
    assert floats * 4 == 11_248
    assert int(named(one_line("grows", "a", "32"))["extra"]) == 31 * 11_248 + 256 * 32 + 16
    assert named(one_line("host", "32"))["bytes"] == str(256 * 32 + 16)
    assert named(one_line("host", "2"))["place"] == "16@256+256x2"


def check_packets_by_hand():
    """The feed-forward of the 27B has 17,408 rows, and a group does 8 units of work: one packet
    of 8 tokens takes 17,408 / 8 = 2,176 groups, and each packet more takes as many."""
    up = {count: one_line("calls", "27b", str(count), "feed_forward")[0] for count in (7, 8, 9, 32)}
    for count, groups in {7: 2_176, 8: 2_176, 9: 2 * 2_176, 32: 4 * 2_176}.items():
        assert f"batch_product:5120x17408@{groups} " in up[count], (count, up[count])
    # 9,216 values of the 4B, 32 to a lane and 16 lanes: 18 groups, by the 9 tokens.
    assert "pack_bytes:9216@18x9 " in one_line("calls", "4b", "9", "feed_forward")[0]


def check_slices_by_hand():
    """The queries of `b` are 2 heads of 64 values and as many gates, 256 values: its row of
    projections holds 384 for the recurrence, and the part of a token starts at 256 of them."""
    assert named(one_line("slices", "b")) == {"query": "512", "projected": "1024", "key": "512",
                                              "value": "512", "mixed": "512"}
    assert int(named(one_line("grows", "b", "2"))["projected"]) == 2 * 384 * 4
    # 96 values are 384 bytes, no multiple of 256; 192 are 768, three times it, and 64 are 256.
    odd = {"mixed": 96, "queries": 192, "keys": 64}
    assert gpu_batch.unaligned(odd) == {"query": 384, "mixed": 384}
    assert not any(line.startswith("refused") and "alignment" in line for line in LINES)


def check_limits_by_hand():
    """`batch_product` keeps 8 sums for each of its 128 lanes, 4,096 bytes, more than any
    kernel of one token of `a`. At 32 tokens its turned row, 384 values by 32, is the largest
    buffer of `a`. The largest table that a batch of `b` multiplies has 384 rows: 4 packets of
    them, 8 units to a group."""
    assert named(one_line("limits", "a", "2"))["memory"] == str(128 * 8 * 4)
    assert named(one_line("limits", "a", "32"))["binding"] == str(384 * 4 * 32)
    assert named(one_line("limits", "b", "32"))["groups"] == str(384 * 4 // 8)
    # Two arrays of 128 pairs of floats.
    assert named(one_line("kernel", "27b", "batch_recurrence"))["memory"] == str(2 * 128 * 8)


def check_calls_of_one_token():
    """A batch is one token made wider: each list, by the names of one token, is the list of one
    token where the queries, keys and attention come back for each token."""
    one_token = {new: old for old, new in gpu_batch_calls.TOGETHER.items()}
    for model in gpu_plan.HYBRID:
        calls = gpu_hybrid.calls(figures(model))
        for count in settings().tokens:
            for part, source in gpu_batch_calls.PARTS.items():
                found, per_token = [], []
                for item in items(one_line("calls", model, str(count), part)[0]):
                    name, groups = item.split("@")
                    name = name.replace("batch_product", "product").replace("pack_bytes", "pack")
                    name = one_token.get(name, name)
                    if name in gpu_batch_calls.ALONE:
                        per_token.append(name)
                    else:
                        found.append(name)
                    if name in gpu_batch_calls.BY_PLACE or name.startswith("pack:"):
                        assert groups.endswith(f"x{count}"), (model, part, item)
                expected = [kernel for kernel, _ in calls[source]]
                alone = [kernel for kernel in expected if kernel in gpu_batch_calls.ALONE]
                assert found == [k for k in expected if k not in alone], (model, count, part)
                assert per_token == alone * count, (model, count, part)


def check_binds():
    """Every call is given as many buffers as its kernel binds, and every kernel of a batch is
    called."""
    of_one = (ROOT / "fixtures/hybrid/gpu_plan.tsv").read_text(encoding="utf-8").splitlines()
    for model in gpu_plan.HYBRID:
        kernels = {name: named(rest) for name, *rest in lines_of("kernel", model)}
        called = set()
        bound = {name: int(kernel["bindings"]) for name, kernel in kernels.items()}
        bound.update({line.split("\t")[2]: int(named(line.split("\t"))["bindings"])
                      for line in of_one if line.startswith(f"kernel\t{model}\t")})
        for part, text in lines_of("binds", model):
            for item in re.findall(r"[^\s\[\]]+=[^\s\[\]]+", text):
                name, buffers = item.split("=", 1)
                places = [buffer.split(":", 1)[0] for buffer in buffers.split(",")]
                assert len(places) == len(set(places)) == bound[name], (model, part, item)
                called.add(name)
        assert set(kernels) <= called, (model, set(kernels) - called)


def check_ranks_and_words():
    """A kernel of one token that a batch runs on a second axis finds the row of its token by that
    axis: the entries whose text multiplies it are the kernels by place of the script, and `pack`.
    The words that the host writes for a token are those that its queries, keys and attention
    read."""
    texts = [path.read_text(encoding="utf-8")
             for folder in (KERNELS, KERNELS / "batch") for path in folder.glob("*.wgsl")]
    entries = {name: body for text in texts
               for name, body in re.findall(r"@compute[^\n]*\nfn (\w+)\((.*?)\n}", text, re.S)}
    ranked = {name for name, body in entries.items() if re.search(r"\b(group|id)\.y \*", body)}
    # The two products spread their groups over two axes: the second one is no rank.
    expected = {*gpu_batch_calls.BY_PLACE, "pack", "pack_bytes", "product", "batch_product"}
    assert ranked == expected, ranked ^ expected
    # `positions` holds the queries and the keys.
    words = [int(at) for name in ("positions", "attention")
             for at in re.findall(r"tokens\[(\d+)\]", (KERNELS / f"{name}.wgsl").read_text())]
    assert gpu_batch.PLACE == (max(words) + 1) * gpu_hybrid.WORD, max(words)


def constant(text, name, given):
    """A length that a shader writes: a number, a constant of the file or one of the pipeline,
    or a product of them."""
    out = 1
    for term in (term.strip() for term in name.split("*")):
        fixed = re.search(rf"const {term} = ([^;]+);", text)
        if term in given:
            out *= int(given[term])
        else:
            out *= constant(text, fixed[1], given) if fixed else int(term.rstrip("u"))
    return out


def check_shaders():
    """What the record says of each kernel of a batch is what its shader declares."""
    texts = [path.read_text(encoding="utf-8") for path in KERNELS.rglob("*.wgsl")]
    for model in gpu_plan.HYBRID:
        for name, *rest in lines_of("kernel", model):
            kernel = named(rest)
            entry = rf"@workgroup_size\((\w+)\)\s*fn {kernel['entry']}\("
            text = next(text for text in texts if re.search(entry, text))
            given = {key: value for key, value in kernel.items() if key.isupper()}
            assert set(given) == set(re.findall(r"^override (\w+):", text, re.M)), name
            assert int(kernel["bindings"]) == len(re.findall(r"@binding\(", text)), name
            assert int(kernel["lanes"]) == constant(text, re.search(entry, text)[1], given), name
            # `pack_bytes` shares its file with `pack`: neither keeps anything in its group.
            kept = re.findall(r"^var<workgroup> \w+: array<(\w+), (\w+)>;", text, re.M)
            assert int(kernel["memory"]) == sum(
                BYTES[one] * constant(text, length, given) for one, length in kept), name
    product = (KERNELS / "batch/product.wgsl").read_text(encoding="utf-8")
    assert gpu_batch_calls.PACKET == constant(product, "TOKENS", {})
    assert gpu_batch_calls.UNITS * constant(product, "TOGETHER", {}) == constant(product, "LANES", {})


if __name__ == "__main__":
    checks = [(name, check) for name, check in list(globals().items()) if name.startswith("check_")]
    for name, check in checks:
        check()
        print(f"{name[6:].replace('_', ' ')}: ok")
