"""What a line may be compared with: the format of its cache, our line in the same format,
and a gain that needs a pair planned in advance."""
import copy
import json
import math
import pathlib
import tempfile

import campaign
import compared
import pairs
import run
import table
from engines import factice, trial

from .support import ONE, PASS, VALUES, Cut, go, raises, statuses

THEIRS, OURS, DEVICE = ONE["engine"], "factice-b", "oneplus"
MODEL = VALUES["engines"][THEIRS]["models"][0]
GAIN, PAIR = VALUES["gain"], "ours-first"
FORMATS = (f'engines.{THEIRS}.kv.gpu=["f16"]', f'engines.{OURS}.kv.gpu=["f16","f32"]', f"engines.{OURS}.ours=true",
           f'engines.{OURS}.options.kv_arguments={{"f16":[],"f32":["--exact"]}}')
LATER = 1000  # seconds: another campaign starts later than the first one
ASKED_BY_THE_LEAF = {"sessions": 3, "gap": 0.02}  # B3 of the tree of conjectures
STRICTER, LOOSER = ("gain.gap", 0.05), (("gain.sessions", 2), ("gain.gap", 0.01))


def lines_of(out):
    return table.rows(table.load(pathlib.Path(out) / "sessions"))


def bdd_e48_kv_format_on_the_line():
    points = (ONE["point"], "long")
    out = pathlib.Path(tempfile.mkdtemp())
    for point in points:
        made, _, _ = go(*FORMATS, out=out, only={"point": point, "backend": "gpu"})
        assert set(statuses(made)) == {"complete"}
        # A verdict or a number of threads kept for one format never answers for the other.
        assert len({trial.key(record["series"]) for record in made}) == len(made)
    lines = lines_of(out)
    asked = {(line["engine"], line["point"]): sorted(other["asked_kv"] for other in lines if
             (other["engine"], other["point"]) == (line["engine"], line["point"])) for line in lines}
    # Ours is measured in the format of the other engine everywhere, and in its own at the anchor.
    assert asked == {(THEIRS, points[0]): ["f16"], (THEIRS, points[1]): ["f16"],
                     (OURS, points[0]): ["f16", "f32"], (OURS, points[1]): ["f16"]}
    assert all(line["kv"] == "unconfirmed" for line in lines)  # no output said it
    for line in lines:  # facing an engine, our line in the same format at the same point
        same = [other["session"] for other in lines if other["engine"] == OURS and
                (other["point"], other["asked_kv"]) == (line["point"], line["asked_kv"])]
        assert line["ours"] == ("" if line["engine"] == OURS else same[0]), line
    # No line of ours in that format: it is said, and no other line is named.
    _, _, place = go(FORMATS[0], f'engines.{OURS}.kv.gpu=["f32"]', FORMATS[2], only={"point": points[0], "backend": "gpu"})
    told = {line["engine"]: line["ours"] for line in lines_of(place)}
    assert told == {THEIRS: compared.NONE.format(kv="f16"), OURS: ""}
    # A format that nobody states is written so, and is the same as no other.
    made, _, place = go(f"engines.{OURS}.ours=true", only={"point": points[0], "backend": "gpu"})
    assert {(line["asked_kv"], line["ours"]) for line in lines_of(place)} == {
        ("unstated", compared.NONE.format(kv="unstated")), ("unstated", "")}
    # The output proves the format: it is written. Another one than asked is not a measure.
    proof = (f"engines.{THEIRS}.options.kv_proof=answer cache (\\w+)", f"engines.{THEIRS}.options.answer=cache f16")
    made, _, place = go(*FORMATS, *proof)
    assert statuses(made) == ["complete"] and lines_of(place)[0]["kv"] == "f16"
    made, _, place = go(*FORMATS, proof[0], f"engines.{THEIRS}.options.answer=cache f32")
    assert statuses(made) == ["unmeasured"] and "f16" in made[0]["cause"] and "f32" in made[0]["cause"]
    assert lines_of(place)[0]["median_rate"] is None
    # Another campaign gathered with this one: its lines are told apart, and none is designated.
    _, _, other = go(FORMATS[1], FORMATS[2], FORMATS[3], out=tempfile.mkdtemp(),
                     only={"engine": OURS, "point": points[0]}, clock=later())
    _, _, alone = go(FORMATS[0], only=ONE)
    lines = table.rows(table.load(alone / "sessions") + table.load(other / "sessions"))
    assert len({line["campaign"] for line in lines}) == 2
    assert next(line for line in lines if line["engine"] == THEIRS)["ours"] == compared.NONE.format(kv="f16")
    # A format that the campaign does not describe, or that nothing asks of the engine.
    for wrong in (f'engines.{THEIRS}.kv.gpu=["f12"]', f'engines.{THEIRS}.kv.gpu=["f16","f32"]'):
        assert f"engines.{THEIRS}" in str(raises(campaign.Refused, campaign.load, run.REHEARSAL, [wrong])), wrong


def later():
    clock = factice.Clock()
    clock.sleep(LATER)
    return clock


def planned(*sets, seconds=PASS / 2, proved=(OURS, THEIRS), **changes):
    """A campaign whose pair holds our engine against the other, at the anchor point. The
    output of each engine of `proved` proves its backend."""
    def side(engine):
        return {"engine": engine, "backend": "gpu", "model": MODEL, "kv": "f16"}
    plan = {"device": DEVICE, "point": ONE["point"], "leaf": "B3", "first": side(OURS), "second": side(THEIRS)}
    tree = json.loads(run.REHEARSAL.read_text())
    tree["pairs"] = {PAIR: {**plan, **changes}}
    proofs = [f"engines.{name}.options.proves=asked" for name in proved]
    return {"overlay": tree, "only": {"pair": PAIR}}, [*FORMATS, *proofs, f"engines.{OURS}.options.pass_seconds={seconds}", *sets]


def measured(*sets, out=None, **changes):
    script, sets = planned(*sets, **changes)
    made, _, out = go(*sets, out=out, **script)
    return made, table.load(out / "sessions"), out


def verdict(records):
    """The one thing that every line of the pair says of the gain."""
    said, = {line["gain"] for line in table.rows(records) if line["pair"] == PAIR}
    return said


def bdd_e49_gain_needs_paired_sessions():
    least = GAIN["sessions"]
    assert all(GAIN[name] >= asked for name, asked in ASKED_BY_THE_LEAF.items())
    made, records, _ = measured()
    # What a pair holds is measured in the pair alone: the grid does not run it a second time.
    script, sets = planned()
    listed = campaign.series(campaign.load(script["overlay"], sets))
    held = [pairs.combination(item) for item in listed if item.get("pair")]
    assert len(held) == least * 2 and not any(item in held for item in listed if not item.get("pair"))
    # The plan unrolls round by round, and the side that starts changes at each round.
    order = [(record["series"]["round"], record["series"]["engine"]) for record in made]
    assert order == [(number, engine) for number in range(1, least + 1)
                     for engine in ((OURS, THEIRS) if number % 2 else (THEIRS, OURS))]
    first = factice.DEFAULTS["first_token_seconds"]
    gap = (PASS - first) / (PASS / 2 - first) - 1
    said = verdict(records)
    assert said.startswith(f"{OURS} {gap:+.1%} against {THEIRS}") and "leaf B3" in said and str(least) in said, said
    # Fewer sessions than the plan asks: one round alone, then a round whose second side is cut.
    once = [record for record in records if record["series"]["round"] == 1]
    for kept, count in ((once, 1), (records[:-1], least - 1)):
        said = verdict(kept)
        assert said.startswith(compared.INCONCLUSIVE) and f"{count} paired" in said and str(least) in said, said
    # The order never alternates.
    still = copy.deepcopy(records)
    for record in still:
        side = record["series"]["engine"] == THEIRS
        record["session"] = f"{record['series']['round'] * 2 + side:04d}"
    assert "order" in verdict(still)
    # A gap smaller than the plan asks, and a gap that changes sign.
    _, near, _ = measured(seconds=PASS * (1 - GAIN["gap"] / 4))
    assert verdict(near).startswith(compared.INCONCLUSIVE) and f"{GAIN['gap']:.1%}" in verdict(near)
    turned = copy.deepcopy(records)
    slow = next(record for record in turned if record["series"]["engine"] == OURS)
    slow["median_rate"] /= (1 + gap) * 2
    assert "sign" in verdict(turned)
    # Two definitions of the rate, or a backend that no output proves, do not compare either.
    _, apart, _ = measured(f"engines.{THEIRS}.options.own_definition=its own")
    assert "definition" in verdict(apart)
    _, silent, _ = measured(proved=(OURS,))
    assert "backend" in verdict(silent) and THEIRS in verdict(silent)
    # Two campaigns never add up their sessions.
    half = copy.deepcopy([record for record in records if record["series"]["round"] < least])
    other = copy.deepcopy([record for record in records if record["series"]["round"] == least])
    for record in other:
        record.update(campaign="another", session="other-" + record["session"])
    found = {line["gain"] for line in table.rows(half + other)}
    assert len(found) == 2 and all(said.startswith(compared.INCONCLUSIVE) for said in found)
    # A line outside a pair announces nothing, and says why.
    _, _, out = go()
    assert lines_of(out)[0]["gain"] == compared.ALONE
    resumed_by_rounds()
    refused_plans()


def resumed_by_rounds():
    """A round cut between its two sides is run again whole: both sides in one launch."""
    out = pathlib.Path(tempfile.mkdtemp())
    script, sets = planned()
    passes = VALUES["series"]["warmups"] + VALUES["series"]["measures"]
    raises(KeyboardInterrupt, run.rehearse, out, sets=sets, clock=Cut(passes * PASS / 2 + PASS), **script)
    made, records, _ = measured(out=out)
    assert len(made) == GAIN["sessions"] * 2 and not verdict(records).startswith(compared.INCONCLUSIVE)
    assert measured(out=out)[0] == []  # every round is whole: nothing is measured again


def refused_plans():
    """A pair that compares nothing is refused when the campaign is read."""
    other = {"engine": THEIRS, "backend": "gpu", "model": MODEL, "kv": "f16"}
    for changes, named in (({"second": {**other, "kv": "f32"}}, "not a format"),
                           ({"second": {**other, "engine": OURS, "kv": "f32"}}, "two formats"),
                           ({"second": {**other, "engine": "absent"}}, "absent"),
                           ({"second": {**other, "backend": "cpu"}, "point": "charge-8k"}, "charge-8k"),
                           ({"leaf": "Z99"}, "Z99"), ({"leaf": "B"}, "not a leaf"),  # B is a branch
                           ({"first": other}, "twice"), ({"point": "nowhere"}, "nowhere")):
        script, sets = planned(**changes)
        fault = str(raises(campaign.Refused, campaign.load, script["overlay"], sets))
        assert f"pairs.{PAIR}" in fault and named in fault, (named, fault)
    for name, value in LOOSER:  # a campaign may be stricter than the tree, never looser
        assert name in str(raises(campaign.Refused, campaign.load, run.REHEARSAL, [f"{name}={value}"]))
    name, value = STRICTER
    assert math.isclose(campaign.load(run.REHEARSAL, [f"{name}={value}"]).values["gain"]["gap"], value)
