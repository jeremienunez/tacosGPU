"""What the bench put on a device, entry by entry, listed in the provenance record:

    {"installed": {device: {name: {"files": {path there: its mark}, "ran": [path there, ...]}}}}

A mark is the line written beside a file there: its hash, its size, its date. `ran` holds the
marks of the runs of the series that use the entry. Only what this list names is taken away,
once the device shows it as the bench left it; then the folders left empty, never another.
"""
import json
import os
import pathlib
import posixpath
import shlex

from . import Unavailable, provenance

LISTS, MARK, RAN = "installed", ".proved", "ran-"
REMOVED = "removed"
CHANGED = "left: changed since its install, or outside the folder of the bench"
LEFT = "left: not listed by engines.install"
NO_LIST = ("no list of what was installed under this name, nothing is deleted. There: {there}. "
           "Launch engines.install without --remove: it checks these files and lists them")


def run_mark(item):
    """The name of the file that says a series ran since its install."""
    return f"{RAN}{item['engine']}-{item['backend']}-{item['model']}"


def seen(phone, remote):
    """(the mark beside a file of the device, its size and date there): empty when absent."""
    quoted = shlex.quote(remote)
    mark, _, state = phone.shell(f'echo "$(cat {quoted}{MARK} 2>/dev/null)|'
                                 f'$(stat -c "%s %Y" {quoted} 2>/dev/null)"').partition("|")
    return mark, state


def marked(phone, remote, digest):
    """The mark of `remote` when the device holds the file of this hash as the bench left it."""
    mark, state = seen(phone, remote)
    return mark if state and mark == f"{digest} {state}" else None


def listed(entry):
    """What the record lists for one entry on one device; None when it lists nothing."""
    record, device, name = entry["place"]
    return provenance.read(record).get(LISTS, {}).get(device, {}).get(name)


def write(entry, found):
    """Put the list of one entry in the record, which is replaced whole or not at all."""
    record, device, name = entry["place"]
    path = pathlib.Path(record).resolve()
    content = provenance.read(path)
    names = content.setdefault(LISTS, {}).setdefault(device, {})
    names.pop(name, None)
    if found["files"] or found["ran"]:
        names[name] = found
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(content, indent=1) + "\n")
    os.replace(temporary, path)


def add(entry, remote, mark):
    """List one file that the device holds, and the marks that the runs of its entry leave."""
    found = listed(entry) or {"files": {}, "ran": []}
    found["files"][remote] = mark
    found["ran"] = sorted({*found["ran"], *entry["ran"]})
    write(entry, found)


def inside(path, folder):
    return path.startswith(folder + "/") and posixpath.normpath(path) == path


def ours(phone, path, mark):
    """Whether a listed file is still the one that the bench left, or is gone."""
    now, state = seen(phone, path)
    if not state:
        return now in ("", mark)
    return now == mark == f"{mark.partition(' ')[0]} {state}"


def remove(phone, device, name, entry):
    """Take away what the record lists under `name`. Returns [(path, what was done)]: what is
    not as the bench left it stays there, and is told."""
    folder, found, done = f"{device['remote_dir']}/{name}", listed(entry), []
    there = f"find {shlex.quote(folder)} -type f 2>/dev/null || true"
    if found is None:
        raise Unavailable(NO_LIST.format(there=", ".join(phone.shell(there).splitlines()) or "nothing"))
    for path, mark in list(found["files"].items()):
        if inside(path, folder) and ours(phone, path, mark):
            phone.remove("file", path)
            phone.remove("file", path + MARK)
            del found["files"][path]
        done.append((path, CHANGED if path in found["files"] else REMOVED))
    for path in list(found["ran"]):  # the bench leaves these marks empty
        filled = phone.shell(f"[ -s {shlex.quote(path)} ] && echo filled || true")
        if inside(path, device["remote_dir"]) and not filled:
            phone.remove("file", path)
            found["ran"].remove(path)
    folders = {str(parent) for path, _ in done for parent in pathlib.PurePosixPath(path).parents
               if f"{parent}/".startswith(folder + "/")}
    for empty in sorted(folders, key=len, reverse=True):  # the deepest first; a full one stays
        phone.shell(f"rmdir {shlex.quote(empty)} 2>/dev/null || true")
    write(entry, found)
    kept = {file for path in found["files"] for file in (path, path + MARK)}
    return done + [(path, LEFT) for path in phone.shell(there).splitlines() if path not in kept]
