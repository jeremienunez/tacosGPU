"""The baseline measure: every gap of condition on its line, the threads chosen by a
recorded trial, and the setup of an engine held against the figure it publishes."""
import contextlib
import copy
import csv
import io
import json
import pathlib
import subprocess
import sys
import tempfile

import campaign
import prompts
import run
import table
import thermal
from engines import Unavailable, conditions, control, factice, threads, trial

from . import test_provenance
from .support import A, ONE, PASS, POINT, POLL, RULES, VALUES, go, raises, statuses

ENGINE, OTHER, DEVICE = ONE["engine"], "factice-b", "oneplus"
MODEL = VALUES["engines"][ENGINE]["models"][0]
SESSIONS = "sessions"
CHECK, TOLERANCE = VALUES["control"]["point"], VALUES["control"]["tolerance"]


def said(gap, asked, obtained):
    """A gap gives the value asked and the value obtained, in that order."""
    return str(asked) in gap and str(obtained) in gap.split("obtained")[1]


def bdd_e31_same_conditions():
    # A series that held its point: no gap, and exactly the conditions of the point.
    _, _, out = go()
    record, = table.load(out / SESSIONS)
    line, = table.rows([record])
    assert line["gaps"] == "" and conditions.gaps(record) == []
    asked = prompts.for_point(VALUES["prompt"], VALUES["models"][MODEL], POINT)
    assert (record["prompt"]["sha256"], record["prompt"]["gap"]) == (asked["sha256"], 0)
    assert all((entry["input_tokens"], entry["output_tokens"]) == (POINT["input"], POINT["output"])
               for entry in record["passes"])
    start = record["passes"][0]["start"]
    assert all(thermal.holds(start[name], rule) for name, rule in RULES["start"].items())
    assert json.loads(line["start"]) == start and json.loads(line["end"]) == record["passes"][-1]["end"]
    extra, value = "cpu_c", start["gpu_c"]  # a sensor that no rule reads, absent at rest
    assert extra not in start
    _, _, place = go(events=[(POLL, PASS, {extra: value})])  # a later reading of the first pass
    first = table.load(place / SESSIONS)[0]["passes"][0]
    assert (first["start"].get(extra), first["end"][extra]) == (None, value)  # its end, not its start
    _, _, place = go(events=[(PASS, PASS + POLL, {extra: value})])  # the first reading of the second pass
    assert [entry["start"].get(extra) for entry in table.load(place / SESSIONS)[0]["passes"][:2]] == [None, value]
    # What an engine declares that it cannot hold is a gap: asked, then obtained.
    other = POINT["context"] + 1
    for setting, obtained in (("fixed_context", other), ("dynamic_context", True),
                              ("own_prompt", "one token repeated by the tool")):
        _, _, place = go(f"{A}options.{setting}={json.dumps(obtained)}")
        gap, = conditions.gaps(table.load(place / SESSIONS)[0])
        asked = record["prompt"]["sha256"][:conditions.SHORT] if setting == "own_prompt" else POINT["context"]
        assert said(gap, asked, "no window" if obtained is True else obtained), gap
    assert conditions.gaps(table.load(go(f"{A}options.fixed_context={POINT['context']}")[2] / SESSIONS)[0]) == []
    # What a record shows that differs from its point: tokens, cut of the text, state at the start.
    for name in ("input", "output"):
        changed = copy.deepcopy(record)
        changed["passes"][-1][name + "_tokens"] += 1
        gap, = conditions.gaps(changed)
        assert said(gap, POINT[name], POINT[name] + 1), gap
    changed = copy.deepcopy(record)
    changed["prompt"].update(gap=1, tokens=POINT["input"] + 1)
    assert said(conditions.gaps(changed)[0], POINT["input"], POINT["input"] + 1)
    for name, rule in RULES["start"].items():
        (how, limit), = rule.items()
        changed = copy.deepcopy(record)
        changed["passes"][0]["start"][name] = limit + (how != "below")  # the first value refused
        gap, = conditions.gaps(changed)
        assert name in gap and said(gap, limit, changed["passes"][0]["start"][name]), gap
    changed = copy.deepcopy(record)
    del changed["passes"][0]["start"]  # a record from before the state was kept: said, not assumed
    assert "not recorded" in conditions.gaps(changed)[0]
    # Several engines at the same point: another prompt than the others' is written on its line.
    _, _, out = go(only={"point": ONE["point"], "backend": ONE["backend"]})
    records = table.load(out / SESSIONS)
    assert len(records) > 1 and all(line["gaps"] == "" for line in table.rows(records))
    records[-1]["prompt"]["sha256"] = "0" * len(asked := records[0]["prompt"]["sha256"])
    *same, apart = table.rows(records)
    assert all(line["gaps"] == "" for line in same) and said(apart["gaps"], asked[:conditions.SHORT], "0" * conditions.SHORT)


def bdd_e32_thread_trial():
    slow, kept, refused, tied = VALUES["trial"]["threads"]  # each number proposed, in order
    seconds = {slow: factice.DEFAULTS["pass_seconds"] * 2, kept: factice.DEFAULTS["pass_seconds"],
               tied: factice.DEFAULTS["pass_seconds"]}
    plain = factice.option, factice.prepare

    def option(job, name, index=0):
        """An engine whose passes last what its threads give."""
        count = job["options"].get("threads")
        return seconds[count] if name == "pass_seconds" and count in seconds else plain[0](job, name, index)

    def prepare(job, context):
        if job["options"].get("threads") == refused:
            raise Unavailable(f"{refused} threads: more than this engine takes")
        return plain[1](job, context)

    path, out = test_provenance.record(), tempfile.mkdtemp()
    launch = [f"provenance.record={path}", f"{A}options.threads={slow}"]
    factice.option, factice.prepare = option, prepare
    try:
        found = threads.attempt(None, launch, DEVICE, out, rehearse=True)
        stored = json.loads(path.with_name(threads.FILE).read_text())
        assert stored == found and all(key.startswith(ENGINE + trial.SEPARATOR) for key in found)  # the other engine has no threads to set
        for entry in found.values():
            trials = {one["threads"]: one for one in entry["trials"]}
            assert list(trials) == [slow, kept, refused, tied]  # each trial is recorded, in order
            assert trials[kept]["rate"] == trials[tied]["rate"] > trials[slow]["rate"]
            assert entry["kept"] == kept  # the fastest; on a tie, the smallest number
            assert trials[refused]["rate"] is None and str(refused) in trials[refused]["cause"]
            assert trials[tied]["status"] == "complete"  # the refusal did not stop the trial
            assert all((pathlib.Path(out) / SESSIONS / f"{one['session']}.json").is_file()
                       for count, one in trials.items() if count != refused)
        # A trial runs with the number it tries, whatever an earlier trial kept.
        second = pathlib.Path(tempfile.mkdtemp())
        again = threads.attempt(None, launch, DEVICE, second, rehearse=True)
        assert {key: entry["kept"] for key, entry in again.items()} == {key: kept for key in found}
        ran = [(json.loads((second / SESSIONS / f"{one['session']}.json").read_text())["identity"]["threads"],
                one["threads"]) for entry in again.values() for one in entry["trials"] if one["status"] == "complete"]
        assert ran and all(with_count == tried for with_count, tried in ran), ran
        # The number kept serves the whole series, and its line says where it comes from.
        made, _, place = go(*launch)
        assert statuses(made) == ["complete"]
        line, = table.rows(table.load(place / SESSIONS))
        assert (line["threads"], line["threads_from"]) == (kept, threads.TRIAL)
        resumed()
    finally:
        factice.option, factice.prepare = plain
    # Without a trial the entry's own number is used, and said so; no number, nothing to say.
    made, _, place = go(f"provenance.record={test_provenance.record()}", f"{A}options.threads={slow}")
    line, = table.rows(table.load(place / SESSIONS))
    assert (line["threads"], line["threads_from"]) == (slow, threads.ENTRY)
    assert table.rows(table.load(go()[2] / SESSIONS))[0]["threads"] == ""
    assert threads.choose([]) is None
    assert "provenance.record" in str(raises(Unavailable, threads.attempt, None, [], DEVICE, out, rehearse=True))


def resumed():
    """A trial launched again in its directory ranks every number that it recorded there under
    the same configuration. Here each number gives the same rate: the smallest must win."""
    path, out = test_provenance.record(), tempfile.mkdtemp()
    one, two, four, eight, refused = 1, 2, 4, 8, VALUES["trial"]["threads"][2]
    factice.option = lambda job, name, index=0: job["options"].get(name, factice.DEFAULTS[name])

    def tried(*counts, extra=(), kept=one):
        launch = [f"provenance.record={path}", f"{A}options.threads={two}",
                  f"trial.threads={json.dumps(counts)}", *extra]
        found = threads.attempt(None, launch, DEVICE, out, rehearse=True)
        assert found and json.loads(path.with_name(threads.FILE).read_text()) == found
        shown = {tuple(one["threads"] for one in entry["trials"]) for entry in found.values()}
        assert {entry["kept"] for entry in found.values()} == {kept}, found
        return shown.pop() if len(shown) == 1 else shown

    def sessions():
        return len(list((pathlib.Path(out) / SESSIONS).glob("*.json")))

    assert tried(one, two, four) == (one, two, four)
    ran = sessions()
    assert tried(one, two, four, eight) == (one, two, four, eight)
    assert sessions() * len((one, two, four)) == ran * len((one, two, four, eight))  # only the new number ran
    ran = sessions()
    path.with_name(threads.FILE).unlink()  # the choices are lost, their sessions are not
    assert tried(one, two, four, eight) == (one, two, four, eight) and sessions() == ran
    assert tried(eight) == (one, two, four, eight) and sessions() == ran  # another list of numbers
    # A launch whose every number is refused takes nothing away from the trials of before.
    assert tried(refused) == (one, two, four, eight, refused)
    # Another configuration, then other files: their numbers are ranked apart.
    assert tried(eight, extra=[f"trial.output={VALUES['trial']['output'] + 1}"], kept=eight) == (eight,)
    test_provenance.replace(path, "models", "model.bin", "other weights", "r2")
    assert tried(two, four, kept=two) == (two, four)
    # A session that did not end is no candidate.
    record = pathlib.Path(out) / SESSIONS / sorted(place.name for place in (pathlib.Path(out) / SESSIONS).glob("*.json"))[-1]
    cut = json.loads(record.read_text())
    record.write_text(json.dumps(dict(cut, status="interrupted")))
    assert cut["identity"]["threads"] == four
    trials = threads.attempt(None, [f"provenance.record={path}", f"{A}options.threads={two}", "trial.threads=[2]"],
                             DEVICE, out, rehearse=True)[trial.key(cut["series"])]["trials"]
    assert [one["threads"] for one in trials] == [two]


def bdd_e33_doubtful_setup():
    _, _, out = go(only={"backend": ONE["backend"]})  # both engines, every point
    records = table.load(out / SESSIONS)
    measured, = (record["median_rate"] for record in records
                 if (record["series"]["engine"], record["series"]["point"]) == (ENGINE, CHECK))

    def lines(rate=None, **changes):
        """The table when ENGINE publishes `rate`, read through the settings of a campaign."""
        figure = {"model": MODEL, "backend": ONE["backend"], "chip": "a close chip",
                  "source": "https://example.org/figures", "rate": rate, **changes}
        sets = [f"control.published.{ENGINE}.{DEVICE}.{name}={json.dumps(value)}"
                for name, value in figure.items()] if rate else []
        settings = campaign.load(run.REHEARSAL, sets).values["control"]
        found = {}
        for line in table.rows(records, control=settings):
            found.setdefault(line["engine"], set()).add(line["control"])
        return found

    held = lines(measured)
    assert len(held[ENGINE]) == 1 and next(iter(held[ENGINE])).startswith(control.HELD)
    near = lines(measured / (1 + TOLERANCE / 2))  # away from the figure, inside the tolerance
    assert next(iter(near[ENGINE])).startswith(control.HELD), near
    for far in (measured / (1 + TOLERANCE * 2), measured * (1 + TOLERANCE) * 2):
        found = lines(far)
        label, = found[ENGINE]  # every line of that engine on that device, the same label
        assert label.startswith(control.DOUBTFUL) and f"{far:{control.FIGURE}}" in label and f"{measured:{control.FIGURE}}" in label
        other, = found[OTHER]  # the other engine is not judged by this figure
        assert other.startswith(control.UNVERIFIED)
    # Without a comparable published figure, nothing is verified, and the line says why.
    for found in (lines(), lines(measured, model="another-model"), lines(measured, backend="cpu")):
        label, = found[ENGINE]
        assert label.startswith(control.UNVERIFIED), label
    only_anchor = [record for record in records if record["series"]["point"] != CHECK]
    settings = campaign.load(run.REHEARSAL, [f"control.published.{ENGINE}.{DEVICE}.{name}={json.dumps(value)}"
                                             for name, value in (("model", MODEL), ("backend", ONE["backend"]),
                                                                 ("chip", "a close chip"), ("source", "s"), ("rate", measured))]).values["control"]
    labels = {line["control"] for line in table.rows(only_anchor, control=settings) if line["engine"] == ENGINE}
    assert len(labels) == 1 and next(iter(labels)).startswith(control.UNVERIFIED) and CHECK in next(iter(labels))
    assert all(line["control"] == "" for line in table.rows(records))  # no control asked, nothing written
    refusal = raises(campaign.Refused, campaign.load, run.REHEARSAL, [f"control.published.{ENGINE}.{DEVICE}.rate=0"])
    assert "control.published" in str(refusal)
    launched_and_rebuilt(measured)


def launched_and_rebuilt(measured):
    """The table that a launch writes is the one rebuilt from its sessions, control included,
    whether the published figure is absent, in the campaign file or given at launch."""
    figure = {"model": MODEL, "backend": ONE["backend"], "chip": "a close chip", "source": "s", "rate": measured}
    plain = json.loads(run.REHEARSAL.read_text())
    published = {**plain, "control": {"published": {ENGINE: {DEVICE: figure}}}}
    at_launch = [word for name, value in figure.items()
                 for word in ("--set", f"control.published.{ENGINE}.{DEVICE}.{name}={json.dumps(value)}")]
    for tree, sets, label in ((plain, [], control.UNVERIFIED), (published, [], control.HELD),
                              (plain, at_launch, control.HELD)):
        out = pathlib.Path(tempfile.mkdtemp())
        (out / "campaign.json").write_text(json.dumps(tree))
        asked = ["--campaign", str(out / "campaign.json"), *sets]
        with contextlib.redirect_stdout(io.StringIO()):
            assert run.main([*asked, "--rehearse", "--out", str(out)]) == 0
        with open(out / "table.csv", newline="") as written:
            lines = list(csv.DictReader(written))
        assert lines and all(line["control"].startswith(label) for line in lines if line["engine"] == ENGINE), \
            {line["control"] for line in lines}
        assert all(line["control"].startswith(control.UNVERIFIED) for line in lines if line["engine"] == OTHER)
        subprocess.run([sys.executable, table.__file__, str(out / SESSIONS), str(out / "rebuilt.csv"), *asked], check=True)
        assert (out / "rebuilt.csv").read_bytes() == (out / "table.csv").read_bytes()
