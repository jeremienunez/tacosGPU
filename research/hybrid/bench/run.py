"""Run the series of a campaign on one device. Each attempt is one session, recorded once."""
import argparse
import json
import pathlib

import attempts
import campaign as campaigns
import engines
import pairs
import prompts
import table
import thermal
from engines import device as devices
from engines import factice, leftovers, trial

RETRIED = ("incomplete", "interrupted")  # run again, up to series.attempts in one launch
REFUSED = (engines.Unavailable, engines.LinkLost)  # a series that cannot start here and now
OTHER_SIDE = "the other side of its pair is refused: {why}"
ONCE = ("fresh_install",)  # true once after an install: how a series is run, not which one it is
MARK_LENGTH = 12
REHEARSAL = pathlib.Path(__file__).parent / "engines" / "factice.json"


class Launch:
    """One launch of a campaign on one device. The campaign of a directory bears the time of
    its first launch: two rates compare inside it, never from one campaign to another."""

    def __init__(self, campaign, name, phone, clock, created, sessions):
        self.campaign, self.name, self.phone, self.clock = campaign, name, phone, clock
        self.created, self.sessions = created, sessions
        before = [record for record in table.load(sessions) if record.get("campaign")]
        self.launch = {"campaign": before[0]["campaign"] if before else clock.stamp(),
                       "launch": max((record["launch"] for record in before), default=0) + 1}

    def module(self, item):
        return engines.load(self.campaign.values["engines"][item["engine"]]["module"])

    def session(self, mark="pending"):
        """A session of this launch. Its file has the next number and the mark of its series."""
        number = len(list(self.sessions.glob("*.json"))) + 1
        path = self.sessions / f"{number:04d}-{mark[:MARK_LENGTH]}.json"
        return engines.Session(self.phone, self.clock, self.created, path)

    def prepared(self, item):
        """What a series runs, and its mark. Raises what REFUSED names; nothing is launched."""
        session = self.session()
        job, identity = attempts.ready(item, self.campaign, self.module(item), session)
        mark = campaigns.fingerprint(item, self.campaign, {field: value for field, value in identity.items()
                                                           if field not in ONCE})
        session.path = self.session(mark).path
        return session, job, identity, mark

    def done(self, marks):
        """The complete sessions of these series, when one launch holds them all."""
        launches = {}
        for old in table.load(self.sessions):
            if old["status"] == "complete" and old["fingerprint"] in marks:
                launches.setdefault(old.get("launch"), {})[old["fingerprint"]] = old
        held = [list(found.values()) for found in launches.values() if len(found) == len(marks)]
        return held[-1] if held else []

    def refuse(self, item, cause):
        """The line of a series that cannot run here, written once for the same reason."""
        mark = campaigns.fingerprint(item, self.campaign, {})
        for old in table.load(self.sessions):
            if (old["fingerprint"], old["status"], old["cause"]) == (mark, "refused", cause):
                return old
        return attempts.refused(mark, item, self.campaign, self.session(mark), self.launch, cause)

    def attempt(self, item):
        try:
            session, job, identity, mark = self.prepared(item)
        except REFUSED as why:
            return self.refuse(item, str(why))
        module = self.module(item)
        return attempts.attempt(mark, item, self.campaign, session, self.launch, module, job, identity)

    def measure(self, group, known):
        """Run the series of a group one after the other, unless they are done. The two sides
        of a round belong together: when one cannot run or does not end, the round is not. What
        an earlier series left on the device is removed first, or the whole launch stops."""
        self.created.clean(self.phone, self.name)
        marks, made = [], []
        for item in group:
            try:
                marks.append(self.prepared(item)[-1])
            except REFUSED as why:
                return [self.refuse(one, str(why) if one is item else OTHER_SIDE.format(why=why))
                        for one in group]
        past = self.done(marks)
        if past:
            return past if known else []
        for item in group:
            for _ in range(self.campaign.values["series"]["attempts"]):
                self.created.clean(self.phone, self.name)
                made.append(self.attempt(item))
                if made[-1]["status"] not in RETRIED:
                    break
            if made[-1]["status"] != "complete":
                break
        return made


def run(campaign, name, phone, clock, out, only=None, known=False):
    """Run every series of device `name` that has no complete session. Returns what was done,
    and with `known` the complete session of each series that was already done."""
    sessions, made = pathlib.Path(out) / "sessions", []
    todo = [item for item in campaigns.series(campaign) if item["device"] == name
            and all(item.get(key) == value for key, value in (only or {}).items())]
    for item in todo:  # an engine without its module refuses the launch, before any file
        engines.load(campaign.values["engines"][item["engine"]]["module"])
    prompts.public_text.cache_clear()  # a campaign reads its public text again
    with leftovers.held(out, name, phone) as created:
        sessions.mkdir(exist_ok=True)
        launch = Launch(campaign, name, phone, clock, created, sessions)
        for group in pairs.grouped(todo):
            made += launch.measure(group, known)
    return made


def rehearse(out, overlay=REHEARSAL, sets=(), name="oneplus", clock=None, rest=None, only=None,
             known=False, **script):
    """A whole campaign on the scripted phone with simulated time. Returns (sessions, phone)."""
    campaign = campaigns.load(overlay, sets)
    clock = clock or factice.Clock()
    phone = factice.Scripted(clock, {**factice.at_rest(campaign), **(rest or {})}, **script)
    return run(campaign, name, phone, clock, out, only, known), phone


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--campaign", type=pathlib.Path, help="campaign file laid over the defaults")
    parser.add_argument("--set", action="append", default=[], metavar="name=value")
    parser.add_argument("--device", default="oneplus")
    parser.add_argument("--out", type=pathlib.Path, help="directory of the sessions, outside Git")
    parser.add_argument("--rehearse", action="store_true", help="scripted phone, simulated time")
    options = parser.parse_args(argv)
    try:
        campaign = campaigns.load(options.campaign, options.set)
        device = campaign.values["devices"][options.device]
    except (campaigns.Refused, KeyError) as refusal:
        print(f"campaign refused: {refusal}")
        return 2
    items = [item for item in campaigns.series(campaign) if item["device"] == options.device]
    print(json.dumps(table.forecast(campaign, items)))
    if not options.out:  # without a directory, only show what would run
        print("\n".join(json.dumps(item) for item in items))
        return 0
    try:
        if options.rehearse:
            made, _ = rehearse(options.out, options.campaign, options.set, options.device)
        else:
            clock = devices.Clock()
            phone = devices.connect(device, clock, thermal)
            made = run(campaign, options.device, phone, clock, options.out)
    except engines.Unavailable as why:
        print(f"not started: {why}")
        return 1
    for record in made:
        print(record["status"], json.dumps(record["series"]), record.get("median_rate"),
              "backend", trial.observed(record), record["cause"])
    lines = table.rows(table.load(options.out / "sessions"), control=campaign.values["control"])
    table.write(lines, options.out / "table.csv")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
