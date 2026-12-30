"""The links of the README to files and headings of the repository. No address is fetched."""
import re

LINK = re.compile(r"\]\(([^)\s]+)\)|(?:href|src|srcset)=\"([^\"\s]+)\"")
FENCE = re.compile(r"^```.*?^```", re.M | re.S)


def anchors(text):
    """The anchors that GitHub gives to the headings of a page."""
    seen = {}
    for title in re.findall(r"^#{1,6} (.+?)\s*$", FENCE.sub("", text), re.M):
        plain = re.sub(r"<!--.*?-->", "", re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", title))
        slug = re.sub(r"[^\w\- ]", "", plain.strip().lower()).replace(" ", "-")
        count = seen[slug] = seen.get(slug, -1) + 1
        yield f"{slug}-{count}" if count else slug


def broken(root, text):
    problems, code = [], FENCE.sub(lambda match: re.sub(r"[^\n]", " ", match[0]), text)
    for match in LINK.finditer(code):
        link = match[1] or match[2]
        if re.match(r"[a-z]+:", link):
            continue
        path, _, anchor = link.partition("#")
        target = root / path
        if path and not target.exists():
            why = "no such file"
        elif anchor and (not path or path.endswith(".md")) and anchor not in anchors(target.read_text(encoding="utf-8") if path else text):
            why = "no such heading"
        else:
            continue
        problems.append(f"README.md:{text.count(chr(10), 0, match.start()) + 1}: {link}: {why}.")
    return problems
