"""Put on the phone the proved files that a campaign's series need, or take them away.

    python3 -m engines.install --campaign FILE --device NAME [--only ENGINE] [--model NAME]
                               [--set name=value] [--remove]            (from bench/)

Only files of the provenance record are sent. Each one is hashed again on the phone and
compared with the record; the mark written beside it (hash, size, date) is what a series
checks before it starts. A file already there with its mark is not sent again. Nothing is
sent when the files do not fit in the free space: models are installed and removed one
after the other. Each path and its mark are listed in the record: --remove deletes for the
selected series what that list names, and refuses an entry that has none (installed.py).
"""
import argparse
import collections
import pathlib
import shlex

from . import LinkLost, Unavailable, installed, job as job_of, native, provenance
from .installed import MARK, marked, remove

MODE, KIBI, AVAILABLE = "755", 1024, 3  # df -k: the fourth column is what is free
SENT, THERE = "sent", "already there"


def wanted(campaign, device, only=None, model=None):
    """{name in the record: proved entry} for the selected series of `device`. Each entry says
    where its list is, and which marks the runs of every series that uses it leave there."""
    import campaign as campaigns
    found, ran, root = {}, collections.defaultdict(set), campaign.values["devices"][device]["remote_dir"]
    for item in campaigns.series(campaign):
        if item["device"] != device:
            continue
        job = job_of(item, campaign.values)
        for name in native.names(job):
            ran[name].add(f"{root}/{installed.run_mark(item)}")
        if only in (None, item["engine"]) and model in (None, item["model"]):
            found.update(zip(native.names(job), provenance.admitted(job)))
    record = campaign.values["provenance"]["record"]
    return {name: dict(entry, place=(record, device, name), ran=ran[name]) for name, entry in found.items()}


def free_bytes(phone, directory):
    line = phone.shell(f"mkdir -p {shlex.quote(directory)} && df -k {shlex.quote(directory)}")
    return int(line.splitlines()[-1].split()[AVAILABLE]) * KIBI


def install(phone, device, name, entry):
    """Send the files of one entry that are not there yet, and list each one in the record
    once it is proved there. Returns [(file, what was done)]."""
    plan = native.layout(entry, name, device["remote_dir"])
    marks = {label: marked(phone, remote, provenance.sha256(local)) for label, (local, remote) in plan.items()}
    todo = {label: pair for label, pair in plan.items() if not marks[label]}
    for label, mark in marks.items():
        if mark:
            installed.add(entry, plan[label][1], mark)
    need, free = sum(local.stat().st_size for local, _ in todo.values()), None
    if todo:
        free = free_bytes(phone, device["remote_dir"])
    if todo and need > free:
        raise Unavailable(f"{name}: {need} bytes to send, {free} free on the device: remove "
                          "another model first (--remove)")
    done = [(pathlib.Path(remote).name, THERE) for label, (_, remote) in plan.items() if label not in todo]
    for local, remote in todo.values():
        quoted, digest = shlex.quote(remote), provenance.sha256(local)
        phone.shell(f"mkdir -p {shlex.quote(native.beside(remote)[0])} && rm -f {quoted}{MARK}")
        phone.push(local, remote)
        found = hashed(phone, remote).split()[:1]
        if found != [digest]:
            phone.remove("file", remote)
            raise Unavailable(f"{pathlib.Path(remote).name}: the copy on the device is not the file of the "
                              "provenance record")
        phone.shell(f'chmod {MODE} {quoted} && echo "{digest} $(stat -c "%s %Y" {quoted})" '
                    f"> {quoted}{MARK}")
        installed.add(entry, remote, installed.seen(phone, remote)[0])
        done.append((pathlib.Path(remote).name, SENT))
    return done


def hashed(phone, remote):
    """The hash of a file, computed on the phone. Large files take as long as a push."""
    original, phone.device = phone.device, dict(phone.device, command_seconds=phone.device["push_seconds"])
    try:
        return phone.shell(f"sha256sum {shlex.quote(remote)}")
    finally:
        phone.device = original


def main(argv=None):
    import campaign as campaigns
    import thermal
    from . import device as devices
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--campaign", type=pathlib.Path, required=True)
    parser.add_argument("--set", action="append", default=[], metavar="name=value")
    parser.add_argument("--device", default="oneplus")
    parser.add_argument("--only", metavar="ENGINE", help="one engine entry of the campaign")
    parser.add_argument("--model", help="one model of the campaign")
    parser.add_argument("--remove", action="store_true")
    options, code = parser.parse_args(argv), 0
    try:
        campaign = campaigns.load(options.campaign, options.set)
        device = campaign.values["devices"][options.device]
        if device["kind"] != "phone":
            raise Unavailable("nothing to install: the files are used where they are on this device")
        entries = wanted(campaign, options.device, options.only, options.model)
        phone = devices.connect(device, devices.Clock(), thermal)
        for name, entry in entries.items():
            try:
                done = (remove if options.remove else install)(phone, device, name, entry)
            except Unavailable as why:
                if not options.remove:
                    raise
                print(name, f"not removed: {why}")
                done, code = [], 1
            for file, what in done:
                print(name, file, what)
        print("free on the device:", free_bytes(phone, device["remote_dir"]), "bytes")
    except (campaigns.Refused, Unavailable, LinkLost, KeyError) as why:
        print(f"not done: {why}")
        return 1
    return code


if __name__ == "__main__":
    raise SystemExit(main())
