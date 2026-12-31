"""List the Markdown pages of the repository and read their passages."""
import argparse
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from cutting import LONGEST, SHORTEST, Passage, passages_of, scrub  # noqa: E402,F401
from records import REPO  # noqa: E402

PAGES = ("*.md", "docs/**/*.md", "icm/**/*.md", "research/**/*.md")
SKIPPED = ("research/conjectures/", "node_modules/", "target/", "artifacts/")

_SPACES = " \u00A0\u202F"
_NUMBER = re.compile(r"\d{1,3}(?:[" + _SPACES + r"]\d{3}(?!\d))+(?:[.,]\d+)?|\d+(?:[.,]\d+)?")
_UNIT = re.compile(r"%|\bms\b|µs|tok/s|\bMi[oB]\b|\bGi[oB]\b|\bKi[oB]\b|×|°C|\bfois\b")
_THOUSANDS = re.compile(r"(?<=\d),(?=\d{3}(?!\d))")
_FRENCH = (" les ", " des ", " une ", " est ")
_ENGLISH = (" the ", " and ", " is ", " of ")


def numbers(text):
    """Return the sorted numbers found in one text."""
    found = set()
    for match in _NUMBER.finditer(text):
        start, end = match.span()
        if ((start and text[start - 1].isalnum()) or (start and text[start - 1] == "_")
                or (start > 1 and text[start - 1] == "-" and text[start - 2].isalpha())
                or (end < len(text) and (text[end].isalnum() or text[end] == "_"))):
            continue
        value = match.group(0)
        value = value.replace(" ", "")
        value = value.replace("\u00A0", "")
        value = value.replace("\u202F", "")
        value = value.replace(",", ".")
        if "." in value:
            value = value.rstrip("0").rstrip(".")
        found.add(value)
    return tuple(sorted(found))


def decimals(text, french=None):
    """Return the sorted numbers of one text that have a fractional part.

    An English page writes 2,048 for two thousand: its commas between groups of three
    digits are dropped first. `french` says which reading holds; None guesses from the words.
    """
    if french is None:
        words = " " + text.lower() + " "
        french = sum(words.count(word) for word in _FRENCH) > sum(words.count(word) for word in _ENGLISH)
    if not french:
        text = _THOUSANDS.sub("", text)
    return tuple(value for value in numbers(text) if "." in value)


def measured(text, french=None):
    """Return True when the text names a unit of measure and holds two decimal numbers."""
    return bool(_UNIT.search(text)) and len(decimals(text, french)) >= 2


def pages(also=()):
    """Return the sorted (label, path) pairs of the Markdown pages to read."""
    found = {}
    for pattern in PAGES:
        for path in REPO.glob(pattern):
            if not path.is_file():
                continue
            label = path.relative_to(REPO).as_posix()
            if any(label.startswith(prefix) for prefix in SKIPPED):
                continue
            found[label] = path
    if isinstance(also, (str, Path)):
        also = (also,)
    repo = REPO.resolve()
    for directory in also:
        directory = Path(directory)
        name = directory.name or "current"
        for path in directory.rglob("*.md"):
            if not path.is_file():
                continue
            try:
                label = path.resolve().relative_to(repo).as_posix()
            except ValueError:
                relative = path.relative_to(directory).as_posix()
                label = "outside/" + name + "/" + relative
            found.setdefault(label, path)
    return sorted(found.items())


def read(also=()):
    """Return a mapping from each page label to its passages."""
    result = {}
    for label, path in pages(also):
        text = path.read_text(encoding="utf-8", errors="replace")
        passages = passages_of(label, text)
        if passages:
            result[label] = passages
    return result


def main(argv=None):
    """Print the page, passage and character counts and return None."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--also", nargs="+", action="extend", default=[], metavar="DIR")
    args = parser.parse_args(argv)
    also = [Path(name) for name in args.also]
    data = read(also)
    print(len(data))
    print(sum(len(items) for items in data.values()))
    print(sum(len(passage.text) for items in data.values() for passage in items))


if __name__ == "__main__":
    main()
