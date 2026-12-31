"""Where each engine and model file comes from. The record lives outside Git, beside the
files it names; a campaign names it with provenance.record. A file that is not the one of
the record is refused before anything is launched, and the refusal names the file.

    {"engines": {name: {"version", "source", "publishers": [...],
                        "files": {label: {"path", "sha256"}}}},
     "models":  {name: {"version", "source", "publisher", "converted_by", "files": {...}}}}

A path is relative to the record. The campaign may state a version or a source too: the
record must then hold the same. The trials of the engines are kept beside it (trial.py);
what was put on a device is listed in the record itself, under "installed" (installed.py).
"""
import functools
import hashlib
import json
import pathlib

from . import Unavailable

PINNED = ("version", "source")  # the record gives them; a campaign may ask for a value
OF_A_MODEL = ("publisher", "converted_by")
KINDS = ("engine", "model")
PIECE_BYTES = 1048576
SEPARATOR = " · "
THIRD_PARTY = "model converted by a third party ({who})"


@functools.lru_cache(maxsize=None)
def digest(path, size, changed):
    """Hash of a file, read once for each state of the file."""
    found = hashlib.sha256()
    with open(path, "rb") as source:
        while piece := source.read(PIECE_BYTES):
            found.update(piece)
    return found.hexdigest()


def sha256(path):
    state = pathlib.Path(path).stat()
    return digest(str(path), state.st_size, state.st_mtime_ns)


def read(path):
    try:
        return json.loads(pathlib.Path(path).read_text())
    except (OSError, ValueError) as error:
        raise Unavailable(f"provenance record unreadable: {pathlib.Path(path).name} "
                          f"({type(error).__name__})") from error


def checked(record, kind, name, root, asked, fields=PINNED):
    """Entry `name` of the record, each of its files proved by its hash."""
    entry = record.get(kind, {}).get(name)
    if not isinstance(entry, dict):
        raise Unavailable(f"{name}: no entry under {kind} in the provenance record")
    listed = {label: item.get("path") or label for label, item in (entry.get("files") or {}).items()}
    about = f"{name} ({', '.join(listed.values()) or 'no file listed'})"
    for field in fields:
        if not entry.get(field):
            raise Unavailable(f"{about}: the provenance record gives no {field}")
        if field in PINNED and asked.get(field) not in (None, entry[field]):
            raise Unavailable(f"{about}: the campaign asks {field} {asked[field]}, "
                              f"the record holds {entry[field]}")
    if not listed:
        raise Unavailable(f"{about}: nothing to prove")
    files = {}
    for label, where in listed.items():
        path = pathlib.Path(root) / where
        if not entry["files"][label].get("sha256"):
            raise Unavailable(f"{where}: no hash in the provenance record")
        if not path.is_file():
            raise Unavailable(f"{where}: not on this machine")
        if sha256(path) != entry["files"][label]["sha256"]:
            raise Unavailable(f"{where}: not the file of the provenance record")
        files[label] = path
    return dict(entry, files=files)


def admitted(job):
    """The proved engine and model of a job. Raises Unavailable before any launch."""
    name = job["provenance"].get("record")
    if not name:
        raise Unavailable("provenance.record is not set: name the provenance record of the engines")
    record, root, options = read(name), pathlib.Path(name).parent, job["options"]
    engine = checked(record, "engines", options.get("provenance", job["series"]["engine"]), root,
                     options)
    model = checked(record, "models", job["series"]["model"], root, job["model"],
                    PINNED + OF_A_MODEL)
    return engine, model


def identity(job):
    """The files a job runs, by the version and the hash of each: other files under the same
    names are another series. Empty when the campaign names no record."""
    if not job["provenance"].get("record"):
        return {}
    return {kind: {"version": entry["version"],
                   "files": {name: sha256(path) for name, path in entry["files"].items()}}
            for kind, entry in zip(KINDS, admitted(job))}


def told(files):
    """What a line of the table says of these files: the version of the model, whose name does
    not hold it, and one fingerprint for all their hashes."""
    hashes = json.dumps([files[kind]["files"] for kind in KINDS if kind in files], sort_keys=True)
    return {"model_version": files.get("model", {}).get("version", ""),
            "files_sha256": hashlib.sha256(hashes.encode()).hexdigest() if files else ""}


def third_party(engine, model):
    """Who converted the model, when it is neither its publisher nor the engine's."""
    who = model["converted_by"]
    return None if who in (model["publisher"], *engine.get("publishers", [])) else who


def label(engine, model, note=""):
    """What the table shows as the version of a series: nothing is left unsaid."""
    who = third_party(engine, model)
    parts = [engine["version"], THIRD_PARTY.format(who=who) if who else "", note]
    return SEPARATOR.join(part for part in parts if part)
