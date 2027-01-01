#!/usr/bin/env python3
"""Refuse a crate that is not ours anywhere but in the program of the native graphics card.

The engine compiles offline, without any other crate. One program may have some: the one that
runs a plan on a graphics card without a browser. It stays outside the workspace, with its own
lock, and no crate of ours depends on it. Read: every manifest and every lock that Git knows.
"""
import pathlib
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
ALLOWED = "crates/tacosgpu-native"
TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


def tables(manifest):
    """Every table of dependencies: of the crate, of the workspace, and of each target."""
    for holder in (manifest, manifest.get("workspace", {}), *manifest.get("target", {}).values()):
        yield from (holder.get(name, {}) for name in TABLES)


def ours(written, folder, root):
    """Whether it is a folder of this repository, or what the workspace gives, read there."""
    if not isinstance(written, dict):
        return False
    if "path" not in written:
        return written.get("workspace") is True
    found = (folder / written["path"]).resolve()
    return found.is_relative_to(root.resolve()) and found != (root / ALLOWED).resolve()


def taken(path, root):
    """The names of what a manifest or a lock takes from elsewhere."""
    read = tomllib.loads(path.read_text(encoding="utf-8"))
    if path.name == "Cargo.lock":
        return [crate["name"] for crate in read.get("package", []) if "source" in crate]
    return [name for table in tables(read) for name, written in table.items()
            if not ours(written, path.parent, root)]


def known(root):
    """The manifests and the locks that Git knows, or that wait to be added."""
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard",
         "--", "*Cargo.toml", "*Cargo.lock"],
        cwd=root, check=True, capture_output=True, text=True).stdout.split("\0")
    return sorted({name for name in listed if name and (root / name).is_file()})


def faults(root, names):
    """What each of these files takes that it may not, in words."""
    held = [name for name in names if not name.startswith(ALLOWED + "/")]
    return [f"{name} depends on {crate}: only {ALLOWED} may depend on a crate from elsewhere, "
            "and nothing depends on it" for name in held for crate in taken(root / name, root)]


if __name__ == "__main__":
    NAMES = known(ROOT)
    if FOUND := faults(ROOT, NAMES):
        sys.exit("\n".join(FOUND))
    print(f"Dependencies: {len(NAMES)} manifests and locks, none takes a crate from elsewhere.")
