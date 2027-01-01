"""Explain each number that a file which serves a model holds in a named constant.

The command line and the web module read a model file. A number that they name is the identity
of an admitted file, a length of a format, or a word of a diagnostic. It is never a value that
the file declares, nor a capacity that the file lets count: the places of its directory, the
bytes of its longest token. Each constant that holds a number is listed here with its reason.
One that is not listed fails the check, and so does a line of the list that no file holds.
The files that check_literals.py exempts, each with its reason, are not read here either.
"""
from check_literals import CLOSE, DECLARED, EXEMPT, LINE_COMMENT, OPEN, ROOT, forbidden, watched_files

WATCHED = ("crates/tacosgpu-cli/src", "crates/tacosgpu-web/src")
LENGTH, DIGEST = "length of an admitted file: its identity", "SHA-256 of an admitted file: its identity"
WORDS = "a diagnostic that names SHA-256"
# "path from the repository root": {constant: what its number is}
ALLOWED = {
    "crates/tacosgpu-cli/src/admitted.rs": {
        "ADMITTED": "lengths and SHA-256 of the admitted files: their identity",
        "HEXADECIMAL": "base in which a SHA-256 is written",
    },
    "crates/tacosgpu-cli/src/budget.rs": {
        "DIRECTORY": "length of the directory of an admitted file: its identity",
        "PREFIX_SHA": "SHA-256 of that directory: its identity",
    },
    "crates/tacosgpu-cli/src/engine/mod.rs": {"HELPER_STACK": "bytes of the stack of a helper"},
    "crates/tacosgpu-cli/src/hybrid/open.rs": {"NOT_THE_FILE": WORDS},
    "crates/tacosgpu-cli/src/input.rs": {
        "ID_BYTES": "what a token ID written in decimal digits may take: ten, and two separators",
    },
    "crates/tacosgpu-cli/src/model.rs": {"SIZE": LENGTH, "DIGEST": DIGEST, "NOT_PINNED": WORDS},
    "crates/tacosgpu-web/src/device.rs": {
        "QUOTA": "first bit of the quota in the word of a request",
        "CHAT": "bit that tells a conversation in the same word",
    },
    "crates/tacosgpu-web/src/model.rs": {"MODEL_BYTES": LENGTH, "DIGEST": DIGEST},
}


def constants(source):
    """Each named constant of a Rust file: its name, its line and its whole declaration."""
    for declared in DECLARED[LINE_COMMENT].finditer(source):
        end, level = declared.end(), 0
        while level or source[end] != ";":
            level += (source[end] in OPEN) - (source[end] in CLOSE)
            end += 1
        line = source.count("\n", 0, declared.start()) + 1
        yield declared[0].split()[-1], line, " ".join(source[declared.start():end].split())


def check(root=ROOT, allowed=None):
    """Returns (number of files read, faults). A fault names the file, the line and the constant."""
    allowed = ALLOWED if allowed is None else allowed
    faults, held, count = [], set(), 0
    for path in watched_files(root, WATCHED):
        name = path.relative_to(root).as_posix()
        if name in EXEMPT:
            continue
        count += 1
        for constant, line, written in constants(path.read_text(encoding="utf-8")):
            if forbidden(written):
                held.add((name, constant))
                if constant not in allowed.get(name, {}):
                    faults.append(f"{name}:{line}: {written}")
    for name, listed in allowed.items():
        for constant, reason in listed.items():
            if not str(reason).strip():
                faults.append(f"listed without a reason: {name}: {constant}")
            if (name, constant) not in held:
                faults.append(f"listed, and written there no more: {name}: {constant}")
    return count, faults
