#!/usr/bin/env python3
"""Refuse a number written in the hybrid path or the bench outside a named constant.

Allowed: the integers 0 to 8, a constant named in capitals (at module level in Python and
JavaScript), a settings file, a comment or a docstring, and digits that belong to a name.
A string is read like code, so a shader or a template cannot hide a number; a constant
may hold a one-line label, but its multi-line or template strings are still read.
Directories are watched whole: a new file is checked without being listed. A file may be
watched alone. An exemption names one file and its reason, and fails once that file is gone.
Run as a command, it also refuses a default written for a setting, planted_defaults.py, and a
number that no list explains in the files which serve a model, model_constants.py.
"""
import io
import pathlib
import re
import sys
import tokenize

ROOT = pathlib.Path(__file__).resolve().parents[1]
# Each later node adds the directories it writes.
WATCHED = ("research/hybrid/bench", "crates/tacosgpu-core/src/ptq1", "crates/tacosgpu-core/src/hybrid",
           "crates/tacosgpu-core/src/mixer", "crates/tacosgpu-core/src/settings",
           "crates/tacosgpu-cli/src", "crates/tacosgpu-web/src", "crates/tacosgpu-gpu/src",
           "crates/tacosgpu-gpu/kernels")
# "path from the repository root": "why its numbers may stay"
EXEMPT = {"crates/tacosgpu-cli/src/usage.rs": "the help text names the admitted files and SHA-256",
          "crates/tacosgpu-cli/src/engine/pinned.rs": "a test that replays one recorded request",
          "crates/tacosgpu-cli/src/engine/tests/mod.rs": "tests of the kernels, on rows of their own",
          "crates/tacosgpu-cli/src/engine/tests/ternary.rs": "tests of the kernels, on rows of their own",
          "crates/tacosgpu-web/src/file/digest.rs": "SHA-256 as its standard FIPS 180-4 states it",
          "crates/tacosgpu-web/src/resident.rs": "the plan of the card, until it is counted from the file"}
SMALL = range(9)
LINE_COMMENT, SCRIPT, MARKUP = "//", "script", "markup"
LANGUAGES = {".py": "python", ".rs": LINE_COMMENT, ".wgsl": LINE_COMMENT, ".mjs": SCRIPT,
             ".js": SCRIPT, ".html": MARKUP}
SKIPPED = {"__pycache__", "target", "node_modules"}
NUMBER = re.compile(r"""(?<![\w$])
    (?P<digits>0[xX][0-9a-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+
       |\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d[\d_]*)?)
    (?:[a-zA-Z_]\w*)?""", re.X)
CAPITALS = re.compile(r"[A-Z][A-Z0-9_]*")
COMMENTS = re.compile(r'"(?:\\.|[^"\\\n])*"|`(?:\\.|[^`\\])*`|//[^\n]*|/\*.*?\*/|<!--.*?-->', re.S)
DECLARED = {LINE_COMMENT: re.compile(r"^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?(?:const|static|override)"
                                     r"[ \t]+(?:mut[ \t]+)?[A-Z][A-Z0-9_]*\b", re.M),
            SCRIPT: re.compile(r"^(?:export[ \t]+)?const[ \t]+[A-Z][A-Z0-9_]*\b", re.M)}
DECLARED[MARKUP] = DECLARED[SCRIPT]
STRINGS = re.compile(r'r#*".*?"#*|"(?:\\.|[^"\\])*"|`(?:\\.|[^`\\])*`', re.S)
OPEN, CLOSE = "([{", ")]}"


def value_of(digits):
    text = digits.replace("_", "")
    try:
        return int(text, 0)
    except ValueError:
        try:
            return float(text)
        except ValueError:
            return int(text)  # a decimal with leading zeros, as in a format width


def forbidden(text):
    """Every number of a piece of text that is not a small integer: (offset, how written)."""
    return [(found.start(), found[0]) for found in NUMBER.finditer(text)
            if value_of(found["digits"]) not in SMALL]


def python_lines(source):
    """Numbers of a Python file, logical line by logical line."""
    found, line, depth = [], [], 0
    for token in tokenize.generate_tokens(io.StringIO(source).readline):
        if token.type == tokenize.INDENT:
            depth += 1
        elif token.type == tokenize.DEDENT:
            depth -= 1
        elif token.type not in (tokenize.NEWLINE, tokenize.ENDMARKER):
            if token.type not in (tokenize.NL, tokenize.COMMENT):
                line.append(token)
            continue
        elif line:
            found += python_line(line, depth)
            line = []
    return found


def python_line(tokens, depth):
    if len(tokens) == 1 and tokens[0].type == tokenize.STRING:
        return []  # a docstring is a comment
    names, level, constant = [], 0, False
    for token in tokens:  # NAME = ... or NAME, NAME = ... at module level, all in capitals
        level += (token.string in OPEN) - (token.string in CLOSE)
        if token.type == tokenize.OP and token.string == "=" and not level:
            constant = not depth and names and all(CAPITALS.fullmatch(name) for name in names)
            break
        if token.type == tokenize.NAME:
            names.append(token.string)
        elif token.string not in ",()":
            break
    found = []
    for token in tokens:
        label = constant and token.type == tokenize.STRING and "\n" not in token.string
        if token.type == tokenize.NUMBER:
            if not constant and value_of(NUMBER.match(token.string)["digits"]) not in SMALL:
                found.append((token.start[0], token.string))
        elif not label and tokenize.tok_name[token.type] in ("STRING", "FSTRING_MIDDLE"):
            for offset, written in forbidden(token.string):
                found.append((token.start[0] + token.string.count("\n", 0, offset), written))
    return found


def other_lines(source, language):
    """Numbers of a file in a language with // comments, strings read as code."""
    def blank(match):
        text = match[0]
        return text if text[0] in '"`' else re.sub(r"[^\n]", " ", text)
    code = COMMENTS.sub(blank, source)
    for declared in DECLARED[language].finditer(code):  # blank each named constant
        end, level = declared.end(), 0
        while end < len(code):
            text = STRINGS.match(code, end)
            if text:  # a semicolon inside a string does not end the declaration
                end = text.end()
                continue
            level += (code[end] in OPEN) - (code[end] in CLOSE)
            if not level and code[end] == ";":
                break
            if not level and code[end] == "\n" and language != LINE_COMMENT and "=" in code[declared.end():end]:
                break
            end += 1
        span = code[declared.start():end]
        blanked = re.sub(r"[^\n]", " ", span)
        for text in STRINGS.finditer(span):  # a shader or a template stays readable
            if "\n" in text[0] or "${" in text[0]:
                blanked = blanked[:text.start()] + text[0] + blanked[text.end():]
        code = code[:declared.start()] + blanked + code[end:]
    return [(code.count("\n", 0, offset) + 1, written) for offset, written in forbidden(code)]


def watched_files(root, watched):
    for entry in watched:
        place = root / entry
        for path in [place] if place.is_file() else sorted(place.rglob("*")):
            if path.is_file() and path.suffix in LANGUAGES and not SKIPPED & set(path.parts):
                yield path


def check(root=ROOT, watched=WATCHED, exempt=None):
    """Returns (number of files read, faults). A fault names the file, the line and the value."""
    exempt = EXEMPT if exempt is None else exempt
    faults, seen, count = [], set(), 0
    for path in watched_files(root, watched):
        name = path.relative_to(root).as_posix()
        seen.add(name)
        if name in exempt:
            continue
        count += 1
        source, language = path.read_text(encoding="utf-8"), LANGUAGES[path.suffix]
        lines = python_lines(source) if language == "python" else other_lines(source, language)
        faults += [f"{name}:{line}: {written}" for line, written in lines]
    for name, reason in exempt.items():
        if not str(reason).strip():
            faults.append(f"exemption without a reason: {name}")
        if name not in seen:
            faults.append(f"exemption for a file that is not watched any more: {name}")
    return count, faults


if __name__ == "__main__":
    import model_constants  # both read the files as this check does
    import planted_defaults
    checked, problems = check()
    read, planted = planted_defaults.check()
    explained, unexplained = model_constants.check()
    said = [f"{title}:\n  " + "\n  ".join(faults) for title, faults in (
        ("numbers outside a named constant or a settings file", problems),
        ("defaults outside crates/tacosgpu-cli/default.settings", planted),
        ("constants that scripts/model_constants.py does not explain", unexplained)) if faults]
    if said:
        sys.exit("\n".join(said))
    print(f"Literals: {checked} watched code files hold no number outside a named constant.")
    print(f"Defaults: {read} code files write none for a setting, but those that a later slice removes.")
    print(f"Constants: {explained} files that serve a model hold no number without its reason.")
