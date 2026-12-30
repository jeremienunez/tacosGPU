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
from engines import leftovers

from .support import A, ONE, POINT, SERIES, VALUES, go, raises, statuses


# The points and the series decided for the comparison, as (input, output, context).
DECIDED = {"court-128": (128, 128, 512), "court-256": (256, 128, 512), "court-384": (384, 128, 512),
           "long": (1024, 256, 2048), "tres-long": (3584, 256, 4096)}
SERIES_DECIDED = {"warmups": 3, "measures": 5, "reduced_warmups": 1, "reduced_measures": 3,
                  "slow_pass_seconds": 120, "attempts": 3}


def bdd_e04_campaign_list():
    defaults = campaign.load().values
    points = {name: tuple(point[key] for key in ("input", "output", "context"))
              for name, point in defaults["points"].items()}
    assert points == DECIDED and SERIES_DECIDED.items() <= defaults["series"].items()
    plan = campaign.load(run.REHEARSAL)
    listed = campaign.series(plan)
    assert listed == campaign.series(campaign.load(run.REHEARSAL))
    assert len({json.dumps(item, sort_keys=True) for item in listed}) == len(listed)
    for name, entry in VALUES["engines"].items():
        for point in VALUES["points"]:
            backends = entry["backends"] if point == SERIES["anchor_point"] else [entry["best"]]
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
