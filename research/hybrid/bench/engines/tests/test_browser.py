"""An engine in the browser. A stand-in browser follows the orders of the bench as the page
does, on the desk and on a stand-in phone; the tabs of a real phone are closed through a
stand-in debugging port."""
import http.server
import json
import pathlib
import shlex
import stat
import subprocess
import tempfile
import threading
import time
import urllib.error
import urllib.request

import campaign as campaigns
import engines
import figures
from engines import Unavailable, Unreadable, browser, device as devices, kv_format, leftovers, provenance, tabs

from .support import raises
from .test_native import PATIENCE, STEP, job_of, trial_campaign, waited
from .test_tacosgpu import alive

ENTRY, ASKED, OTHER, DESK, PHONE = "tacosgpu-web", "webgpu", "wasm", "pc", "oneplus"
OPTIONS = f"engines.{ENTRY}.options."
FREE, SOON, RUNNING = 3221225472, 0.5, "4242"  # what the stand-in phone has free; a short wait
SERVED = ("page.html", "page.mjs", "adapter.mjs", "index.mjs", "weights")
# What the page does, in the words of a browser that is a program of this machine: it reads
# its files, then follows the orders. `mode` is the fault it plays.
PAGE = '''#!/usr/bin/env python3
import json, os, sys, urllib.error, urllib.request
mode, here, address = "{mode}", sys.argv[0], sys.argv[-1]
base = address.rsplit("/", 1)[0] + "/"
open(here + ".pid", "w").write(str(os.getpid()))
open(here + ".runs", "a").write(" ".join(sys.argv[1:]) + "\\n")
def status(name):
    try:
        return urllib.request.urlopen(base + name).status
    except urllib.error.HTTPError as error:
        return error.code
json.dump({{name: status(name) for name in {served} + ["run.py"]}}, open(here + ".read", "w"))
def send(body):
    urllib.request.urlopen(urllib.request.Request(base + "result", json.dumps(body).encode())).read()
job = None
while True:
    order = json.load(urllib.request.urlopen(base + "next"))
    if order["do"] == "prepare":
        job = order["job"]
        json.dump(job, open(here + ".job", "w"))
        backend = {{"webgpu": "webgpu gpu=stand/in hardware=true", "wasm": "simd"}}[job["backend"]]
        if mode == "fallback":
            backend = "simd fallback=GPUError"
        if mode != "mute":
            send({{"event": "ready", "version": "backend=" + backend, "context": job["point"]["context"]}})
    elif mode == "failed":
        send({{"event": "failed", "pass": order["pass"], "reason": "GenerationFailed"}})
    elif mode != "silent":
        count = job["point"]["output"]
        send({{"event": "result", "pass": order["pass"], "context": job["point"]["context"],
              "token_ms": [float(index + 1) for index in range(count)], "wall_ms": float(count),
              "input_tokens": job["point"]["input"], "output_tokens": count, "reused": [],
              "answer_sha256": "fingerprint", "answer_length": count}})
'''


class Pocket(devices.Still):
    """A phone that is this machine: its browser is a program, its tunnels are only noted."""

    def __init__(self, device):
        super().__init__(device, devices.Clock(), None)
        self.calls, self.removed, self.shown = [], [], None

    def snapshot(self):
        return {"stamp": self.clock.now(), "available_bytes": FREE}

    def call(self, *arguments):
        self.calls.append(list(arguments))
        return ""

    def shell(self, command):
        words = shlex.split(command)
        if words[:2] != ["am", "start"]:
            return super().shell(command)
        self.shown = subprocess.Popen([words[words.index("-p") + 1], words[words.index("-d") + 1]])
        return ""

    def remove(self, kind, value):
        self.removed.append([kind, value])
        if kind == "tab":
            self.shown.kill()
        elif kind == "file":
            pathlib.Path(value).unlink(missing_ok=True)


def stand(mode="sound", where=DESK, backend=ASKED, *sets):
    """A campaign whose browser is the stand-in, with a record of one web engine and one model."""
    root = pathlib.Path(tempfile.mkdtemp())
    for folder in ("files", "records", "device"):
        (root / folder).mkdir()
    program = root / "browser"
    program.write_text(PAGE.format(mode=mode, served=list(SERVED)))
    program.chmod(program.stat().st_mode | stat.S_IXUSR)
    model = trial_campaign().values["engines"][ENTRY]["models"][0]
    named = {"index.mjs": "the module of the engine", "weights.gguf": "weights"}
    for name, text in named.items():
        (root / "files" / name).write_text(text)
    files = {name: {"path": f"files/{name}", "sha256": provenance.sha256(root / "files" / name)} for name in named}
    about = {"version": "v1", "source": "https://example.org"}
    (root / "provenance.json").write_text(json.dumps({
        "engines": {ENTRY: dict(about, publishers=["team"], files={"index.mjs": files["index.mjs"]})},
        "models": {model: dict(about, publisher="team", converted_by="team",
                               files={"weights": files["weights.gguf"]})}}))
    loaded = trial_campaign(f"devices.{where}.browser={program}", f"devices.{PHONE}.remote_dir={root / 'device'}",
                            *sets, record=root / "provenance.json")
    kind = Pocket if where == PHONE else lambda device: devices.Still(device, devices.Clock(), None)
    phone = kind(loaded.values["devices"][where])
    session = engines.Session(phone, devices.Clock(), leftovers.Created(root / "created.json"),
                              root / "records" / "session.json")
    item = next(item for item in campaigns.series(loaded) if (item["engine"], item["backend"],
                item["device"], item["point"]) == (ENTRY, backend, where, engines.trial.POINT))
    job, module = engines.job(item, loaded.values), engines.load(loaded.values["engines"][ENTRY]["module"])
    job["prompt"] = {"text": "a" * job["point"]["input"], "identifiers": list(range(job["point"]["input"]))}
    return program, phone, session, job, module


def one_pass(module, job, session, index=0):
    session.pass_index = index
    handle = module.run(job, session)
    assert waited(handle), "the pass did not end"
    return handle.output()


def gone(process):
    deadline = time.monotonic() + PATIENCE
    while alive(process) and time.monotonic() < deadline:
        time.sleep(STEP)
    return not alive(process)


def refuses(address):
    return isinstance(raises(urllib.error.URLError, urllib.request.urlopen, address).reason, OSError)


def measured_on_the_desk():
    """The page is served with the files of the record, opened once for the series, and each
    pass gives the tokens asked, timed by the page, on the backend that the page proves."""
    program, phone, session, job, module = stand()
    point = job["point"]
    assert "does not count its load" in module.prepare(job, session)["version"]
    assert not pathlib.Path(str(program) + ".runs").exists()  # nothing is launched to prepare
    for index in range(2):
        found = module.parse(one_pass(module, job, session, index), job)
        assert figures.measure(found, point)["valid"] and found["backend"] == ASKED
        assert (found["input_tokens"], found["output_tokens"]) == (point["input"], point["output"])
        assert found["context"] == point["context"] and len(found["token_ms"]) == point["output"]
    runs = pathlib.Path(str(program) + ".runs").read_text().splitlines()
    assert len(runs) == 1 and all(word in runs[0] for word in job["options"]["arguments"])
    read = json.loads(pathlib.Path(str(program) + ".read").read_text())
    assert read.pop("run.py") == http.server.HTTPStatus.NOT_FOUND  # only the declared files exist
    assert set(read) == set(SERVED) and set(read.values()) == {http.server.HTTPStatus.OK}
    told = json.loads(pathlib.Path(str(program) + ".job").read_text())
    assert told["point"] == point and told["backend"] == ASKED and told["options"] == job["options"]
    assert told["prompt"] == job["prompt"] and told["bytes"] == {"weights": len("weights")}
    # The series ends: the browser ends with its guard, and the next series shuts the page.
    address, profile = runs[0].split()[-1], next(word for word in runs[0].split() if "user-data-dir" in word)
    process = int(pathlib.Path(str(program) + ".pid").read_text())
    assert alive(process) and urllib.request.urlopen(address).status == http.server.HTTPStatus.OK
    assert not session.created.clear(phone) and gone(process), "the browser outlived its series"
    module.prepare(job, session)
    assert refuses(address) and not pathlib.Path(profile.partition("=")[2]).exists()


def stopped_on_the_desk():
    """Stopping a pass ends the browser itself and the page, at once."""
    program, phone, session, job, module = stand("silent")
    handle = module.run(job, session)
    mark = pathlib.Path(str(program) + ".job")
    deadline = time.monotonic() + PATIENCE
    while not mark.is_file() and time.monotonic() < deadline:
        time.sleep(STEP)
    process = int(pathlib.Path(str(program) + ".pid").read_text())
    assert not handle.done() and alive(process)
    handle.stop()
    assert waited(handle) and gone(process), "the browser outlived its pass"
    assert "stopped" in str(raises(Unreadable, module.parse, handle.output(), job))
    assert not session.created.clear(phone)


def page_faults():
    """A page that fails, that says nothing, or that fell on another backend gives no measure."""
    program, phone, session, job, module = stand("failed")
    assert "GenerationFailed" in str(raises(Unreadable, module.parse, one_pass(module, job, session), job))
    session.created.clear(phone)
    program, phone, session, job, module = stand("mute", DESK, ASKED, f"{OPTIONS}ready_seconds={SOON}")
    assert "said nothing" in str(raises(Unreadable, module.parse, one_pass(module, job, session), job))
    session.created.clear(phone)
    program, phone, session, job, module = stand("fallback")
    assert "fallback refused" in str(raises(Unreadable, module.parse, one_pass(module, job, session), job))
    session.created.clear(phone)
    program, phone, session, job, module = stand("sound", DESK, OTHER)
    assert module.parse(one_pass(module, job, session), job)["backend"] == OTHER
    session.created.clear(phone)
    # A file of the page that is not on this machine: refused before anything is launched.
    program, phone, session, job, module = stand("sound", DESK, ASKED, f"{OPTIONS}adapter=absent.mjs")
    assert "absent.mjs" in str(raises(Unavailable, module.prepare, job, session))
    assert not pathlib.Path(str(program) + ".runs").exists() and not session.created.items


def backends_told():
    """What the page says of its backend, word for word: a fallback is refused, whatever the
    backend it fell on, and a page that names no backend proves none."""
    loaded = trial_campaign()

    def read(said, backend=ASKED):
        job, module = job_of(loaded, ENTRY, backend)
        point = job["point"]
        ready = {"event": "ready", "version": said, "context": point["context"]}
        result = {"context": point["context"], "input_tokens": point["input"], "output_tokens": point["output"],
                  "token_ms": list(range(1, point["output"] + 1)), "reused": [], "answer_sha256": "", "answer_length": 0}
        return figures.measure(module.parse(json.dumps({"ready": ready, "result": result}), job), point)

    sound = "backend=webgpu gpu=maker/chip hardware=true"
    for said in ("backend=scalar fallback=NoJSPI", "backend=scalar", "backend=simd fallback=DeviceLost",
                 "backend=simd", "backend=another fallback=GPUError", "fallback=GPUError " + sound):
        assert "fallback refused" in str(raises(Unreadable, read, said)), said
    assert read(sound)["backend"] == ASKED
    for said in ("backend=simd", "backend=scalar"):  # both are the processor, through WASM
        assert read(said, OTHER)["backend"] == OTHER
    for said in ("backend=webgpu gpu=none", "backend=another"):  # nothing is proved, and it is said
        assert read(said)["valid"] and read(said)["backend"] == engines.trial.UNCONFIRMED
    # The witness says the format of its cache; our module does not yet, and nothing stands for it.
    told = {"bitgpu-web": "compute=BitGPU WebGPU gpu=maker/chip hardware=true kv=f32", ENTRY: sound}
    cached = {name: kv_format.proved(job_of(loaded, name, ASKED)[0], json.dumps({"ready": {"version": said}}))
              for name, said in told.items()}
    assert cached == {"bitgpu-web": "f32", ENTRY: engines.trial.UNCONFIRMED}
    # A page that refuses the point in its own words is told apart from a page that fails.
    for name, said, refusal in (("bitgpu-web", "memory-budget", "memory-budget"), ("bitgpu-web", "binding-limit", "binding-limit"),
                                (ENTRY, "DeviceLimits: context 4", "DeviceLimits: context 4"),
                                (ENTRY, "InsufficientMemory: context 4", "InsufficientMemory: context 4"),
                                (ENTRY, "GenerationFailed", None), ("bitgpu-web", "the worker failed", None)):
        output = json.dumps({"error": f"Unavailable: the page failed: {said}"})
        assert engines.refusal(job_of(loaded, name, ASKED)[0], output) == refusal, said
    adapter_keeps_the_reason()


# Our adapter itself, on a stand-in of the public module that refuses where the order says.
ADAPTER_TRIAL = """
import {prepare, generate} from "./tacosgpu_web.mjs";
globalThis.fetch = async () => ({ok: true, blob: async () => null});
const job = {backend: "wasm", point: {context: 4, input: 2, output: 2},
  options: {asked: {wasm: "auto"}, settings: {}, word: " a", added_tokens: 0}};
for (const at of ["load", "generate", "stop"]) {
  globalThis.at = at;
  try { await prepare(job); await generate(job, () => {}); } catch (error) { console.log(error.message); }
}
"""
ADAPTER_MODULE = """
const refuse = () => {
  throw Object.assign(Error("InsufficientMemory"), {code: "InsufficientMemory", setting: "context"});
};
export async function loadBonsai() {
  if (globalThis.at === "load") refuse();
  return {backend: "scalar", context: 4,
    generate: async () => globalThis.at === "generate" ? refuse() : {stop: "memory"}};
}
"""


def adapter_keeps_the_reason():
    """A refusal keeps its setting when the model opens, when it takes the prompt, and when a full
    card ends the answer."""
    adapter = pathlib.Path(browser.__file__).with_name("tacosgpu_web.mjs")
    with tempfile.TemporaryDirectory() as work:
        for name, text in (("tacosgpu_web.mjs", adapter.read_text()), ("index.mjs", ADAPTER_MODULE),
                           ("trial.mjs", ADAPTER_TRIAL)):
            (pathlib.Path(work) / name).write_text(text)
        said = subprocess.run(["node", "trial.mjs"], cwd=work, check=True, capture_output=True, text=True)
    assert said.stdout.splitlines() == ["InsufficientMemory: context 4"] * len(("load", "generate", "stop"))


def given_back_by_the_phone():
    """On the phone the page comes through a tunnel and opens in a tab: both are recorded,
    and removed with the series, the tab first. A stop closes the tab at once."""
    program, phone, session, job, module = stand("sound", PHONE)
    job["options"]["available_bytes"] = allowed = FREE + 1
    found = module.parse(one_pass(module, job, session), job)
    assert figures.measure(found, job["point"])["valid"] and found["backend"] == ASKED
    told = json.loads(pathlib.Path(str(program) + ".job").read_text())
    assert told["available_bytes"] == allowed  # what the entry says: what the phone has free is no limit
    address = pathlib.Path(str(program) + ".runs").read_text().split()[-1]
    port = "tcp:" + address.split(":")[2].split("/")[0]
    tab = tabs.named(job["options"]["devtools"], address.rsplit("/", 1)[0] + "/")
    assert phone.calls == [["reverse", port, port]]
    assert sorted(session.created.items) == sorted([["tunnel", port], ["tab", tab]])
    assert not session.created.clear(phone) and phone.removed == [["tab", tab], ["tunnel", port]]
    assert gone(phone.shown.pid)
    program, phone, session, job, module = stand("silent", PHONE)
    handle = module.run(job, session)
    deadline = time.monotonic() + PATIENCE
    while not pathlib.Path(str(program) + ".job").is_file() and time.monotonic() < deadline:
        time.sleep(STEP)
    handle.stop()
    assert waited(handle) and gone(phone.shown.pid) and phone.removed[0][0] == "tab"
    assert not session.created.clear(phone)


class Port(http.server.BaseHTTPRequestHandler):
    """The debugging port of a browser: the list of its tabs, and a way to close one."""
    tabs, closed = [], []

    def do_GET(self):
        name = self.path.rsplit("/", 1)[1]
        body = json.dumps(self.tabs).encode() if name == "list" else b"closed"
        if name != "list":
            self.closed.append(name)
        self.send_response(http.server.HTTPStatus.OK)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *arguments):
        pass


def tabs_closed_by_their_address():
    """Only the tabs of the session are closed, the port is given back whatever happens, and
    a browser that no longer runs is not asked."""
    values = trial_campaign().values
    address = f"http://{values['server']['host']}:1/secret/"
    Port.tabs = [{"id": "ours", "url": address + "page.html"}, {"id": "theirs", "url": "https://example.org/"}]
    server = http.server.ThreadingHTTPServer((values["server"]["host"], 0), Port)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    phone, calls = devices.Adb.__new__(devices.Adb), []
    phone.device = values["devices"][PHONE]
    phone.call = lambda *arguments: calls.append(list(arguments)) or str(server.server_port)
    phone.shell = lambda command: RUNNING
    phone.remove("tab", tabs.named("socket", address))
    forward, back = ["forward", "tcp:0", "localabstract:socket"], ["forward", "--remove", f"tcp:{server.server_port}"]
    assert Port.closed == ["ours"] and calls == [forward, back]
    server.shutdown()
    server.server_close()
    del calls[:]
    raises(OSError, phone.remove, "tab", tabs.named("socket", address))  # the port does not answer
    assert calls == [forward, back]
    del calls[:]
    phone.shell = lambda command: ""
    phone.remove("tab", tabs.named("socket", address))
    assert not calls
