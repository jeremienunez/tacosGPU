"""The points of load: who receives them, their refusals, and the largest model."""
import contextlib
import io
import json
import pathlib
import struct
import tempfile

import campaign
import run
import table
from engines import gguf, provenance

from . import test_provenance
from .support import A, ONE, VALUES, go, raises, statuses
from .test_native import OVERLAY, server_that_refuses

LOADS = {"charge-8k": (7936, 256, 8192), "charge-32k": (32512, 256, 32768), "soutenu": (128, 4096, 8192)}
WHOLE, LONGEST, LARGEST = "charge-max", "tres-long", "27b"
MODEL = VALUES["engines"][ONE["engine"]]["models"][0]
WINDOW = 512  # a context that a model file fixes, as one of the other engines has it
# A model file reduced to its header. Its figures are those of no model.
DENSE = {"general.architecture": "qwen3", "qwen3.context_length": 2000, "qwen3.block_count": 6,
         "qwen3.attention.head_count_kv": 2, "qwen3.attention.key_length": 8, "qwen3.attention.value_length": 8}
NUMBER, TEXT, VERSION = 4, 8, 3  # how GGUF names an unsigned integer and a text; its version


def header(keys):
    """The bytes of a GGUF file that holds these keys and no tensor."""
    def text(value):
        return struct.pack("<Q", len(value)) + value.encode()
    out = b"GGUF" + struct.pack("<IQQ", VERSION, 0, len(keys))
    for name, value in keys.items():
        out += text(name) + (struct.pack("<I", TEXT) + text(value) if isinstance(value, str)
                             else struct.pack("<II", NUMBER, value))
    return out


def declared(**changes):
    """A provenance record whose model file declares the keys of DENSE, and its settings."""
    path = test_provenance.record()
    weights = path.parent / "model.bin"
    weights.write_bytes(header({**DENSE, **changes}))
    content = json.loads(path.read_text())
    content["models"][MODEL]["files"]["weights"]["sha256"] = provenance.sha256(weights)
    path.write_text(json.dumps(content))
    return f"provenance.record={path}", f"models.{MODEL}.vocabulary=counted"


def bdd_e45_load_points_on_gpu_only():
    loaded = campaign.load(OVERLAY)
    values, listed = loaded.values, campaign.series(loaded)
    points, frontier = values["points"], values["series"]["processor_context_at_most"]
    assert {name: tuple(points[name][key] for key in ("input", "output", "context")) for name in LOADS} == LOADS
    assert frontier == points["long"]["context"]
    graphics = {name for name, backend in values["backends"].items() if backend["graphics"]}
    for name, entry in values["engines"].items():
        usual = entry["best"] if entry["best"] in graphics else None
        for device in entry["devices"]:
            for point in (*LOADS, WHOLE):
                found = [(item["backend"], item["model"]) for item in listed
                         if (item["engine"], item["device"], item["point"]) == (name, device, point)]
                due = usual and (point != "soutenu" or values["devices"][device]["kind"] == "phone")
                assert found == ([(usual, model) for model in entry["models"]] if due else []), (name, device, point)
    for item in listed:  # the processor: no point of load, no context above its frontier
        if item["backend"] not in graphics:
            assert item["point"] not in (*LOADS, WHOLE) and points[item["point"]]["context"] <= frontier, item
    assert any(item["point"] == LONGEST for item in listed)
    # It goes up to its frontier: a best backend that is a processor is measured there too.
    best = {name for name, entry in values["engines"].items() if entry["best"] not in graphics}
    assert best and best == {item["engine"] for item in listed if item["backend"] not in graphics
                             and points[item["point"]]["context"] == frontier}
    # The rule holds when the anchor moves: every backend is measured there, the processor is not.
    for point in (LONGEST, *LOADS, WHOLE):
        moved = [item for item in campaign.series(campaign.load(run.REHEARSAL, [f"series.anchor_point={point}"]))
                 if item["point"] == point]
        assert moved and {item["backend"] for item in moved} == {"gpu"}, point
    # An engine with two graphics backends carries the load on its best one alone, and a point
    # that takes the whole context is a point of load, even where nothing says so.
    both = [A + 'backends=["cpu","opencl","gpu"]', f"points.{WHOLE}.load=false"]
    for best, carrier in (("gpu", "gpu"), ("cpu", "opencl")):
        for point in (WHOLE, "charge-8k"):
            found = {item["backend"] for item in campaign.series(campaign.load(run.REHEARSAL, [*both, f"{A}best={best}"]))
                     if (item["engine"], item["point"]) == (ONE["engine"], point)}
            assert found == {carrier}, (best, point, found)
    # A backend that the campaign does not describe, or a point that gives a size it must not.
    for wrong, named in ((A + 'backends=["gpu","npu"]', "npu"), (f"points.{WHOLE}.context={WINDOW}", WHOLE),
                         ("points.soutenu.devices=[\"tablet\"]", "tablet")):
        assert named in str(raises(campaign.Refused, campaign.load, run.REHEARSAL, [wrong])), wrong


def refused(point, *sets, rest=None):
    """The line of the first engine at `point`, refused; the other engine is still measured."""
    made, _, out = go(*sets, only={"point": point, "backend": ONE["backend"]}, rest=rest)
    lines = {line["engine"]: line for line in table.rows(table.load(out / "sessions"))}
    line = lines[ONE["engine"]]
    assert line["status"] == "refused" and line["point"] == point and line["median_rate"] is None, line
    # No smaller context is measured in its place: one line, and no pass that gave a figure.
    mine = [record for record in made if record["series"]["engine"] == ONE["engine"]]
    assert len(mine) == 1 and not any(entry["valid"] for entry in mine[0]["passes"]), mine
    return line["cause"], [line["status"] for name, line in lines.items() if name != ONE["engine"]], out


def bdd_e46_load_refusal_on_the_line():
    launch, bits = declared(), VALUES["kv_formats"]["f16"]["bits"]
    form = A + 'kv.gpu=["f16"]'
    # The point takes the context that the file declares, and its prompt is what the answer leaves.
    made, _, out = go(*launch, form, only=dict(ONE, point=WHOLE))
    output, context = VALUES["points"][WHOLE]["output"], DENSE["qwen3.context_length"]
    assert statuses(made) == ["complete"], made
    assert made[0]["point"] == {"input": context - output, "output": output, "context": context}
    assert made[0]["passes"][0]["input_tokens"] == context - output
    assert table.rows(table.load(out / "sessions"))[0]["gaps"].count("context") == 0
    # An engine that does not set its context is refused on every point of load, before any launch.
    for setting, told in ((f"fixed_context={WINDOW}", str(WINDOW)), ("dynamic_context=true", "no window")):
        for point in (WHOLE, "charge-8k"):
            cause, others, out = refused(point, *launch, f"{A}options.{setting}")
            assert told in cause and "context" in cause and others == ["complete"], cause
            assert not next(one for one in table.load(out / "sessions") if one["status"] == "refused")["passes"]
    assert statuses(go(*launch, f"{A}options.fixed_context={WINDOW}")[0]) == ["complete"]  # not a point of load
    # The cache of the point counts in what is needed, and little free memory refuses nothing.
    layers, heads, sizes = DENSE["qwen3.block_count"], DENSE["qwen3.attention.head_count_kv"], 8 + 8
    cache = context * layers * heads * sizes * bits // 8
    made, _, _ = go(*launch, form, only=dict(ONE, point=WHOLE), rest={"available_bytes": 1})
    assert statuses(made) == ["complete"]
    assert made[0]["memory"]["needed_bytes"] == VALUES["models"][MODEL]["need_bytes"] + cache
    # A hybrid file keeps a cache for its attention layers alone.
    for interval, kept in ((1, layers), (3, layers // 3)):
        name = tempfile.mkdtemp() + "/model"
        pathlib.Path(name).write_bytes(header({**DENSE, "qwen3.full_attention_interval": interval}))
        assert gguf.read(name) == {"context": context, "cache_values": kept * heads * sizes}
    # The engine itself says that the point does not fit: its own line is kept, nothing is tried again.
    own = [A + "options.fault=error", A + "options.refusals=generation failed"]
    cause, others, out = refused(WHOLE, *launch, *own)
    assert "generation failed" in cause and others == ["complete"]
    assert statuses(go(*launch, own[0], only=dict(ONE, point=WHOLE))[0]) == ["unmeasured"]  # not a known refusal
    server_that_refuses()
    # A file that declares no context, or that is not read here: refused, no context is assumed.
    cause, _, _ = refused(WHOLE, *declared(**{"general.architecture": "other"}))
    assert "declares no context" in cause
    cause, _, _ = refused(WHOLE, f"provenance.record={test_provenance.record()}")
    assert "declares no context" in cause
    # A context that the answer alone fills leaves no place for a prompt: both figures are said.
    cause, _, _ = refused(WHOLE, *declared(**{"qwen3.context_length": output}))
    assert cause.count(str(output)) == 2, cause
    # The same refusal is written once, however many times the campaign is launched again.
    for _ in range(2):
        go(*launch, A + "options.dynamic_context=true", only=dict(ONE, point=WHOLE), out=out)
    lines = [line for line in table.rows(table.load(out / "sessions")) if "no window" in line["cause"]]
    assert len(lines) == 1


def bdd_e47_largest_model_on_desk_only():
    values = campaign.load(OVERLAY).values
    largest = max(values["models"], key=lambda name: values["models"][name]["need_bytes"])
    assert LARGEST in largest
    listed = campaign.series(campaign.load(OVERLAY))
    mine = [item for item in listed if item["model"] == largest]
    assert mine and {item["device"] for item in mine} == {"pc"} and {item["backend"] for item in mine} == {"cuda"}
    assert {values["engines"][item["engine"]]["module"] for item in mine} == {"llama_cpp"}
    assert {item["point"] for item in mine} >= {ONE["point"], "long", LONGEST, WHOLE, *set(LOADS) - {"soutenu"}}
    # Asked on the phone, by its model or by its device: refused, and nothing is created.
    engine, phone = mine[0]["engine"], "llama-cpp-android-vulkan"
    for wrong, name in ((f'engines.{phone}.models=["{largest}"]', phone),
                        (f'engines.{engine}.devices=["pc","oneplus"]', engine)):
        fault, = raises(campaign.Refused, campaign.load, OVERLAY, [wrong]).faults
        assert largest in fault and name in fault and "oneplus" in fault, fault
        out = pathlib.Path(tempfile.mkdtemp())
        with contextlib.redirect_stdout(io.StringIO()) as said:
            assert run.main(["--campaign", str(OVERLAY), "--set", wrong, "--out", str(out)]) == 2
        assert largest in said.getvalue() and not list(out.iterdir())
