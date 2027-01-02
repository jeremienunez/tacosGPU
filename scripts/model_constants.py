"""Explain each number that a file which serves a model holds in a named constant.

The command line and the web module read a model file. A number that they name is the identity
of an admitted file, a length of a format, or a word of a diagnostic. It is never a value that
the file declares, nor a capacity that the file lets count: the places of its directory, the
bytes of its longest token. The crate that plans a graphics card, and its shaders, name how a
kernel is written and the lengths of a format: a size of a model reaches a shader by an
`override` constant, which holds no number. Each constant that holds one is listed here with its reason.
One that is not listed fails the check, and so does a line of the list that no file holds.
The files that check_literals.py exempts, each with its reason, are not read here either.
"""
from check_literals import CLOSE, DECLARED, EXEMPT, LINE_COMMENT, OPEN, ROOT, forbidden, watched_files

WATCHED = ("crates/tacosgpu-cli/src", "crates/tacosgpu-web/src", "crates/tacosgpu-gpu/src",
           "crates/tacosgpu-gpu/kernels", "crates/tacosgpu-native/src")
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
    "crates/tacosgpu-web/src/card/host.rs": {"REASON": "bytes of a driver's message that are kept"},
    "crates/tacosgpu-web/src/file/admitted.rs": {
        "DENSE": "length and SHA-256 of an admitted file: its identity",
        "HYBRID": "lengths and SHA-256 of the admitted hybrid files: their identity",
    },
    "crates/tacosgpu-web/src/file/arrival.rs": {"PIECE": "bytes of the file that are read at a time"},
}
LANES, TEST = {"LANES": "lanes of a group, as its shader has them"}, "a size that a test makes up"
BLOCK, SCALED = "values of a block of the format", "values that share a scale"
BITS, FAR = "bits of a 32-bit float", {"FARTHEST": "past this exponent a 32-bit float is infinite"}
COMPARED, LISTED = "scores that one group compares", "how many the list holds"
ROWS, STEP, SIGNS = "rows of a packed block", "highest step of 8 bits", "values of a word of signs"
TOGETHER = "places that a shader lays together"
CLOSING, WIDE = "tokens of a page of the cache, which close together", "bits of a word"
SUMMED, LINES = "vectors in which a group adds its sums", "values of two lines of the longest head"
PAGED, LARGEST = {**LANES, "PAGE": CLOSING}, "largest number of 16 bits: above it is infinite"
# The same, from the folder of the crate that plans a graphics card.
CARD = {
    "src/card/offer.rs": {"STANDARD": "what every card offers at least, by the WebGPU standard"},
    "src/dense/arena.rs": {"PAGE": "bytes of a page: the arena takes whole ones"},
    "src/kernel/activations.rs": {**LANES, "GROUP": SCALED, "PACKED": "words of a packed block"},
    "src/kernel/attention.rs": LANES,
    "src/kernel/batch/tests.rs": dict.fromkeys(
        ("BATCH", "WIDTH", "HIDDEN", "STATE", "MOST", "ROWS", "UNEVEN", "THIRDS"), TEST
    ),
    "src/kernel/binary/activations.rs": {**LANES, "GROUP": SCALED},
    "src/kernel/binary/embedding.rs": LANES,
    "src/kernel/binary/product.rs": {
        **LANES, "AXIS": "groups along one axis, before lines", "LINE": "groups of a line",
    },
    "src/kernel/binary/table.rs": {
        "BLOCK": BLOCK, "SIGNS": "bytes of the signs of a block",
        "READ": "bytes that a shader reads at once",
    },
    "src/kernel/choice.rs": {**LANES, "TOGETHER": COMPARED},
    "src/kernel/convolution.rs": LANES,
    "src/kernel/embedding.rs": LANES,
    "src/kernel/gate.rs": LANES,
    "src/kernel/norm.rs": LANES,
    "src/kernel/paged/mod.rs": {**PAGED, "WORD_BITS": WIDE, "SHARED": SUMMED, "HELD": LINES},
    "src/kernel/paged/pages.rs": {
        "WHOLE": "a head has a multiple of so many values", "LONGEST": "the most values of a head",
    },
    "src/kernel/product.rs": {**LANES, "SHARING": "lanes of a row"},
    "src/kernel/rates.rs": LANES,
    "src/kernel/rotation.rs": LANES,
    "src/kernel/striped/attention.rs": LANES,
    "src/kernel/striped/mod.rs": {"STRIPE": TOGETHER},
    "src/kernel/striped/positions.rs": LANES,
    "src/kernel/table.rs": {"BLOCK": BLOCK, "SIGNS": "bytes of the signs of a block"},
    "src/kernel/lengths.rs": {"PLANES": "rows of a packed block where the tables are binary"},
    "src/kernel/tests.rs": dict.fromkeys(("UNEVEN", "THIRDS", "WHOLE", "LONG", "LENGTHS"), TEST),
    "src/plan/setting.rs": {"ALL": LISTED, "EVERYTHING": LISTED},
    "src/plan/tests.rs": dict.fromkeys(("WIDTHS", "KERNELS", "PAST", "VALUES"), TEST),
    "src/run/angles.rs": {"TOGETHER": "places whose angles are written at once"},
    "src/run/loading.rs": {
        "AT_ONCE": "units that are laid at a time",
        "IN_FLIGHT": "bytes that are left to the driver before the card is waited for",
    },
    "src/weights/ternary.rs": {"BYTES": "values of a byte", "GROUPS": "bytes of a block, and their digits"},
    "kernels/activations.wgsl": {
        **LANES, "SHARED": SCALED, "LEVELS": STEP,
        **dict.fromkeys(("MAGNITUDE", "INFINITE", "FRACTION", "LEADING", "POWER_AT", "SIGN_AT"), BITS),
    },
    "kernels/binary/activations.wgsl": {
        **LANES, "PACKED": ROWS, "LEVELS": STEP, "SIGN": "bit of the sign of a step", "LEAST": "under every scale",
        **dict.fromkeys(("LOWEST", "GATHER", "GATHERED", "EVEN", "HALF", "LOW"), "bits that gather those of a word"),
        "INFINITE": BITS,
    },
    "kernels/binary/embedding.wgsl": {**LANES, "BLOCK": BLOCK, "WORD": SIGNS},
    "kernels/binary/product.wgsl": {
        "GROUP": LANES["LANES"], "MANY": "lanes of a row", "PACKED": ROWS, **FAR,
        **dict.fromkeys(("SUMS", "WORD"), "sums of the eights of a block, and of one of its words"),
    },
    "kernels/striped/attention.wgsl": {**LANES, "LOWEST": "under every score", "STRIPE": TOGETHER},
    "kernels/striped/positions.wgsl": {**LANES, "STRIPE": TOGETHER},
    "kernels/attention.wgsl": {**LANES, **FAR, "LOWEST": "under every score"},
    "kernels/batch/convolution.wgsl": {**LANES, **FAR},
    "kernels/batch/product.wgsl": {
        **LANES, "BLOCK": BLOCK, "PACKED": ROWS,
        **dict.fromkeys(("NIBBLE", "SPREAD", "LOWEST", "BYTE"), "bits that spread those of a word over bytes"),
    },
    "kernels/choice.wgsl": {**LANES, "TOGETHER": COMPARED, "INFINITE": BITS, "NOBODY": BITS},
    "kernels/convolution.wgsl": {**LANES, **FAR},
    "kernels/embedding.wgsl": {**LANES, "BLOCK": BLOCK, "WORD": SIGNS},
    "kernels/gate.wgsl": {**LANES, **FAR},
    "kernels/heads.wgsl": FAR,
    "kernels/norm.wgsl": {**LANES, "INFINITE": BITS},
    "kernels/paged/close.wgsl": {
        **PAGED, "WORD_BITS": WIDE, "HELD": LINES, "LARGEST_HALF": LARGEST,
        "FLOOR": "added to a mean square, so that a line of zeros has a spread",
    },
    "kernels/paged/closed.wgsl": {**PAGED, "WORD_BITS": WIDE, "SHARED": SUMMED},
    "kernels/paged/open.wgsl": {**PAGED, **FAR},
    "kernels/positions.wgsl": {"PAGE": CLOSING, "LARGEST_HALF": LARGEST},
    "kernels/product.wgsl": {
        **LANES, "BLOCK": BLOCK, "PACKED": ROWS,
    },
    "kernels/rates.wgsl": {**LANES, **FAR},
    "kernels/rotation.wgsl": LANES,
}
ALLOWED.update({f"crates/tacosgpu-gpu/{name}": listed for name, listed in CARD.items()})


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
