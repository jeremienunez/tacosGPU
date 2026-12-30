"""How a series is run, reduced, summarised and resumed."""
import json
import math
import pathlib
import statistics
import tempfile

import run
import table
from engines import factice

from .support import A, ALL, ONE, PASS, POINT, POLL, RULES, SERIES, Cut, during, edge, go, raises, statuses

OWN = "every token / the whole time"


def bdd_e03_partial_series():
    name, condition = next(iter(RULES["stop"].items()))
    made, _, _ = go(events=[during(1, {name: edge(condition)[0]})])
    cut, whole = made
    assert cut["status"] == "interrupted" and cut["passes"] and cut["median_rate"] is None
    rates = [entry["decode_rate"] for entry in whole["passes"] if entry["role"] == "measure"]
    assert len(whole["passes"]) == ALL and whole["median_rate"] == statistics.median(rates)


def bdd_e13_series_duration():
    made, _, _ = go(f"{A}options.pass_seconds={SERIES['slow_pass_seconds'] + POLL}")
    done = [entry["role"] for entry in made[0]["passes"]]
    assert statuses(made) == ["complete"] and table.row(made[0])["reduced"] is True
    assert done == ["warmup"] * max(SERIES["reduced_warmups"], 1) + ["measure"] * SERIES["reduced_measures"]
    made, _, _ = go(f"{A}options.pass_seconds={SERIES['max_seconds']}")
    assert statuses(made) == ["abandoned"] and "max_seconds" in made[0]["cause"] and len(made[0]["passes"]) == 1


def bdd_e14_series_statistics():
    seconds = [PASS + index for index in range(ALL + 1)]
    seconds[-1] *= SERIES["outlier_ratio"] * 2
    made, _, _ = go(A + "options.fresh_install=true", A + "options.pass_seconds=" + json.dumps(seconds))
    first = factice.DEFAULTS["first_token_seconds"]
    rates = [(POINT["output"] - 1) / (lasted - first) for lasted in seconds[-SERIES["measures"]:]]
    middle = statistics.median(rates)
    assert [entry["role"] for entry in made[0]["passes"]] == run.roles(SERIES, True, False)
    assert made[0]["passes"][0]["role"] == run.FIRST and made[0]["measures"] == SERIES["measures"]
    assert math.isclose(made[0]["median_rate"], middle)
    assert math.isclose(made[0]["spread"], (max(rates) - min(rates)) / middle)
    assert len(made[0]["outliers"]) == 1 and math.isclose(made[0]["outliers"][0], min(rates))
    assert table.summarize(made[0]["passes"][:-1], SERIES["measures"], SERIES)["median_rate"] is None


def bdd_e15_rate_definition():
    first = factice.DEFAULTS["first_token_seconds"]
    made, _, _ = go()
    assert math.isclose(made[0]["median_rate"], (POINT["output"] - 1) / (PASS - first))
    assert made[0]["rate_definition"] == table.BENCH_DEFINITION
    own = go(A + "options.own_definition=" + OWN)[0][0]
    assert own["rate_definition"] == OWN == table.row(own)["rate_definition"]
    assert math.isclose(own["median_rate"], POINT["output"] / PASS)  # its own figure, under its name
    assert table.rate({"token_ms": [first]}) == (None, table.BENCH_DEFINITION)


def bdd_e16_wrong_workload():
    for fault in ("wrong_input", "wrong_output", "prompt_cache", "speculative"):
        made, _, _ = go("series.attempts=1", A + "options.fault=" + fault)
        assert statuses(made) == ["incomplete"] and made[0]["median_rate"] is None
        assert all(not entry["valid"] and entry["cause"] for entry in made[0]["passes"]), fault


def bdd_e17_unreadable_output():
    both = {"point": ONE["point"], "backend": "gpu"}  # the faulty engine, then a sound one
    for fault in ("empty", "cut", "error", "zero", "negative", "infinite"):
        made, _, out = go(A + "options.fault=" + fault, only=both)
        assert statuses(made) == ["unmeasured", "complete"] and made[0]["cause"], fault
        assert list((out / "sessions").glob(made[0]["session"] + ".pass*.txt")), fault
    made, _, _ = go(A + "options.context=1", only=both)  # the engine ran another context
    assert statuses(made) == ["unmeasured", "complete"] and "context 1" in made[0]["cause"]


def bdd_e18_resume():
    only = {"point": ONE["point"]}
    _, _, reference = go(only=only)
    out = pathlib.Path(tempfile.mkdtemp())
    for at in (PASS, ALL * PASS, PASS):  # in a pass, between two series, in a pass again
        raises(KeyboardInterrupt, run.rehearse, out, clock=Cut(at), only=only)
    (out / "sessions" / "half-written.tmp").write_text("{")
    made, _ = run.rehearse(out, only=only)
    records = table.load(out / "sessions")
    whole = [record for record in records if record["status"] == "complete"]
    assert statuses(records).count("started") == len(records) - len(whole) > 2
    assert len(made) == len(whole) - 1 and len({record["fingerprint"] for record in whole}) == len(whole)
    lines = [[{name: value for name, value in line.items() if name != "session"}
              for line in table.rows(table.load(place / "sessions")) if line["status"] == "complete"]
             for place in (out, reference)]
    assert lines[0] == lines[1]
