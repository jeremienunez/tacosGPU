"""Our engine through its command line: its recorded output read back, and one pass run
on a stand-in device by a program that answers as the command does."""
import json
import os
import pathlib
import tempfile
import time

import engines
import table as tables
from engines import Unreadable, install, leftovers, native, provenance
from engines import device as devices

from .support import raises
from .test_native import PATIENCE, SAMPLES, STAND, STEP, Stand, job_of, trial_campaign, waited

ENTRY, BACKEND, SAMPLE = "tacosgpu-android", "cpu", "tacosgpu-cpu.txt"
# Stands for the command: it says the settings it was given, then one token for each of
# the first identifiers of its prompt, up to its quota, and why it stops.
ANSWERS = """#!/bin/sh
while [ $# -gt 0 ]; do
  case "$1" in --context) context=$2;; --max-new-tokens) quota=$2;; --threads) threads=$2;; esac
  shift
done
read -r identifiers
echo "setting context given $context" >&2
echo "setting threads given $threads" >&2
for identifier in $identifiers; do
  [ "$quota" -gt 0 ] || break
  echo "token $identifier" >&2
  quota=$((quota - 1))
done
echo "stop Limit" >&2
echo "text that nobody reads"
"""
# A command that would outlive the test. It leaves its process number beside itself.
ASLEEP = '#!/bin/sh\necho $$ > "$0.pid"\nexec sleep 600\n'
SETTINGS, CLOSE = 4, 0.001  # the lines before the first token; two times that are the same, in ms
FEWER = "{stamp} setting threads started {count}\n"


def recorded_output():
    """The output of the command itself gives the counts, the context and each token's time."""
    loaded = trial_campaign()
    point = loaded.values["points"][engines.trial.POINT]
    job, module = job_of(loaded, ENTRY, BACKEND)  # read back without the prompt, as a trial does
    raw = (SAMPLES / SAMPLE).read_text()
    found = module.parse(raw, job)
    assert (found["input_tokens"], found["output_tokens"]) == (point["input"], point["output"])
    assert found["context"] == point["context"] and found["reused"] == [] and found["backend"] == BACKEND
    assert len(found["token_ms"]) == point["output"] and found["token_ms"] == sorted(found["token_ms"])
    measure = tables.measure(found, point)
    assert measure["valid"] and measure["first_token"] == tables.TIMED and measure["decode_rate"] > 0
    # The first token is counted from the start of the process: the load of the model is in it.
    lines = raw.splitlines(keepends=True)
    first, start = lines[SETTINGS].split()[0], lines[0].split()[0]
    assert abs(found["token_ms"][0] - (float(first) - float(start)) * tables.MS) < CLOSE
    # An end of text before the quota: fewer tokens than asked, and the pass says so.
    early = "".join(lines[:-2]) + lines[-1].replace("Limit", "Eos")
    assert "output_tokens" in tables.measure(module.parse(early, job), point)["cause"]
    # A command that ends without its stop line, refused or failed, is not a measure.
    assert "without its stop line" in str(raises(Unreadable, module.parse, "".join(lines[:-1]), job))
    failed = "".join(lines[:SETTINGS]) + f"{first} tacosgpu: prompt exceeds context\n"
    assert "prompt exceeds context" in str(raises(Unreadable, module.parse, failed, job))
    # The count of identifiers is the one of the file that the command read, taken on the device.
    unsaid = "".join(line for line in lines if " sent " not in line)
    assert "identifiers" in str(raises(Unreadable, module.parse, unsaid, job))
    # Fewer threads at work than the series states: the pass is not the series.
    count = engines.threads.chosen(job) - 1
    fewer = "".join(lines[:-1]) + FEWER.format(stamp=first, count=count) + lines[-1]
    assert f"{count} threads started" in str(raises(Unreadable, module.parse, fewer, job))


def alive(process):
    """Whether a process still runs. One that ended and waits for its parent does not."""
    try:
        os.kill(process, 0)
        return pathlib.Path(f"/proc/{process}/stat").read_text().rsplit(")", 1)[1].split()[0] != "Z"
    except (ProcessLookupError, FileNotFoundError):
        return False


def stand(script):
    """A campaign whose phone is a new directory that holds our command and one model."""
    root = pathlib.Path(tempfile.mkdtemp())
    for folder in ("files", "records"):
        (root / folder).mkdir()
    loaded = trial_campaign()
    model = loaded.values["engines"][ENTRY]["models"][0]
    named = {"tacosgpu": script, "weights.gguf": "weights"}
    for name, text in named.items():
        (root / "files" / name).write_text(text)
    files = {name: {"path": f"files/{name}", "sha256": provenance.sha256(root / "files" / name)} for name in named}
    about = {"version": "v1", "source": "https://example.org"}
    (root / "provenance.json").write_text(json.dumps({
        "engines": {ENTRY: dict(about, publishers=["team"], files={"tacosgpu": files["tacosgpu"]})},
        "models": {model: dict(about, publisher="team", converted_by="team",
                               files={"weights": files["weights.gguf"]})}}))
    loaded = trial_campaign(f"devices.{STAND}.remote_dir={root / 'device'}", record=root / "provenance.json")
    phone = Stand(loaded.values["devices"][STAND])
    session = engines.Session(phone, devices.Clock(), leftovers.Created(root / "created.json"),
                              root / "records" / "session.json")
    job, module = job_of(loaded, ENTRY, BACKEND)
    job["prompt"] = {"identifiers": list(range(job["point"]["input"]))}
    for name, entry in install.wanted(loaded, STAND, ENTRY).items():
        install.install(phone, phone.device, name, entry)
    return phone, session, job, module


def one_pass():
    """The command receives the identifiers and the settings of the point; each token it
    reports is stamped on the device, and nothing of the pass stays there."""
    phone, session, job, module = stand(ANSWERS)
    point, device = job["point"], pathlib.Path(phone.device["remote_dir"])
    assert module.prepare(job, session)["fresh_install"]
    handle = module.run(job, session)
    assert waited(handle)
    found = module.parse(handle.output(), job)
    assert found["answer"] == " ".join(map(str, job["prompt"]["identifiers"][:point["output"]]))
    assert found["context"] == point["context"] and found["token_ms"] == sorted(found["token_ms"])
    assert found["input_tokens"] == len(job["prompt"]["identifiers"]) == point["input"]
    assert f"setting threads given {engines.threads.chosen(job)}" in handle.output()
    assert tables.measure(found, point)["valid"]
    assert not session.created.clear(phone)
    assert not list(device.glob(native.HEARTBEAT + "*")) and not list(device.glob("*-prompt.txt"))
    # Stopping a pass ends the command itself, not only the loop that stamps its lines.
    phone, session, job, module = stand(ASLEEP)
    handle = module.run(job, session)
    mark = pathlib.Path(native.placed(job, session)[0]["files"]["tacosgpu"] + ".pid")
    deadline = time.monotonic() + PATIENCE
    while not mark.is_file() and time.monotonic() < deadline:
        time.sleep(STEP)
    command = int(mark.read_text())
    assert not handle.done() and alive(command)
    handle.stop()
    assert waited(handle) and not session.created.clear(phone)
    while alive(command) and time.monotonic() < deadline:
        time.sleep(STEP)
    assert not alive(command), "the command outlived its pass"
