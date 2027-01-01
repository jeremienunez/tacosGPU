"""Run the series of a campaign on one device. Each attempt is one session, recorded once."""
import argparse
import json
import pathlib

import attempts
import campaign as campaigns
import engines
import prompts
import table
import thermal
from engines import device as devices
from engines import factice, leftovers, trial

RETRIED = ("incomplete", "interrupted")  # run again, up to series.attempts in one launch
ONCE = ("fresh_install",)  # true once after an install: how a series is run, not which one it is
MARK_LENGTH = 12
REHEARSAL = pathlib.Path(__file__).parent / "engines" / "factice.json"


def run(campaign, name, phone, clock, out, only=None, known=False):
    """Run every series of device `name` that has no complete session. Returns what was done,
    and with `known` the complete session of each series that was already done."""
    values, sessions = campaign.values, pathlib.Path(out) / "sessions"
    todo = [item for item in campaigns.series(campaign) if item["device"] == name
            and all(item[key] == value for key, value in (only or {}).items())]
    modules = {item["engine"]: engines.load(values["engines"][item["engine"]]["module"])
               for item in todo}
    made = []
    prompts.public_text.cache_clear()  # a campaign reads its public text again
    with leftovers.held(out, name, phone) as created:
        sessions.mkdir(exist_ok=True)
        for item in todo:
            for _ in range(values["series"]["attempts"]):
                created.clean(phone, name)
                session = engines.Session(phone, clock, created, sessions / "pending.json")
                try:
                    job, identity = attempts.ready(item, campaign, modules[item["engine"]], session)
                except (engines.Unavailable, engines.LinkLost) as why:
                    made.append({"series": item, "status": "refused", "cause": str(why)})
                    break
                mark = campaigns.fingerprint(item, campaign, {field: value for field, value
                                                              in identity.items() if field not in ONCE})
                past = [old for old in table.load(sessions)
                        if (old["fingerprint"], old["status"]) == (mark, "complete")]
                if past:
                    made += past[-1:] if known else []
                    break
                number = len(list(sessions.glob("*.json"))) + 1
                session.path = sessions / f"{number:04d}-{mark[:MARK_LENGTH]}.json"
                made.append(attempts.attempt(mark, item, campaign, session, modules[item["engine"]], job,
                                    identity))
                if made[-1]["status"] not in RETRIED:
                    break
    return made


def rehearse(out, overlay=REHEARSAL, sets=(), name="oneplus", clock=None, rest=None, only=None,
             known=False, **script):
    """A whole campaign on the scripted phone with simulated time. Returns (sessions, phone)."""
    campaign = campaigns.load(overlay, sets)
    clock = clock or factice.Clock()
    phone = factice.Scripted(clock, {**factice.at_rest(campaign, name), **(rest or {})}, **script)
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
