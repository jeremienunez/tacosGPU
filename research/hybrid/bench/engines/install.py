"""Put on the phone the proved files that a campaign's series need, or take them away.

    python3 -m engines.install --campaign FILE --device NAME [--only ENGINE] [--model NAME]
                               [--set name=value] [--remove]            (from bench/)

Only files of the provenance record are sent. Each one is hashed again on the phone and
compared with the record; the mark written beside it (hash, size, date) is what a series
checks before it starts. A file already there with its mark is not sent again. Nothing is
sent when the files do not fit in the free space: models are installed and removed one
after the other. --remove deletes what was installed for the selected series.
"""
import argparse
import pathlib
import shlex

from . import LinkLost, Unavailable, job as job_of, native, provenance

MODE, KIBI, AVAILABLE = "755", 1024, 3  # df -k: the fourth column is what is free
SENT, THERE, REMOVED = "sent", "already there", "removed"


def wanted(campaign, device, only=None, model=None):
    """{name in the record: proved entry} for the selected series of `device`."""
    import campaign as campaigns
    found = {}
    for item in campaigns.series(campaign):
        if item["device"] != device or only not in (None, item["engine"]) \
                or model not in (None, item["model"]):
            continue
        job = job_of(item, campaign.values)
        found.update(zip(native.names(job), provenance.admitted(job)))
    return found


def free_bytes(phone, directory):
    line = phone.shell(f"mkdir -p {shlex.quote(directory)} && df -k {shlex.quote(directory)}")
    return int(line.splitlines()[-1].split()[AVAILABLE]) * KIBI


def marked(phone, remote, digest):
    """Whether `remote` is on the phone with the mark of this hash."""
    quoted = shlex.quote(remote)
    answer = phone.shell(f'echo "$(cat {quoted}{native.MARK} 2>/dev/null)|'
                         f'$(stat -c "%s %Y" {quoted} 2>/dev/null)"')
    mark, _, state = answer.partition("|")
    return bool(state) and mark == f"{digest} {state}"


def install(phone, device, name, entry):
    """Send the files of one entry that are not there yet. Returns [(file, what was done)]."""
    plan = native.layout(entry, name, device["remote_dir"])
    todo = {label: pair for label, pair in plan.items()
            if not marked(phone, pair[1], provenance.sha256(pair[0]))}
    need, free = sum(local.stat().st_size for local, _ in todo.values()), None
    if todo:
        free = free_bytes(phone, device["remote_dir"])
    if todo and need > free:
        raise Unavailable(f"{name}: {need} bytes to send, {free} free on the device: remove "
                          "another model first (--remove)")
    done = [(pathlib.Path(remote).name, THERE) for label, (_, remote) in plan.items() if label not in todo]
    for local, remote in todo.values():
        quoted, digest = shlex.quote(remote), provenance.sha256(local)
        phone.shell(f"mkdir -p {shlex.quote(native.beside(remote)[0])} && rm -f {quoted}{native.MARK}")
        phone.push(local, remote)
        found = hashed(phone, remote).split()[:1]
        if found != [digest]:
            phone.remove("file", remote)
            raise Unavailable(f"{pathlib.Path(remote).name}: the copy on the device is not the file of the "
                              "provenance record")
        phone.shell(f'chmod {MODE} {quoted} && echo "{digest} $(stat -c "%s %Y" {quoted})" '
                    f"> {quoted}{native.MARK}")
        done.append((pathlib.Path(remote).name, SENT))
    return done


def hashed(phone, remote):
    """The hash of a file, computed on the phone. Large files take as long as a push."""
    original, phone.device = phone.device, dict(phone.device, command_seconds=phone.device["push_seconds"])
    try:
        return phone.shell(f"sha256sum {shlex.quote(remote)}")
    finally:
        phone.device = original


def remove(phone, device, name):
    """Delete what was installed under `name`, and the marks of its earlier runs."""
    root = device["remote_dir"]
    listed = phone.shell(f"ls -d {shlex.quote(root)}/{native.RAN}*{shlex.quote(name)}* 2>/dev/null || true")
    for path in [f"{root}/{name}", *listed.split()]:
        phone.remove("file", path)
    return [(name, REMOVED)]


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
    options = parser.parse_args(argv)
    try:
        campaign = campaigns.load(options.campaign, options.set)
        device = campaign.values["devices"][options.device]
        if device["kind"] != "phone":
            raise Unavailable("nothing to install: the files are used where they are on this device")
        entries = wanted(campaign, options.device, options.only, options.model)
        phone = devices.connect(device, devices.Clock(), thermal)
        for name, entry in entries.items():
            done = remove(phone, device, name) if options.remove else install(phone, device, name, entry)
            for file, what in done:
                print(name, file, what)
        print("free on the device:", free_bytes(phone, device["remote_dir"]), "bytes")
    except (campaigns.Refused, Unavailable, LinkLost, KeyError) as why:
        print(f"not done: {why}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
