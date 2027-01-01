"""Where the engine files come from, and what a short trial proves about a backend."""
import csv
import json
import pathlib
import tempfile

import campaign
import table
from engines import Unavailable, provenance, trial

from . import test_browser, test_native, test_tacosgpu
from .support import ONE, VALUES, go, raises, statuses

ENGINE = ONE["engine"]
MODEL = VALUES["engines"][ENGINE]["models"][0]
ASKED, OTHER = VALUES["engines"][ENGINE]["backends"]
WEIGHTS, TEAM, SOMEONE = "publisher-of-the-weights", "team-of-the-engine", "someone-else"
OPTIONS = f"engines.{ENGINE}.options."


def record(**changes):
    """A provenance record and its two files in a new directory. `changes` name a
    value by its dotted path; None removes it."""
    root = pathlib.Path(tempfile.mkdtemp())
    files = {}
    for name in ("engine.bin", "model.bin"):
        (root / name).write_text(name)
        files[name] = {"path": name, "sha256": provenance.sha256(root / name)}
    content = {"engines": {name: {"version": "v1", "source": "https://example.org/engine",
                                  "publishers": [TEAM], "files": {"program": dict(files["engine.bin"])}}
                           for name in VALUES["engines"]},
               "models": {MODEL: {"version": "r1", "source": "https://example.org/model",
                                  "publisher": WEIGHTS, "converted_by": WEIGHTS,
                                  "files": {"weights": dict(files["model.bin"])}}}}
    for name, value in changes.items():
        campaign.assign(content, name, value)
    path = root / "provenance.json"
    path.write_text(json.dumps(content))
    return path


def replace(path, kind, file, text, version):
    """Another file under the same name, admitted: its hash and its version are in the record."""
    (path.parent / file).write_text(text)
    content = json.loads(path.read_text())
    for entry in content[kind].values():
        entry["version"] = version
        for item in entry["files"].values():
            item["sha256"] = provenance.sha256(path.parent / file)
    path.write_text(json.dumps(content))


def refused(path, *sets):
    """Run the series on the scripted phone; return its refusal after checking nothing ran."""
    made, _, out = go(f"provenance.record={path}", *sets)
    assert statuses(made) == ["refused"], made
    nothing_ran(out)
    return made[0]["cause"]


def nothing_ran(out):
    """A refusal before any launch: its line, without a pass, an output or an identity."""
    record, = table.load(out / "sessions")
    assert record["status"] == "refused" and not record["passes"] and not record["identity"], record
    assert not list((out / "sessions").glob("*.txt")), "an engine was launched"


def version(path, *sets):
    made, _, out = go(f"provenance.record={path}", *sets)
    assert statuses(made) == ["complete"], made
    return table.rows(table.load(out / "sessions"))[0]["version"]


def bdd_e29_provenance():
    entry, model = f"engines.{ENGINE}.", f"models.{MODEL}."
    for name, file in ((entry + "files.program.sha256", "engine.bin"),
                       (model + "files.weights.sha256", "model.bin")):
        assert file in refused(record(**{name: None}))  # a file without a hash
    for file in ("engine.bin", "model.bin"):  # a file replaced, then a file gone
        path = record()
        (path.parent / file).write_text("replaced")
        assert file in refused(path)
        (path.parent / file).unlink()
        assert file in refused(path)
    for name, file in ((entry, "engine.bin"), (model, "model.bin")):
        for field in provenance.PINNED:  # no version, no source: the entry and its file are named
            cause = refused(record(**{name + field: None}))
            assert field in cause and file in cause, cause
    for field in provenance.PINNED:  # the campaign asks for another version or source
        cause = refused(record(), OPTIONS + field + "=another")
        assert field in cause and "another" in cause and "engine.bin" in cause, cause
    assert "provenance" in refused(record().with_name("absent.json"))
    assert "provenance.record" in str(raises(Unavailable, provenance.admitted,
                                             {"provenance": {"record": ""}}))
    # Who converted the model is written on the line of the table.
    for by in (WEIGHTS, TEAM):  # converted by the publisher of the weights or of the engine
        plain = version(record(**{model + "converted_by": by}))
        assert plain.split(provenance.SEPARATOR)[0] == "v1" and "third party" not in plain
    marked = version(record(**{model + "converted_by": SOMEONE}))
    assert marked.startswith("v1") and SOMEONE in marked and "third party" in marked
    assert model.split(".")[1] in refused(record(**{model + "converted_by": None}))
    # The same proof follows the files onto the device.
    test_native.installed_files()


def tried(path, *sets):
    """The verdicts of a short trial on the scripted phone, by backend of the first engine."""
    trial.attempt(None, [f"provenance.record={path}", *sets], "oneplus", tempfile.mkdtemp(),
                  rehearse=True)
    found = json.loads(path.with_name(trial.FILE).read_text())
    return {key.split(trial.SEPARATOR)[2]: entry for key, entry in found.items()
            if key.startswith(ENGINE + trial.SEPARATOR)}


def each_pass(path):
    """After a trial that proved the backend, each pass is still held to its own output."""
    def series(*proofs):
        made, _, out = go(f"provenance.record={path}", OPTIONS + "proves=" + json.dumps(proofs))
        table.write(table.rows(table.load(out / "sessions")), out / "table.csv")
        with open(out / "table.csv", newline="") as written:
            line, = csv.DictReader(written)
        return made[0], line

    # Passes that prove nothing: measured, and never written under the backend asked.
    made, line = series("")
    assert made["status"] == "complete" and line["median_rate"]
    assert line["backend"] == trial.UNCONFIRMED, line["backend"]
    made, line = series(ASKED)  # one proof for every pass
    assert made["status"] == "complete" and line["backend"] == line["asked_backend"] == ASKED
    assert all(entry["backend"] == ASKED for entry in made["passes"])
    # A pass that fell on another backend: refused, and its backend is kept.
    made, line = series(ASKED, OTHER)
    assert made["status"] == "unmeasured" and "fallback refused" in made["cause"] and not line["median_rate"]
    assert [entry["backend"] for entry in made["passes"]] == [ASKED, OTHER]
    assert OTHER in line["backend"] and line["asked_backend"] == ASKED
    made, line = series(ASKED, "")  # the first pass proves it, the others do not
    assert made["status"] == "complete" and trial.UNCONFIRMED in line["backend"] != ASKED
    assert [entry["backend"] for entry in made["passes"]][:2] == [ASKED, trial.UNCONFIRMED]
    # A record from before the backend of a pass was kept proves nothing either.
    old = {**made, "passes": [{name: value for name, value in entry.items() if name != "backend"}
                              for entry in made["passes"]]}
    assert table.row(old)["backend"] == trial.UNCONFIRMED


def bdd_e30_real_backend():
    wanted = VALUES["trial"]["output"]
    # The output proves the backend that was asked: prepared, and that backend is written.
    proven = tried(record(), OPTIONS + "proves=asked")
    assert all(entry["status"] == trial.PREPARED and entry["backend"] == backend
               and entry["tokens"] == wanted for backend, entry in proven.items())
    assert set(proven) == {ASKED, OTHER}
    # Not the number of tokens asked: not prepared, whatever the backend says.
    short = tried(record(), OPTIONS + "proves=asked", OPTIONS + "fault=wrong_output")
    assert all(entry["status"] == trial.NOT_PREPARED and str(wanted) in entry["cause"]
               for entry in short.values())
    # The output proves one backend for both series: the other series fell back, it is refused.
    path = record()
    fallen = tried(path, OPTIONS + "proves=" + ASKED)
    assert fallen[ASKED]["status"] == trial.PREPARED and fallen[ASKED]["backend"] == ASKED
    assert fallen[OTHER]["status"] == trial.NOT_PREPARED and fallen[OTHER]["backend"] == ASKED
    assert "fallback" in fallen[OTHER]["cause"]
    # A campaign then refuses the series that is not prepared, before any launch.
    other = dict(ONE, backend=OTHER)
    made, _, out = go(f"provenance.record={path}", only=other)
    assert statuses(made) == ["refused"] and trial.NOT_PREPARED in made[0]["cause"]
    nothing_ran(out)
    # A fallback seen during a measured pass ends the series: its figures are not kept.
    made, _, _ = go(f"provenance.record={path}", OPTIONS + "proves=" + OTHER)
    assert statuses(made) == ["unmeasured"] and "fallback" in made[0]["cause"]
    # No proof in the output: prepared, and marked unconfirmed up to the table.
    silent = record()
    assert all(entry["status"] == trial.PREPARED and entry["backend"] == trial.UNCONFIRMED
               for entry in tried(silent).values())
    assert trial.UNCONFIRMED in version(silent)
    assert trial.UNCONFIRMED in version(record())  # never tried: nothing proves the backend
    assert trial.UNCONFIRMED not in version(path, OPTIONS + "proves=asked")
    each_pass(path)
    # One engine tried alone: only its verdicts are written, those of the others stay.
    alone, other = record(), sorted(set(VALUES["engines"]) - {ENGINE})[0]
    everyone = dict(trial.attempt(None, [f"provenance.record={alone}"], "oneplus", tempfile.mkdtemp(), rehearse=True))
    again = trial.attempt(None, [f"provenance.record={alone}", OPTIONS + "proves=asked"], "oneplus",
                          tempfile.mkdtemp(), rehearse=True, only=ENGINE)
    assert again and all(key.startswith(ENGINE + trial.SEPARATOR) for key in again)
    kept = json.loads(alone.with_name(trial.FILE).read_text())
    assert {key: kept[key] for key in everyone if key.startswith(other)} == {
        key: entry for key, entry in everyone.items() if key.startswith(other)} != {}
    assert all(kept[key]["backend"] != trial.UNCONFIRMED for key in again)
    # The real engines: their own outputs prove their backend, and a stopped pass stops.
    test_native.real_outputs()
    test_native.stopped_at_once()
    # Our engine enters by a module and its entries, as any other.
    test_tacosgpu.recorded_output()
    test_tacosgpu.one_pass()
    # An engine in the browser: the page proves its backend, and a stopped pass ends the browser.
    test_browser.backends_told()
    test_browser.measured_on_the_desk()
    test_browser.stopped_on_the_desk()
