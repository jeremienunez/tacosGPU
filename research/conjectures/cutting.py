"""Cut the Markdown pages of the repository into passages for the passage search."""
import functools
import hashlib
import re
import sys
from pathlib import Path
from typing import NamedTuple

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import records  # noqa: E402

LONGEST = 1200
SHORTEST = 80


class Passage(NamedTuple):
    id: str
    path: str
    heading: str
    text: str


_URL = re.compile(r"https?://[^\s<>()\[\]]+", re.I)
_MAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")
_HOME = re.compile(r"/home/[^/\s]+")
_MEDIA = re.compile(r"/media/[^/\s]+")
_DIGIT = re.compile(r"\d")
_HEADING = re.compile(r"^(#{1,6}) +(.*)$")
_KEEP = r"(?P<keep>\[lien\]|\[adresse\]|\[nom\])"
_REPLACEMENTS = {"url": "[lien]", "mail": "[adresse]", "home": "/home/user", "media": "/media/user",
                 "private": "[nom]"}


@functools.lru_cache(maxsize=None)
def _private_words():
    path = records.REPO / "artifacts" / "conjectures" / "private-words.txt"
    if not path.exists():
        return ()
    text = path.read_text(encoding="utf-8", errors="replace")
    words = [line.strip() for line in text.splitlines() if line.strip()]
    return tuple(sorted(words, key=len, reverse=True))


def scrub(text):
    """Return the text with links, addresses, paths and private words replaced."""
    parts = [_KEEP, r"(?P<url>(?i:" + _URL.pattern + r"))", r"(?P<mail>" + _MAIL.pattern + r")",
             r"(?P<home>" + _HOME.pattern + r")", r"(?P<media>" + _MEDIA.pattern + r")"]
    words = _private_words()
    if words:
        alternatives = "|".join(re.escape(word) for word in words)
        parts.append(r"(?P<private>(?i:" + alternatives + r"))")
    pattern = re.compile("|".join(parts))
    return pattern.sub(lambda match: _REPLACEMENTS.get(match.lastgroup, match.group(0)), text)


def _cut_at_spaces(text):
    pieces = []
    while len(text) > LONGEST:
        pos = text.rfind(" ", 0, LONGEST + 1)
        if pos > 0:
            pieces.append(text[:pos])
            text = text[pos + 1:]
        else:
            pieces.append(text[:LONGEST])
            text = text[LONGEST:]
    return pieces + [text] * bool(text)


def _cut_sentences(text):
    pieces, current = [], ""
    for part in filter(None, re.split(r"(?<=[.?!]) +", text)):
        if len(part) > LONGEST:
            pieces += [current] if current else []
            pieces.extend(_cut_at_spaces(part))
            current = ""
        elif not current:
            current = part
        elif len(current) + 1 + len(part) <= LONGEST:
            current += " " + part
        else:
            pieces.append(current)
            current = part
    return pieces + ([current] if current else [])


def _cut_block(text):
    if "\n" not in text:
        return _cut_sentences(text)
    pieces, current = [], []
    for line in text.split("\n"):
        if len(line) > LONGEST:
            pieces += ["\n".join(current)] if current else []
            current = []
            pieces.extend(_cut_at_spaces(line))
        elif current and len("\n".join(current + [line])) <= LONGEST:
            current.append(line)
        else:
            pieces += ["\n".join(current)] if current else []
            current = [line]
    return pieces + (["\n".join(current)] if current else [])


def _settle(pieces):
    out, index = [], 0
    while index < len(pieces):
        text = pieces[index]
        while (len(text) < SHORTEST and index + 1 < len(pieces)
               and len(text) + 2 + len(pieces[index + 1]) <= LONGEST):
            index += 1
            text += "\n\n" + pieces[index]
        out += [text] if len(text) >= SHORTEST or _DIGIT.search(text) else []
        index += 1
    return out


def _front_matter(lines):
    if lines and lines[0] == "---" and "---" in lines[1:]:
        return lines[lines.index("---", 1) + 1:]
    return lines


def _add_block(segments, trail, segment, text):
    if text:
        if segment is None:
            segment = [" › ".join(value for _, value in trail if value), []]
            segments.append(segment)
        segment[1].append(text)
    return segment


def _read_fence(lines, index):
    marker = lines[index].lstrip()[:3]
    end = index + 1
    while end < len(lines) and not lines[end].lstrip().startswith(marker):
        end += 1
    end = min(end + 1, len(lines))
    return "\n".join(lines[index:end]), end


def _page_segments(lines):
    segments, trail, segment, buf = [], [], None, []
    index = 0
    while index < len(lines):
        line = lines[index]
        if line.lstrip().startswith(("```", "~~~")):
            segment = _add_block(segments, trail, segment, "\n".join(buf))
            buf = []
            text, index = _read_fence(lines, index)
            segment = _add_block(segments, trail, segment, text)
            continue
        heading = _HEADING.match(line)
        if heading:
            segment = _add_block(segments, trail, segment, "\n".join(buf))
            buf = []
            level = len(heading.group(1))
            trail = [(old, value) for old, value in trail if old < level]
            trail.append((level, heading.group(2).strip()))
            segment = None
        elif not line.strip():
            segment = _add_block(segments, trail, segment, "\n".join(buf))
            buf = []
        else:
            buf.append(line)
        index += 1
    _add_block(segments, trail, segment, "\n".join(buf))
    return segments


def _pieces_of(blocks):
    pieces, current = [], ""
    for block in blocks:
        if len(block) > LONGEST:
            pieces += [current] if current else []
            current = ""
            pieces.extend(_cut_block(block))
        elif not current:
            current = block
        elif len(current) + 2 + len(block) <= LONGEST:
            current += "\n\n" + block
        else:
            pieces.append(current)
            current = block
    return pieces + ([current] if current else [])


def passages_of(path_label, markdown):
    """Return the passages cut from one Markdown page."""
    label = path_label.replace("\\", "/")
    lines = _front_matter([line.rstrip(" \t") for line in markdown.splitlines()])
    out = []
    for heading_text, blocks in _page_segments(lines):
        heading_clean = scrub(heading_text)
        for text in _settle(_pieces_of(blocks)):
            text = scrub(text)
            digest = hashlib.sha256((label + "\n" + text).encode("utf-8")).hexdigest()[:12]
            out.append(Passage(digest, label, heading_clean, text))
    return out
