"""The real engines: their recorded outputs read back, and their files on a device.
The samples are outputs of the engines themselves, cut to the lines that are read."""
import json
import os
import pathlib
import re
import shutil
import stat
import tempfile
import time

import campaign as campaigns
import engines
import figures
from engines import Unavailable, Unreadable, device as devices, install, kv_format, leftovers, native, provenance, trial

from .support import HERE, raises

SAMPLES = pathlib.Path(__file__).parent / "samples"
OVERLAY = HERE / "engines" / "concurrents.json"
NOWHERE = "absent.json"
REAL = {"llama_cpp-cuda.json": ("llama-cpp-pc", "cuda"), "llama_cpp-cpu.json": ("llama-cpp-pc", "cpu"),
        "litert_lm-gpu.txt": ("litert-lm-pc-gpu", "gpu"), "litert_lm-cpu.txt": ("litert-lm-pc-cpu", "cpu"),
        "mnn-cpu.txt": ("mnn-android", "cpu"), "executorch-cpu.txt": ("executorch-android-check", "cpu"),
        "mlx_lm-cuda.txt": ("mlx-lm-pc", "cuda"), "tacosgpu-wgpu.txt": ("tacosgpu-pc-wgpu", "wgpu"),
        # read on the phone itself: OpenCL for LiteRT-LM and for MNN, Vulkan for llama.cpp
        "litert_lm-opencl.txt": ("litert-lm-android-gpu", "gpu"), "mnn-opencl.txt": ("mnn-android", "opencl"),
        "llama_cpp-vulkan.json": ("llama-cpp-android-vulkan", "vulkan")}
SAYS_ITS_CACHE, IN_16_BITS = "llama_cpp", "f16"  # the one tool whose output gives the format of its cache
COMPUTED = ("mnn", "mlx_lm")  # tools that give no time of a first token: it is computed, and said so
FELL_BACK = {"llama_cpp-cpu.json": ("llama-cpp-pc", "cuda"), "litert_lm-cpu.txt": ("litert-lm-pc-gpu", "gpu"),
             "tacosgpu-cpu.txt": ("tacosgpu-pc-wgpu", "wgpu")}
MNN_FELL = "Can't Find type=3 backend, use 0 instead\n"  # what MNN prints when OpenCL is not there
STAND, TOOL, PATIENCE, STEP = "oneplus", "litert-lm-android-cpu", 20, 0.05
HELD = 2  # the server sends one event out of two when a character is cut across two tokens
ASLEEP = "#!/bin/sh\nexec sleep 600\n"  # a program that would outlive the test
LOOKED, OUTLASTED = 2, 2  # seconds a stand-in pass lasts; how many guards a long wait lasted
SERVER, PROGRAM, WEIGHTS = "llama-cpp-pc", "llama-server", "weights"
# Its port still taken, then no room for the cache: what one server says at each of its starts.
STARTS = """#!/bin/sh
cd "{root}"
echo launched >> starts
[ "$(wc -l < starts)" -eq 1 ] && echo "couldn't bind HTTP server socket" && exit 1
cat "{said}"
exit 1
"""


def trial_campaign(*sets, record=NOWHERE):
    sets = [f"provenance.record={record}", *sets]
    return campaigns.load(OVERLAY, [*sets, *trial.sets(campaigns.load(OVERLAY, sets).values)])


def job_of(loaded, engine, backend):
    item = next(item for item in campaigns.series(loaded) if item["point"] == trial.POINT
                and (item["engine"], item["backend"]) == (engine, backend))
    return engines.job(item, loaded.values), engines.load(loaded.values["engines"][engine]["module"])


def real_outputs():
    """Each engine's own output gives the counts asked, the context, and proves its backend."""
    loaded = trial_campaign()
    point = loaded.values["points"][trial.POINT]
    for name, (engine, backend) in REAL.items():
        job, module = job_of(loaded, engine, backend)
        found, kv = module.parse((SAMPLES / name).read_text(), job), kv_format.proved(job, (SAMPLES / name).read_text())
        assert found["backend"] == backend, (name, found["backend"])
        assert kv == (IN_16_BITS if name.startswith(SAYS_ITS_CACHE) else trial.UNCONFIRMED), (name, kv)
        assert (found["input_tokens"], found["output_tokens"]) == (point["input"], point["output"]), name
        assert found["context"] == point["context"] and found["reused"] == [], name
        assert found.get("token_ms") or found["own_rate"] > 0 and found["rate_definition"], name
        assert bool(found.get("first_token_computed")) == name.startswith(COMPUTED), name
        how = figures.measure(found, point)["first_token"]  # said on the pass, then on the line
        assert how == (figures.COMPUTED if name.startswith(COMPUTED) else figures.TIMED), name
    # The processor's output while the graphics card was asked: a fallback, refused.
    for name, (engine, backend) in FELL_BACK.items():
        job, module = job_of(loaded, engine, backend)
        assert "fallback refused" in str(raises(Unreadable, module.parse, (SAMPLES / name).read_text(), job))
    # On the phone the graphics device may open while the graph of the decoding stays on the
    # processor: only a graph delegated whole proves the graphics processor.
    job, module = job_of(loaded, "litert-lm-android-gpu", "gpu")
    partly = re.sub(r"Replacing \d+ out of", "Replacing 0 out of", (SAMPLES / "litert_lm-opencl.txt").read_text())
    assert "fallback refused" in str(raises(Unreadable, module.parse, partly, job))
    job, module = job_of(loaded, "mnn-android", "opencl")
    table = (SAMPLES / "mnn-cpu.txt").read_text().replace("| CPU   ", "| OPENCL")
    assert module.parse(table, job)["backend"] == "opencl"
    assert "fallback refused" in str(raises(Unreadable, module.parse, MNN_FELL + table, job))
    # An output without the line that proves: no backend is written for it.
    job, module = job_of(loaded, "llama-cpp-pc", "cuda")
    silent = json.loads((SAMPLES / "llama_cpp-cuda.json").read_text())
    silent["log"] = "\n".join(line for line in silent["log"].splitlines() if "n_ctx" in line)
    assert module.parse(json.dumps(silent), job)["backend"] is None
    # A character cut across tokens: the server holds them back and sends fewer events than
    # tokens. Its own count and its own rate are kept, under the name of its own definition.
    held = json.loads((SAMPLES / "llama_cpp-cuda.json").read_text())
    held["events"], timings = held["events"][::HELD], held["final"]["timings"]
    found = module.parse(json.dumps(held), job)
    assert found["output_tokens"] == timings["predicted_n"] == point["output"] and "token_ms" not in found
    assert found["own_rate"] == timings["predicted_per_second"] and "llama.cpp" in found["rate_definition"]
    assert found["first_token_ms"] == held["events"][0]["ms"] and not found.get("first_token_computed")
    assert figures.measure(found, point)["valid"], figures.measure(found, point)["cause"]
    # More tokens sent than the server counts: neither count can be trusted.
    held["events"] = json.loads((SAMPLES / "llama_cpp-cuda.json").read_text())["events"] * HELD
    assert "the server counts" in str(raises(Unreadable, module.parse, json.dumps(held), job))
    # A cut output, or one that reused earlier work, is not a measure.
    job, module = job_of(loaded, "litert-lm-pc-cpu", "cpu")
    whole = (SAMPLES / "litert_lm-cpu.txt").read_text()
    raises(Unreadable, module.parse, whole[:whole.rindex("\nend")], job)
    job, module = job_of(loaded, "llama-cpp-pc", "cuda")
    cached = json.loads((SAMPLES / "llama_cpp-cuda.json").read_text())
    cached["final"]["timings"]["cache_n"] = len(cached["events"])
    assert module.parse(json.dumps(cached), job)["reused"]
    # A window that the engine cannot set is said on its line, never passed over.
    loaded = trial_campaign("engines.mlx-lm-pc.options.dynamic_context=false")
    job, module = job_of(loaded, "mlx-lm-pc", "cuda")
    assert module.parse((SAMPLES / "mlx_lm-cuda.txt").read_text(), job)["context"] is None


class Stand(devices.Still):
    """A phone that is a directory of this machine: the same shell lines, no cable."""

    def __init__(self, device, spoil=False):
        super().__init__(device, devices.Clock(), None)
        self.spoil = spoil

    def push(self, local, remote):
        shutil.copyfile(local, remote)
        if self.spoil:
            pathlib.Path(remote).write_text("another file")

    def remove(self, kind, value):
        assert kind == "file", value
        devices.Adb.remove(self, kind, value)  # the shell line of the phone, in this directory


def stand(script):
    """A campaign whose phone is a new directory, with a record of one tool and one model."""
    root = pathlib.Path(tempfile.mkdtemp())
    (root / "files").mkdir()
    loaded = trial_campaign()
    model = loaded.values["engines"][TOOL]["models"][0]
    named = {"litert_lm": script, "liblitert-lm.so": "library", "weights.bin": "weights"}
    for name, text in named.items():
        (root / "files" / name).write_text(text)
    files = {name: {"path": f"files/{name}", "sha256": provenance.sha256(root / "files" / name)} for name in named}
    about = {"version": "v1", "source": "https://example.org"}
    (root / "provenance.json").write_text(json.dumps({
        "engines": {"litert-lm-android": dict(about, publishers=["team"], files={
            name: files[name] for name in ("litert_lm", "liblitert-lm.so")})},
        "models": {model: dict(about, publisher="team", converted_by="team",
                               files={"weights": files["weights.bin"]})}}))
    loaded = trial_campaign(f"devices.{STAND}.remote_dir={root / 'device'}",
                            record=root / "provenance.json")
    phone = Stand(loaded.values["devices"][STAND])
    created = leftovers.Created(root / "created.json")
    session = engines.Session(phone, devices.Clock(), created, root / "device" / "session.json")
    job, module = job_of(loaded, TOOL, "cpu")
    return loaded, phone, session, job, module


def waited(handle):
    deadline = time.monotonic() + PATIENCE
    while not handle.done() and time.monotonic() < deadline:
        time.sleep(STEP)
    return handle.done()


def installed_files():
    """A series starts only on files that the installer proved on the device."""
    sample = (SAMPLES / "litert_lm-cpu.txt").read_text()
    loaded, phone, session, job, module = stand(f"#!/bin/sh\ncat <<'END'\n{sample}END\n")
    device, entries = phone.device, install.wanted(loaded, STAND, TOOL)
    assert "litert_lm: not installed on the device" in str(raises(Unavailable, module.prepare, job, session))
    # More to send than the device has free: nothing is sent, and the reason is given.
    free, install.free_bytes = install.free_bytes, lambda *_: 0
    assert "0 free on the device" in str(raises(Unavailable, install.install, phone, device, *list(entries.items())[0]))
    install.free_bytes = free
    for name, entry in entries.items():
        assert {what for _, what in install.install(phone, device, name, entry)} == {install.SENT}
        assert {what for _, what in install.install(phone, device, name, entry)} == {install.THERE}
    # The series runs the installed program under its guard and reads its real output.
    assert module.prepare(job, session)["fresh_install"]
    handle = module.run(job, session)
    assert waited(handle) and module.parse(handle.output(), job)["backend"] == "cpu"
    assert not module.prepare(job, session)["fresh_install"]
    program = pathlib.Path(native.placed(job, session)[0]["files"]["litert_lm"])
    assert str(program).startswith(device["remote_dir"]) and program.stat().st_mode & stat.S_IXUSR
    assert not session.created.clear(phone) and not list(program.parents[1].glob(native.HEARTBEAT + "*"))
    # A file changed on the device after its install is refused, with its name.
    program.write_text("changed")
    assert "litert_lm: not installed on the device, or changed" in str(raises(Unavailable, module.prepare, job, session))
    for name, entry in entries.items():  # sent again, it can be taken away with the others
        install.install(phone, device, name, entry)
        install.remove(phone, device, name, entry)
    assert not [path for path in pathlib.Path(device["remote_dir"]).iterdir() if path.name != "session.json"]
    # A copy that is not the file of the record does not stay on the device.
    phone.spoil = True
    name, entry = list(entries.items())[0]
    assert "not the file of the provenance record" in str(raises(Unavailable, install.install, phone, device, name, entry))
    assert not list(pathlib.Path(device["remote_dir"]).rglob("litert_lm"))


def bdd_e43_guard_after_wait():
    sample = (SAMPLES / "litert_lm-cpu.txt").read_text()
    # Long enough for the guard to look at it once, as a real pass is.
    loaded, phone, session, job, module = stand(f"#!/bin/sh\nsleep {LOOKED}\ncat <<'END'\n{sample}END\n")
    for name, entry in install.wanted(loaded, STAND, TOOL).items():
        install.install(phone, phone.device, name, entry)
    module.prepare(job, session)
    assert waited(module.run(job, session))
    beat = pathlib.Path(native.guard(job, session))
    late = time.time() - OUTLASTED * phone.device["guard_seconds"]
    os.utime(beat, (late, late))  # the wait before the next pass outlasted the guard
    handle = module.run(job, session)
    assert waited(handle) and module.parse(handle.output(), job)["backend"] == "cpu"
    # The guard still ends a program whose bench gives no sign: its heartbeat grows old again.
    loaded, phone, session, job, module = stand(ASLEEP)
    for name, entry in install.wanted(loaded, STAND, TOOL).items():
        install.install(phone, phone.device, name, entry)
    handle = module.run(job, session)
    os.utime(native.guard(job, session), (late, late))
    assert waited(handle)
    session.created.clear(phone)


def stopped_at_once():
    """Stopping a pass ends the program on the device: it loses its heartbeat."""
    loaded, phone, session, job, module = stand(ASLEEP)
    for name, entry in install.wanted(loaded, STAND, TOOL).items():
        install.install(phone, phone.device, name, entry)
    handle = module.run(job, session)
    assert not handle.done()
    handle.stop()
    assert waited(handle)
    assert not session.created.clear(phone)


def server_that_refuses():
    """A server that ends at once is launched again, until it says that the point does not fit:
    its own words are then the reason."""
    said, root = SAMPLES / "llama_cpp-refused.txt", pathlib.Path(tempfile.mkdtemp())
    (root / PROGRAM).write_text(STARTS.format(root=root, said=said))
    (root / PROGRAM).chmod(stat.S_IRWXU)
    (root / WEIGHTS).write_text(WEIGHTS)
    model, about = trial_campaign().values["engines"][SERVER]["models"][0], {"version": "v1", "source": "https://example.org"}
    files = {name: {name: {"path": name, "sha256": provenance.sha256(root / name)}} for name in (PROGRAM, WEIGHTS)}
    (root / "provenance.json").write_text(json.dumps({
        "engines": {SERVER: dict(about, publishers=["team"], files=files[PROGRAM])},
        "models": {model: dict(about, publisher="team", converted_by="team", files=files[WEIGHTS])}}))
    loaded, clock = trial_campaign(record=root / "provenance.json"), devices.Clock()
    job, module = job_of(loaded, SERVER, "cuda")
    job["prompt"] = {"identifiers": [0] * job["point"]["input"]}
    phone, created = devices.Still(loaded.values["devices"]["pc"], clock, None), leftovers.Created(root / "created.json")
    handle = module.run(job, engines.Session(phone, clock, created, root / "session.json"))
    assert waited(handle), "launched again and again"
    told = engines.refusal(job, handle.output())
    assert told and told in said.read_text() and "kv cache" in told, handle.output()
    assert told in str(raises(Unreadable, module.parse, handle.output(), job))
    assert (root / "starts").read_text().split() == ["launched"] * 2 and not created.clear(phone)
