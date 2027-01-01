"""The guards on the phone: thresholds, blind sensors, waits, lost link, memory."""
import json
import math
import pathlib
import subprocess
import tempfile
import time

import campaign
import table
import thermal
from engines import device

from .support import A, ALL, ONE, POLL, RULES, SERIES, VALUES, during, edge, go, raises, statuses

GUARD, IDLE = 1, 8  # seconds: the guard of the stand-in engine, and how long it would run
# The rule decided on 2026-12-30: the phone manages its temperature, the bench only waits.
# Since 2026-12-31 the phone alone says when: its thermal status, and no temperature of ours.
DECIDED = {"thermal.stop.thermal.at_least": 4, "thermal.stop.charge_pct.at_most": 2,
           "thermal.start.thermal.at_most": 0, "thermal.pass.thermal.at_most": 0}
HOT = {"skin_c": 60.0, "gpu_c": 95.0}  # what a phone under load may read
THRESHOLD = 36.5  # a start condition of an earlier campaign, which nothing may bring back


def bdd_e07_thresholds_kept():
    defaults = campaign.load()
    assert all(defaults.get(name) == value for name, value in DECIDED.items())
    conditions = {name for name in defaults.origins if name.startswith(("thermal.start.", "thermal.pass.", "thermal.stop."))}
    assert conditions == set(DECIDED)  # nothing else starts, holds or stops a series
    assert not [name for name in defaults.get("thermal.required") if name.endswith("_c")]
    assert RULES["start"] == RULES["pass"]  # a series starts as soon as a pass could
    hot = {**HOT, "thermal": RULES["rest_status"] + 1}
    made, _, _ = go(events=[during(ALL - 1, hot)])
    entry = made[0]["passes"][-1]
    assert statuses(made) == ["complete"] and made[0]["valid_measures"] == SERIES["measures"]
    assert entry["valid"] and entry["throttled"] and made[0]["throttled_passes"] == 1
    assert all(entry["peaks"][name] == value for name, value in hot.items())


def bdd_e08_each_stop():
    for name, condition in RULES["stop"].items():
        reached, allowed = edge(condition)
        start, end, changes = during(1, {name: reached})
        made, _, _ = go(events=[(start, end, changes)])
        hit = next(reading for reading in made[0]["sensors"] if reading[name] == reached)
        assert statuses(made) == ["interrupted", "complete"] and f"{name} at {reached}" in made[0]["cause"]
        assert hit["stamp"] == made[0]["sensors"][-1]["stamp"] == made[0]["passes"][-1]["ended"]  # at once
        assert made[1]["passes"][0]["began"] >= end  # nothing restarts while the stop holds
        assert statuses(go(events=[during(1, {name: allowed})])[0]) == ["complete"]


def bdd_e09_blind_sensor():
    name = RULES["required"][0]
    frozen = [(0, math.inf, {thermal.FROZEN: 0})]
    for silent in ({name: None}, {name: "?"}, {name: math.nan}):
        made, _, _ = go(rest=silent)
        assert statuses(made) == ["refused"] and not made[0]["passes"]
        assert made[0]["cause"] == "sensor unreadable: " + name
        made, _, _ = go("series.attempts=1", events=[during(1, silent)])
        assert statuses(made) == ["interrupted"] and made[0]["cause"] == "sensor unreadable: " + name
        assert not thermal.readable(made[0]["sensors"][-1][name])  # no temperature is invented
    made, _, _ = go("series.attempts=1", events=frozen)
    assert statuses(made) == ["interrupted"] and thermal.FROZEN in made[0]["cause"]


def bdd_e10_cooldown():
    (sensor, condition), = RULES["start"].items()
    assert sensor == "thermal"  # the status that the phone announces, and nothing else
    warm = {sensor: condition["at_most"] + 1}
    made, _, _ = go(events=[(0, POLL * 2, warm)])
    assert statuses(made) == ["complete"] and made[0]["passes"][0]["began"] == POLL * 2
    made, _, _ = go(events=[(0, RULES["wait_seconds"] + POLL, warm)], only={"point": ONE["point"]})
    assert statuses(made)[:2] == ["abandoned", "complete"] and not made[0]["passes"]
    assert sensor in made[0]["cause"] and made[0]["median_rate"] is None
    # No temperature holds a series back: hot, then without any reading of a temperature.
    for rest in (HOT, dict.fromkeys(HOT)):
        made, _, _ = go(rest=rest)
        assert statuses(made) == ["complete"] and made[0]["passes"][0]["began"] == 0, rest
    for group in ("start", "pass", "stop"):  # and no campaign can bring a threshold back
        name = f"thermal.{group}.skin_c.below"
        assert name in str(raises(campaign.Refused, campaign.load, None, [f"{name}={THRESHOLD}"]))


def bdd_e11_link_lost():
    with tempfile.TemporaryDirectory() as box:  # the guard line, run here by a plain shell
        beat = pathlib.Path(box, "beat")
        beat.touch()
        began = time.monotonic()
        subprocess.run(["sh", "-c", device.guarded(f"sleep {IDLE}", beat, GUARD)], check=False)
        assert time.monotonic() - began < IDLE / 2  # stopped by itself, long before its own end
    left = json.dumps([["process", 1], ["tunnel", "tcp:1"]])
    made, phone, out = go(A + "options.creates=" + left, events=[during(1, {"link": False})])
    assert statuses(made) == ["interrupted", "complete"] and "link lost" in made[0]["cause"]
    assert phone.removed[:2] == json.loads(left) and not (out / "created-oneplus.json").exists()


def bdd_e12_phone_state():
    browser = A + "browser=true"
    for name, (bad, cause) in thermal.DISTURBANCES.items():
        made, _, _ = go("series.attempts=1", browser, events=[during(ALL - 1, {name: bad})])
        entry = made[0]["passes"][-1]
        assert entry["verdict"] == "discarded" and entry["cause"] == cause and entry["decode_rate"]
        assert statuses(made) == ["incomplete"] and made[0]["median_rate"] is None
        assert statuses(go(browser, events=[during(0, {name: bad})])[0]) == ["complete"]  # a warm-up lost
        # An engine outside the browser does not need it in front, and keeps the other guards.
        made, _, _ = go("series.attempts=1", events=[during(ALL - 1, {name: bad})])
        assert statuses(made) == ["complete" if name == "foreground" else "incomplete"], name
    assert statuses(go(rest={"foreground": False})[0]) == ["complete"]


def bdd_e42_memory_freed():
    need = VALUES["models"]["modele-factice"]["need_bytes"]
    short = {"available_bytes": need - 2}  # the phone moves other apps away: this is no limit
    made, phone, out = go('devices.oneplus.keep_apps=["kept"]', rest=short, apps={"kept": 1, "other": 1})
    assert phone.closed == ["other"] and statuses(made) == ["complete"]
    told = need - 2, need - 1, need
    assert tuple(made[0]["memory"][name] for name in ("before_bytes", "after_bytes", "needed_bytes")) == told
    line, = table.rows(table.load(out / "sessions"))
    assert tuple(line[name] for name in ("memory_before", "memory_after", "memory_needed")) == told
