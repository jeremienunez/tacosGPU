"""Find the figures of a README, compare them with the facts and write them again."""
import re

MARKER = re.compile(r"<!--facts ([^>]*?)-->(.*?)<!--/facts-->", re.S)
MARK = re.compile(r"<!--/?facts\b[^>]*-->")
# A comment that opens a line starts a block of HTML. Alone on its line, it cuts nothing.
CUT = re.compile(r"^<!--/?facts\b[^>\n]*-->(?=[^\n])", re.M)
NUMBER = r"\d[\d,]*(?:\.\d+)?"
LEFT = r"(?<![\w.,/#-])"
# A figure that must have a source: a unit, a decimal part or thousands.
FIGURE = re.compile(rf"{LEFT}(?:{NUMBER} (?:[KMG]iB|tok/s|ms|s)\b|\d[\d,]*\.\d+%?|\d{{1,3}}(?:,\d{{3}})+)(?![\w])")
RUST = re.compile(r"(?P<a>\bRust[ -])(?P<v>\d+\.\d+)|(?P<b>#[\w-]*\brust-)(?P<w>\d+)")
# Commands, addresses and code hold numbers that are not figures.
QUIET = re.compile(r"```.*?```|`[^`\n]*`|\]\([^)]*\)|(?:src|srcset|href|media|width)=\"[^\"]*\"|<!--.*?-->|\bBonsai \d[\d.]*B?(?: \d+B)?", re.S)
ALT = re.compile(r'alt="[^"]*"')


def shape(text):
    """Any figure written like this one: 112 MiB finds 9.5 KiB, 2.66 finds 13.40, 28 finds 32."""
    digits, _, unit = text.partition(" ")
    percent = "%" if digits.endswith("%") else ""
    if unit or percent:
        family = next((units for units in ("ms|s", "KiB|MiB|GiB") if unit in units.split("|")), re.escape(unit))
        return re.compile(rf"{LEFT}{NUMBER}{percent}" + (rf" (?:{family})\b" if unit else ""))
    kind = r"\d[\d,]*\.\d+" if "." in digits else r"\d{1,3}(?:,\d{3})+" if "," in digits else r"\d+"
    return re.compile(rf"{LEFT}{kind}(?![\w%]|[.,]\d)")


def blank(text, pattern):
    """The same text, same length, without what the pattern finds."""
    return pattern.sub(lambda match: re.sub(r"[^\n]", " ", match[0]), text)


def image(text, start):
    """The drawing that an alternative text describes."""
    return re.findall(r'src="([^"]+)"', text[:start])[-1]


def marked(text, facts, place):
    """The figures that the markers name: (start, end, what is there, fact name)."""
    found, problems = [], []
    for match in MARKER.finditer(text):
        names, at = match[1].split(), match.start(2)
        inside = blank(match[2], re.compile(r"\]\([^)]*\)|(?:src|srcset|href|media|width)=\"[^\"]*\""))
        for name in names:
            if name not in facts:
                problems.append(f"{place(at)}: no fact is called {name}. See scripts/readme/facts.py.")
                break
            if facts[name].words:
                found.append((match.start(2), match.end(2), name))
                continue
            figure = shape(facts[name].text).search(inside, at - match.start(2))
            if not figure:
                problems.append(f"{place(at)}: the marker names {name} and no figure is written like {facts[name].text}.")
                break
            found.append((match.start(2) + figure.start(), match.start(2) + figure.end(), name))
            at = match.start(2) + figure.end()
    if len(MARK.findall(text)) != 2 * len(MARKER.findall(text)):
        problems.append(f"{place(0)}: a facts marker is never closed by <!--/facts-->, or two are nested.")
    for match in CUT.finditer(text):
        problems.append(f"{place(match.start())}: this marker opens the line, so GitHub would cut the paragraph. Move it into the line.")
    return found, problems


def review(text, facts):
    """The README with its figures up to date, and what was wrong in the one given."""
    def place(at):
        return f"README.md:{text.count(chr(10), 0, at) + 1}"

    found, problems = marked(text, facts, place)
    changes, held = [], []
    alts = [(m.start(), m.end()) for m in ALT.finditer(text)]
    for start, end, name in found:
        held.append((start, end))
        fact, old = facts[name], text[start:end]
        if old == fact.text:
            continue
        if any(a <= start < b for a, b in alts):
            problems.append(f"{place(start)}: {image(text, start)} shows {old}, {fact.source} gives {fact.text}. "
                            f"Redraw it, then its alternative text.")
        else:
            changes.append((start, end, fact.text))
            problems.append(f"{place(start)}: {old} should be {fact.text}, from {fact.source}.")
    for match in RUST.finditer(text):
        group = "v" if match["v"] else "w"
        held.append((match.start(), match.end()))
        version = facts["rust"].text if match["v"] else facts["rust"].text.replace(".", "")
        if match[group] != version:
            changes.append((match.start(group), match.end(group), version))
            problems.append(f"{place(match.start())}: {match[0]} should name Rust {facts['rust'].text}, from {facts['rust'].source}.")
    known = {fact.text for fact in facts.values()} | {fact.text.split()[0] for fact in facts.values()}
    for match in FIGURE.finditer(blank(text, QUIET)):
        inside = any(start <= match.start() < end for start, end in held)
        if not inside and match[0] not in known:
            problems.append(f"{place(match.start())}: {match[0]} has no source. Correct it, or add it to scripts/readme/facts.py.")
    for start, end, new in sorted(changes, reverse=True):
        text = text[:start] + new + text[end:]
    return text, problems
