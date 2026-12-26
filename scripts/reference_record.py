"""What the scripts that record the tokenizer of the reference runtime share.

A record is a small text file: comments, then lines of fields separated by tabs. A
script computes its lines again, then writes them or compares them with the file. No
script here imports the Rust code or reads its output.
"""
import hashlib
import json
import re
import sys

# No record of this folder comes near this length: a longer file is not a record.
LONGEST_RECORD = 1 << 20


def fnv1a64(data):
    """The fingerprint of some bytes: 64-bit FNV-1a, as the other records use it."""
    value = 0xCBF29CE484222325
    for byte in data:
        value = ((value ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return value


def stop(script, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    sys.exit(f"{script}: {message}")


def read_bytes(script, path, limit):
    """The bytes of a file of at most `limit` bytes: no more is read, plus one byte."""
    if not path.is_file():
        stop(script, f"{path}: no such file")
    with path.open("rb") as stream:
        content = stream.read(limit + 1)
    if len(content) > limit:
        stop(script, f"{path}: longer than {limit} bytes")
    return content


def read_pinned(script, path, length, sha256):
    """The bytes of a file that must have this length and this SHA-256."""
    content = read_bytes(script, path, length)
    if len(content) != length:
        stop(script, f"{path}: not {length} bytes")
    found = hashlib.sha256(content).hexdigest()
    if found != sha256:
        stop(script, f"{path}: SHA-256 {found}, not {sha256}")
    return content


def read_lines(script, path):
    """The lines of a record, comments left out. The file is read once."""
    try:
        text = read_bytes(script, path, LONGEST_RECORD).decode("utf-8")
    except UnicodeDecodeError:
        stop(script, f"{path}: not a text file")
    if not text.endswith("\n"):
        stop(script, f"{path}: the last line is not ended")
    return [line for line in text.split("\n")[:-1] if not line.startswith("#")]


def listed(script, path, key):
    """The entries that a JSON file lists under `key`, each with a name and a text."""
    try:
        entries = json.loads(read_bytes(script, path, LONGEST_RECORD).decode("utf-8"))[key]
    except (ValueError, KeyError, TypeError):
        stop(script, f"{path}: not a JSON file with `{key}`")
    if not isinstance(entries, list) or not entries:
        stop(script, f"{path}: `{key}` lists nothing")
    for entry in entries:
        if not (isinstance(entry, dict) and isinstance(entry.get("name"), str) and isinstance(entry.get("text"), str)):
            stop(script, f"{path}: an entry has no name or no text")
        if re.fullmatch(r"[a-z0-9-]+", entry["name"]) is None:
            stop(script, f"{path}: `{entry['name']}` is not a name")
    return entries


def difference(fresh, recorded):
    """What a record says otherwise than the lines found again, or None."""
    for place, (found, kept) in enumerate(zip(fresh, recorded), start=1):
        if found != kept:
            return f"line {place} differs:\n  found again: {found}\n  recorded:    {kept}"
    if len(fresh) != len(recorded):
        return f"{len(recorded)} lines, found again {len(fresh)}"
    return None


def settle(script, what, header, fresh, write, check, recorded):
    """Write the lines with their header, or hold them against the recorded ones.
    `recorded` was read before anything else: `check` is its path, for the message."""
    if write is not None:
        write.write_bytes(("\n".join(header + fresh) + "\n").encode("utf-8"))
        print(f"{what}: {len(fresh)} lines written.")
        return
    found = difference(fresh, recorded)
    if found is not None:
        stop(script, f"{check}: {found}")
    print(f"{what}: {len(fresh)} lines identical.")
