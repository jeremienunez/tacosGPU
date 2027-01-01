"""What is written and served: versions, corrections, prompts, privacy, cleanup."""
import json
import pathlib
import tempfile
import urllib.error
import urllib.request

import campaign
import engines
import figures
import prompts
import run
import table
import thermal
from engines import counted, device, factice, local

from . import test_browser
from .support import A, HERE, ONE, PASS, PHONE, POINT, VALUES, Cut, go, raises, statuses

ELSEWHERE, EVERYWHERE = "192.168.1.1", "0.0.0.0"  # another machine, and every interface


def bdd_e01_installed_version():
    used, factory = "Packages:\n versionName=new\n", "Hidden system packages:\n versionName=old\n"
    assert thermal.installed_version(used + factory) == thermal.installed_version(factory + used) == "new"
    assert thermal.installed_version("no version line") == thermal.UNKNOWN
    made, _, out = go(A + "browser=true", version=thermal.UNKNOWN)
    assert statuses(made) == ["refused"] and "version" in made[0]["cause"] and not made[0]["passes"]
    line, = table.rows(table.load(out / "sessions"))  # the refusal is on the line of the series
    assert (line["status"], line["cause"], line["median_rate"]) == ("refused", made[0]["cause"], None)


def bdd_e02_errata():
    made, _, out = go()
    raw = {path: path.read_bytes() for path in (out / "sessions").iterdir()}
    fix = {"session": made[0]["session"], "field": "version", "recorded": "factice", "value": "fixed"}
    first, second = (table.rows(table.load(out / "sessions"), [fix]) for _ in range(2))
    assert first == second and first[0]["version"] == "fixed"
    assert raw == {path: path.read_bytes() for path in (out / "sessions").iterdir()}
    absent = raises(ValueError, table.rows, table.load(out / "sessions"), [dict(fix, session="gone")])
    assert "gone" in str(absent)


def bdd_e21_prompts():
    text = (HERE / VALUES["prompt"]["text"]).read_text()
    for point in VALUES["points"].values():
        if point.get("whole_context"):  # its length is the one of a model file
            continue
        cut = prompts.prepare(text, point["input"], factice.encode)
        assert abs(cut["gap"]) <= 1 and cut["tokens"] - point["input"] == cut["gap"]
        assert text.startswith(cut["text"]) and cut["identifiers"] == factice.encode(cut["text"])
    odd = prompts.prepare(text, 3, lambda piece: factice.encode(piece) * 2)
    assert abs(odd["gap"]) == 1  # no prefix gives an odd count: the nearest one, and it says so
    made, _, _ = go(only={"point": ONE["point"], "backend": "gpu"})
    assert len(made) == 2 and made[0]["prompt"] == made[1]["prompt"]
    assert "never repeated" in prompts.TooShort.__doc__
    raises(prompts.TooShort, prompts.prepare, "short", len("short") + 1, factice.encode)
    # A tool that fills its prompt itself is given a number of tokens, however long the point:
    # no text is read for it, and every identifier is an ordinary one of every vocabulary.
    asked = {"input": counted.WRAP * 2 + 1}
    told = prompts.for_point({"text": "", "encoding": "utf-8"}, {"vocabulary": "counted"}, asked)
    assert (told["tokens"], told["gap"], told["text"]) == (asked["input"], 0, "")
    assert told["identifiers"][:3] == [0, 1, 2] and max(told["identifiers"]) == counted.WRAP - 1


def bdd_e22_nothing_private():
    home, answer, serial = "/home/someone/model.gguf", "ANSWER-TO-HIDE", "SERIAL-TO-HIDE"
    made, _, out = go("models.modele-factice.file=" + home, A + "options.answer=" + answer,
                      rest={"serial": serial})
    table.write(table.rows(table.load(out / "sessions")), out / "table.csv")
    written = (out / "table.csv").read_text()
    prompt = prompts.for_point(VALUES["prompt"], VALUES["models"]["modele-factice"], POINT)
    assert serial in json.dumps(made[0]["sensors"]) and answer in next(out.rglob("*.txt")).read_text()
    assert not any(private in written for private in (home, "/home/", answer, serial, prompt["text"]))
    assert prompt["sha256"] in written and figures.public(answer) in written


def bdd_e23_cleanup():
    left = [["file", PHONE["remote_dir"] + "/model"], ["process", 1], ["tunnel", "tcp:1"]]
    creates = A + "options.creates=" + json.dumps(left)
    endings = ({}, {"sets": [A + "options.fault=empty"]}, {"clock": Cut(PASS)})
    for ending in endings:  # finished, failed, stopped at the keyboard
        out = pathlib.Path(tempfile.mkdtemp())
        phone = factice.Scripted(ending.get("clock") or factice.Clock(), factice.at_rest(campaign.load(run.REHEARSAL)))
        try:
            run.run(campaign.load(run.REHEARSAL, [creates, *ending.get("sets", [])]), "oneplus",
                    phone, phone.clock, out, ONE)
        except KeyboardInterrupt:
            pass
        assert sorted(phone.removed) == left and not phone.closed and not (out / "created-oneplus.json").exists()
    stuck = raises(engines.Unavailable, go, creates, out=out, stuck=["tcp:1"])
    assert "cleanup failed" in str(stuck) and "tcp:1" in str(stuck)
    assert "cleanup still to do" in str(raises(engines.Unavailable, go, out=out, stuck=["tcp:1"]))
    assert statuses(go(out=out)[0]) == ["complete"] and not (out / "created-oneplus.json").exists()
    outside = device.Adb.__new__(device.Adb)
    outside.device = PHONE
    raises(ValueError, outside.remove, "file", "/sdcard/DCIM/photo.jpg")
    # A page shown in the browser of the phone: its tab and its tunnel go with the series.
    test_browser.given_back_by_the_phone()
    test_browser.tabs_closed_by_their_address()


def bdd_e24_local_only():
    files = {"page.html": HERE / "page.html"}
    with local.Local(files, VALUES["server"]) as served:
        assert urllib.request.urlopen(served.url + "page.html").read() == files["page.html"].read_bytes()
        for wrong in (served.url.replace(served.secret, "guess") + "page.html", served.url + "run.py"):
            assert raises(urllib.error.HTTPError, urllib.request.urlopen, wrong).code == local.NOT_FOUND
        assert local.allowed(ELSEWHERE, f"/{served.secret}/page.html", served.secret, files) is None
        assert served.server.server_address[0] == VALUES["server"]["host"]
    assert "server.host" in str(raises(campaign.Refused, campaign.load, None, ["server.host=" + EVERYWHERE]))
    absent = raises(engines.Unavailable, local.Local, {"model": HERE / "absent.gguf"}, VALUES["server"])
    assert "model" in str(absent)
