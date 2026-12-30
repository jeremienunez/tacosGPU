"""Find a product file that imports the witness or another engine.

A mention in a comment or in a sentence is not an import: only the lines that bring code
in are read, in JavaScript, in Rust and in a Cargo manifest.
"""
import pathlib
import re

IMPORT = re.compile(r"""^\s*(?:import\b|export\b.*\bfrom\b|use\s|extern\s+crate\s|pub\s+use\s|mod\s)
                        |\brequire\s*\(|\bimport\s*\(|\bimportScripts\s*\(|new\s+URL\s*\(""", re.X)
MANIFEST = "Cargo.toml"
READ = {".mjs", ".js", ".cjs", ".ts", ".html", ".rs", ".toml"}


def lines_that_import(path, text):
    """The lines of a file that bring code in; every line of a manifest's dependencies."""
    if path.name == MANIFEST:
        return [line for line in text.splitlines() if "=" in line and not line.lstrip().startswith("#")]
    return [line for line in text.splitlines() if IMPORT.search(line)]


def imports(repository, settings):
    """(file, line) for each import of a forbidden name under the roots of the product."""
    found = []
    for root in settings["roots"]:
        for path in sorted((repository / root).rglob("*")):
            if not path.is_file() or path.suffix not in READ:
                continue
            if set(path.relative_to(repository).parts) & set(settings["skipped"]):
                continue
            for line in lines_that_import(path, path.read_text(errors="replace")):
                if any(name in line.lower() for name in settings["forbidden"]):
                    found.append((str(path.relative_to(repository)), line.strip()))
    return found


def unchanged(directory, listing, digest):
    """The files of a listing of hashes that are missing or changed."""
    faults = []
    for line in pathlib.Path(listing).read_text().splitlines():
        wanted, name = line.split()
        path = directory / name
        if not path.is_file():
            faults.append(f"{name} is missing")
        elif digest(path.read_bytes()) != wanted:
            faults.append(f"{name} is not the file of origin")
    return faults
