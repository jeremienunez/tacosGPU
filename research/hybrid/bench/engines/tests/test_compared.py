"""What a line may be compared with: the format of its cache, our line in the same format,
and a gain that needs a pair planned in advance, whose rounds ran the same two sides."""
import copy
import json
import math
import pathlib
import tempfile

import campaign
import compared
import engines
import pairs
import run
import table
from engines import conditions, factice, trial

from .support import ONE, PASS, VALUES, Cut, go, raises, statuses

THEIRS, OURS, DEVICE = ONE["engine"], "factice-b", "oneplus"
MODEL = VALUES["engines"][THEIRS]["models"][0]
GAIN, PAIR = VALUES["gain"], "ours-first"
FORMATS = (f'engines.{THEIRS}.kv.gpu=["f16"]', f'engines.{OURS}.kv.gpu=["f16","f32"]', f"engines.{OURS}.ours=true",
           f'engines.{OURS}.options.kv_arguments={{"f16":[],"f32":["--exact"]}}')
LATER = 1000  # seconds: another campaign starts later than the first one
WINDOW, FAR = 512, 9  # a context that a file fixes; how far one session may be from the others
ASKED_BY_THE_LEAF = {"sessions": 3, "gap": 0.02}  # B3, which also asks one worker for both sides
OTHER_BITS, SLOWER = 17, 0.1  # another size for a format; ours at a tenth of its rate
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
    # A format that the campaign does not describe, or that nothing asks of the engine: a page
    # receives no argument, so it cannot be asked for one this way.
    page = (*FORMATS, f"engines.{OURS}.browser=true")
    for wrong, name in (([f'engines.{THEIRS}.kv.gpu=["f12"]'], THEIRS), (page, OURS),
                        ([f'engines.{THEIRS}.kv.gpu=["f16","f32"]'], THEIRS)):
        assert f"engines.{name}" in str(raises(campaign.Refused, campaign.load, run.REHEARSAL, wrong)), wrong
    asked_of_the_engine()
    one_thing_apart()


def asked_of_the_engine():
    """Each format is asked of the engine by its own arguments, and a changed format is another series."""
    loaded = campaign.load(run.REHEARSAL, FORMATS)
    both = {item["kv"]: item for item in campaign.series(loaded)
            if (item["engine"], item["point"], item["backend"]) == (OURS, ONE["point"], "gpu")}
    given = {kv: engines.job(item, loaded.values)["options"].get("arguments", []) for kv, item in both.items()}
    assert given == {"f16": [], "f32": ["--exact"]}
    other = campaign.load(run.REHEARSAL, [*FORMATS, f"kv_formats.f16.bits={OTHER_BITS}"])
    changed = {kv for kv, item in both.items() if
               campaign.fingerprint(item, loaded, {}) != campaign.fingerprint(item, other, {})}
    assert changed == {"f16"}


def one_thing_apart():
    """Our line is named for the same device, model, class of processor and sizes, and complete."""
    made, _, _ = go(*FORMATS, only={"point": ONE["point"], "backend": "gpu"})
    theirs, mine = (next(record for record in made if (record["series"]["engine"], record["series"]["kv"])
                         == (name, "f16")) for name in (THEIRS, OURS))

    def named(change):
        other = copy.deepcopy(mine)
        change(other)
        return compared.designated([theirs, other])[theirs["session"]]
    assert named(lambda other: None) == mine["session"]
    for change in (lambda other: other["series"].update(device="pc"),
                   lambda other: other["series"].update(model="another"),
                   lambda other: other["series"].update(backend="cpu"),
                   lambda other: other.update(status="incomplete"),
                   lambda other: other["point"].update(input=other["point"]["input"] + 1)):
        assert named(change) == compared.NONE.format(kv="f16")
    alike = copy.deepcopy(theirs)  # a converted model stands for ours
    alike["series"]["model"] = "converted"
    alike["settings"]["models.converted.stands_for"] = {"value": MODEL, "origin": "file"}
    assert compared.designated([alike, mine])[alike["session"]] == mine["session"]
    # Refused before it had its sizes: our line at this point stays named.
    alike.update(status="refused", point=None)
    assert compared.designated([alike, mine])[alike["session"]] == mine["session"]
    # Two files that declare two contexts ask two prompts of one point: neither is a gap.
    wide = copy.deepcopy(mine)
    wide["point"]["input"] += 1
    wide["prompt"]["sha256"] = "another"
    assert not conditions.across([theirs, wide])
    wide["point"] = theirs["point"]
    assert conditions.across([theirs, wide])


def later():
    clock = factice.Clock()
    clock.sleep(LATER)
    return clock


def planned(*sets, seconds=PASS / 2, proved=(OURS, THEIRS), stated=(OURS, THEIRS), **changes):
    """A campaign whose pair holds our engine against the other, at the anchor point. The
    output of each engine of `proved` proves its backend, and of `stated` its format."""
    def side(engine):
        return {"engine": engine, "backend": "gpu", "model": MODEL, "kv": "f16"}
    plan = {"device": DEVICE, "point": ONE["point"], "leaf": "B3", "first": side(OURS), "second": side(THEIRS)}
    tree = json.loads(run.REHEARSAL.read_text())
    tree["pairs"] = {PAIR: {**plan, **changes}}
    proofs = [f"engines.{name}.options.proves=asked" for name in proved]
    for name in stated:
        proofs += [f"engines.{name}.options.kv_proof=answer cache (\\w+)", f"engines.{name}.options.answer=cache f16"]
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
    for silent, what in (({"proved": (OURS,)}, "backend"), ({"stated": (OURS,)}, "cache")):
        _, unsaid, _ = measured(**silent)
        said = verdict(unsaid)
        assert said.startswith(compared.INCONCLUSIVE) and what in said and THEIRS in said and OURS not in said, said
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
    what_adds_up()
    resumed_by_rounds()
    one_side_cannot_run()
    refused_plans()


def again(records, number=None, rate=1.0, **identity):
    """The same rounds, or one, measured in the next launch. Ours has another rate or version."""
    later = copy.deepcopy([record for record in records if number in (None, record["series"]["round"])])
    for record in later:
        record.update(launch=record["launch"] + 1, session="later-" + record["session"])
        if record["series"]["engine"] == OURS:
            record["median_rate"] *= rate
            record["identity"].update(identity)
    return later


def what_adds_up():
    """The rounds of a gain ran the same two sides, each round whole in one launch."""
    _, records, _ = measured()
    said, most = verdict(records), max(record["median_rate"] for record in records)
    # Another version of a side is another comparison, whole or cut after its first round.
    newer = again(records, rate=SLOWER, version="newer")
    told = compared.gains(records + newer)
    assert {told[record["session"]] for record in records} == {said}
    assert {told[record["session"]] for record in newer} == {verdict(newer)} != {said}
    first = again(records, number=1, rate=SLOWER, version="newer")
    told = compared.gains(records + first)
    assert {told[record["session"]] for record in records} == {said}
    assert all("1 paired" in told[record["session"]] for record in first)
    # Another setting, or other sizes for both sides, are another comparison too.
    for what in ("settings", "point"):
        other = again(records, rate=SLOWER)
        for record in other:
            record[what]["changed"] = {"value": 1}
        told = compared.gains(records + other)
        assert {told[record["session"]] for record in records} == {said}, what
    # A side that changed in the middle of a launch does not add up with what it became.
    moved = copy.deepcopy(records)
    for record in moved:
        record["identity"]["version"] = "newer" if record["series"]["round"] == GAIN["sessions"] else "older"
    assert f"{GAIN['sessions'] - 1} paired" not in verdict(moved) and "1 paired" in verdict(moved)
    # A round measured again: the last launch counts, and two halves are not a round.
    twice = compared.gains(records + again(records, number=1, rate=2))
    assert len(set(twice.values())) == 1 and said not in twice.values()
    halves = copy.deepcopy(records) + again(records, number=1)
    for record in halves:
        if record["series"]["round"] == 1 and (record["series"]["engine"] == THEIRS) == (record["launch"] == 1):
            record["status"] = "interrupted"
    assert f"{GAIN['sessions'] - 1} paired" in verdict(halves)
    # The first run after an install is a state of the device: the same side ran.
    fresh = copy.deepcopy(records)
    fresh[0]["identity"]["fresh_install"] = True
    assert verdict(fresh) == said
    # A side refused before its start says nothing of what it runs: the round is taken again.
    cut = copy.deepcopy(records)
    cut[-1].update(status="refused", identity={}, point=None)
    assert verdict(cut + again(records, number=GAIN["sessions"])) == said
    # Two sides of two sizes, a gap that touches zero, and the median rather than the mean.
    wide, level, far = (copy.deepcopy(records) for _ in range(3))
    for record in wide:
        record["point"]["input"] += record["series"]["engine"] == THEIRS
    assert "sizes" in verdict(wide)
    one = {record["series"]["engine"]: record for record in level if record["series"]["round"] == 1}
    one[OURS]["median_rate"] = one[THEIRS]["median_rate"]
    assert "sign" in verdict(level)
    next(record for record in far if record["median_rate"] == most)["median_rate"] *= FAR
    assert verdict(far).split(" against ")[0] == said.split(" against ")[0]


def one_side_cannot_run():
    """A side that cannot run refuses its round, with the reason on both lines. A side that
    does not end leaves the other unlaunched: half a round measures nothing."""
    gone = f"engines.{THEIRS}.options.fixed_context={WINDOW}"
    made, records, _ = measured(gone, point="charge-8k")
    assert made and set(statuses(made)) == {"refused"} and not any(record["passes"] for record in made)
    causes = {record["series"]["engine"]: record["cause"] for record in records}
    assert causes[THEIRS] != causes[OURS] and causes[THEIRS] in causes[OURS], causes
    made, _, _ = measured(f"engines.{OURS}.options.fault=error")
    ran = [(record["series"]["round"], record["series"]["engine"]) for record in made]
    assert (1, OURS) in ran and (1, THEIRS) not in ran and (2, THEIRS) in ran, ran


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
                           ({"leaf": "B2"}, "B3"),  # refuted: the leaf that took its place is named
                           ({"first": other}, "twice"), ({"point": "nowhere"}, "nowhere")):
        script, sets = planned(**changes)
        fault = str(raises(campaign.Refused, campaign.load, script["overlay"], sets))
        assert f"pairs.{PAIR}" in fault and named in fault, (named, fault)
    for name, value in LOOSER:  # a campaign may be stricter than the tree, never looser
        assert name in str(raises(campaign.Refused, campaign.load, run.REHEARSAL, [f"{name}={value}"]))
    name, value = STRICTER
    assert math.isclose(campaign.load(run.REHEARSAL, [f"{name}={value}"]).values["gain"]["gap"], value)
