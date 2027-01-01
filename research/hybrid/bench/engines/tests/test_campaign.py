"""The campaign file, its settings, and what makes a series the same or another."""
import contextlib
import hashlib
import io
import json
import pathlib
import subprocess
import tempfile

import campaign
import engines
import run
import table
from engines import leftovers, threads, trial

from . import test_provenance
from .support import A, ONE, POINT, SERIES, VALUES, go, raises, statuses


# The points and the series decided for the comparison, as (input, output, context). The last
# one takes the context that the model file declares, and its prompt is what the answer leaves.
DECIDED = {"court-128": (128, 128, 512), "court-256": (256, 128, 512), "court-384": (384, 128, 512),
           "long": (1024, 256, 2048), "tres-long": (3584, 256, 4096), "charge-8k": (7936, 256, 8192),
           "charge-32k": (32512, 256, 32768), "soutenu": (128, 4096, 8192), "charge-max": (None, 256, None)}
SERIES_DECIDED = {"warmups": 3, "measures": 5, "reduced_warmups": 1, "reduced_measures": 3,
                  "slow_pass_seconds": 120, "attempts": 3}


def bdd_e04_campaign_list():
    defaults = campaign.load().values
    points = {name: tuple(point.get(key) for key in ("input", "output", "context"))
              for name, point in defaults["points"].items()}
    assert points == DECIDED and SERIES_DECIDED.items() <= defaults["series"].items()
    plan = campaign.load(run.REHEARSAL)
    listed = campaign.series(plan)
    assert listed == campaign.series(campaign.load(run.REHEARSAL))
    assert len({json.dumps(item, sort_keys=True) for item in listed}) == len(listed)
    for name, entry in VALUES["engines"].items():
        for point in VALUES["points"]:
            backends = entry["backends"] if point == SERIES["anchor_point"] else [entry["best"]]  # of graphics here
            found = [item["backend"] for item in listed if (item["engine"], item["point"]) == (name, point)]
            assert found == backends, (name, point, found)
    firsts = [next(item["engine"] for item in listed if item["point"] == point) for point in VALUES["points"]]
    assert all(one != other for one, other in zip(firsts, firsts[1:]))


def bdd_e05_set_one_key():
    before = hashlib.sha256(campaign.DEFAULTS.read_bytes()).hexdigest()
    plain, changed = campaign.load(run.REHEARSAL), campaign.load(run.REHEARSAL, ["points.long.output=2"])
    moved = {item["point"] for item in campaign.series(plain)
             if campaign.fingerprint(item, plain, {}) != campaign.fingerprint(item, changed, {})}
    assert moved == {"long"}
    used = go(f"points.{ONE['point']}.output=2")[0][0]["settings"]
    assert used[f"points.{ONE['point']}.output"] == {"value": 2, "origin": "launch"}
    assert used[A + "best"]["origin"] == "file" and used["series.measures"]["origin"] == "default"
    assert before == hashlib.sha256(campaign.DEFAULTS.read_bytes()).hexdigest()


def bdd_e06_settings_refused():
    bad = ["nope.key=1", "series.measures=many", "series.attempts=0", "series.warmups=1",
           "series.warmups=2", "points.long.context=1"]
    faults = raises(campaign.Refused, campaign.load, run.REHEARSAL, bad).faults
    for name in ("nope.key", "series.measures", "series.attempts", "series.warmups",
                 "points.long.input", "points.long.context"):
        assert any(name in fault for fault in faults), (name, faults)
    out = pathlib.Path(tempfile.mkdtemp())
    with contextlib.redirect_stdout(io.StringIO()) as said:
        assert run.main(["--set", bad[0], "--out", str(out), "--rehearse"]) == 2
    assert "nope.key" in said.getvalue() and not list(out.iterdir())


def bdd_e19_resume_changed():
    browser = A + "browser=true"
    _, _, out = go(browser)
    changes = ({"sets": ["series.measures=4"]}, {"sets": ["models.modele-factice.sha256=other"]},
               {"sets": [A + "options.version=next"]}, {"version": "next browser"})
    for change in changes:
        made, _, _ = go(browser, *change.pop("sets", []), out=out, **change)
        assert statuses(made) == ["complete"], change
    assert go(browser, out=out)[0] == []
    marks = {record["fingerprint"] for record in table.load(out / "sessions")}
    assert len(marks) == len(changes) + 1
    text, seen = pathlib.Path(tempfile.mkdtemp()) / "public.txt", set()
    for letter in "ab":  # the same path and the same length, another content
        text.write_text(letter * POINT["input"])
        made, _, _ = go(f"prompt.text={text}", out=out)
        assert statuses(made) == ["complete"], letter
        seen.add((made[0]["fingerprint"], made[0]["prompt"]["sha256"]))
    assert len({mark for mark, _ in seen}) == len({prompt for _, prompt in seen}) == len("ab")
    replaced_files()


def replaced_files():
    """The files of the engine and of the model are part of a series, by their hash and by the
    version of their record; what the short trials said of other files is not used."""
    path, out, tries = test_provenance.record(), *(pathlib.Path(tempfile.mkdtemp()) for _ in range(2))
    launch = [f"provenance.record={path}", A + "options.proves=asked", A + "options.threads=1", "trial.threads=[2]"]

    def tried():
        trial.attempt(None, launch, "oneplus", tries, rehearse=True)
        threads.attempt(None, launch, "oneplus", tries, rehearse=True)

    def series():
        """What a relaunch in the same directory measures, and what its line says."""
        made, _, _ = go(*launch, out=out)
        return statuses(made), table.rows(table.load(out / "sessions"))

    tried()
    done, lines = series()
    assert done == ["complete"] and lines[-1]["threads_from"] == threads.TRIAL
    assert trial.UNCONFIRMED not in lines[-1]["version"]
    first = {place.name: place.read_bytes() for place in (out / "sessions").iterdir()}
    changes = (("models", "model.bin", "other weights", "r1"), ("engines", "engine.bin", "other program", "v1"),
               ("models", "model.bin", "other weights", "r2"), ("engines", "engine.bin", "other program", "v2"))
    for count, (kind, file, text, version) in enumerate(changes, start=2):
        assert series()[0] == [], "a series whose files did not change was measured again"
        test_provenance.replace(path, kind, file, text, version)
        done, lines = series()
        assert done == ["complete"], (kind, version, "the series of other files was taken for this one")
        assert len(lines) == len({line["fingerprint"] for line in lines}) == count
        # The verdict and the number of threads of the files of before are not those of these.
        assert trial.UNCONFIRMED in lines[-1]["version"] and lines[-1]["threads_from"] == threads.ENTRY
        assert len({(line["version"], line["model_version"], line["files_sha256"]) for line in lines}) == count
    now = {place.name: place.read_bytes() for place in (out / "sessions").iterdir()}
    assert first.items() <= now.items()  # the first session is still there, as it was written
    # The trials are made again for the new files, in the same directory too.
    tried()
    made, _, _ = go(*launch)
    line = table.row(made[0])
    assert line["threads_from"] == threads.TRIAL and trial.UNCONFIRMED not in line["version"]
    # The files of the first series again: its trials are in their sessions, nothing is run.
    ran = len(list((tries / "sessions").glob("*.json")))
    for kind, file, version in (("models", "model.bin", "r1"), ("engines", "engine.bin", "v1")):
        test_provenance.replace(path, kind, file, file, version)
    assert table.row(go(*launch)[0][0])["threads_from"] == threads.ENTRY
    tried()
    assert series()[0] == []  # the first session is the one of these files and of these trials
    assert len(list((tries / "sessions").glob("*.json"))) == ran
    line = table.row(go(*launch)[0][0])
    assert line["threads_from"] == threads.TRIAL and trial.UNCONFIRMED not in line["version"]


def bdd_e20_one_bench():
    one, other = (pathlib.Path(tempfile.mkdtemp()) for _ in range(2))
    _, phone, _ = go(out=one)
    with leftovers.held(one, "oneplus", phone):  # a bench in course on the device
        for out in (one, other):  # towards its directory, then towards another
            assert "already runs" in str(raises(engines.Unavailable, go, out=out))
        first = leftovers.lock_of("oneplus", phone)
        assert first.path.exists() and not (other / "sessions").exists()
    gone = subprocess.Popen(["true"])
    gone.wait()
    first.path.write_text(json.dumps({"pid": gone.pid, "started": "0"}))
    assert statuses(go(out=other)[0]) == ["complete"] and not first.path.exists()


def bdd_e25_engine_module():
    box = pathlib.Path(tempfile.mkdtemp())
    (box / "nouveau.py").write_text("from engines.factice import *\n")
    (box / "incomplet.py").write_text("from engines.factice import prepare, run\n")
    engines.__path__.append(str(box))
    assert statuses(go(A + "module=nouveau")[0]) == ["complete"]
    out = pathlib.Path(tempfile.mkdtemp())
    assert "lacks parse" in str(raises(engines.Unavailable, go, A + "module=incomplet", out=out))
    assert not list(out.iterdir())
