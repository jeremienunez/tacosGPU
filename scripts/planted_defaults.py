"""Find a default written for a setting: a value beside its name.

A setting that nobody gives is answered by the model file, or by the default configuration
of the command line, crates/tacosgpu-cli/default.settings. The names are those of the table
of the core, in the spelling of each language, and those that the web module asks for
besides. Read: a declaration or a parameter (`context = 512`), a field (`context: 512`), a
fallback (`context ?? 512`, `context ??= 512`, `context === undefined ? 512 : context`,
`count("context").unwrap_or(512)`, `None => 512`), a value given to a request
(`set("context", Value::Count(512))`), a standing of the table that holds a value, and a control
or a `data-` attribute of a page. A named constant counts as its number. Zero is no value: a
request that holds one is refused.

Limit: the check looks for a value beside a name. It does not see a default under a name that
the table does not hold (`contextLength ?? 512`, `const DEFAULT_QUOTA = 128`), nor one written
away from the name: in an `else` block, or where no name stands (`declared(file).or(Some(WINDOW))`).
"""
import re

from check_literals import COMMENTS, LANGUAGES, LINE_COMMENT, MARKUP, ROOT, watched_files

TABLE = "crates/tacosgpu-core/src/settings/table.rs"
ROW = re.compile(r'\brow\(\s*"([a-z-]+)",\s*SettingKind::(\w+)')
WATCHED = ("crates/tacosgpu-core/src", "crates/tacosgpu-cli/src", "crates/tacosgpu-web/src",
           "crates/tacosgpu-gpu/src", "web/index.mjs", "web/worker.mjs", "web/gpu", "web/site",
           "web/standalone")
# What the web module asks for besides the table, and how a page names its controls.
WEB = {"backend": "Choice", "precision": "Choice", "gpu-budget": "Count", "gpu-budget-bytes": "Count"}
CONTROLS = ("quota", "budget")

MODULE = "the web module: its next slice asks the file or the caller"
CARD = "the kernels hold one context until their plan is counted from the file"
SITE = "the site: it asks the file once the web module does"
PAGE = "the standalone page: it asks the file once the web module does"
SHOWN = "no default: what a page shows, which no request reads"
# (file, what is written in it): what removes it, or why it is no default.
KNOWN = {
    ("crates/tacosgpu-cli/src/engine/mod.rs", "threads: 1"):
        "no default: the scalar engine counts its one thread",
    ("crates/tacosgpu-cli/src/hybrid/mod.rs", "threads: thread::available_parallelism().map_or(1"):
        "no default: one thread, on a system that cannot say how many it offers",
    ("crates/tacosgpu-web/src/resident.rs", "CONTEXT: usize = 512"): CARD,
    ("web/index.mjs", 'backend = "auto"'): MODULE,
    ("web/index.mjs", 'precision = "int8"'): MODULE,
    ("web/gpu/generation.mjs", 'precision = "int8"'): MODULE,
    ("web/site/chat/dialogue.mjs", "maxNewTokens ?? LIMIT"): SITE,
    ("web/site/chat/engine.mjs", "GPU_BUDGET = 402653184"): SITE,
    ("web/site/chat/engine.mjs", "context: 512"): SITE,
    ("web/site/chat/engine.mjs", "maxNewTokens: LIMIT"): SITE,
    ("web/site/page.mjs", "threads ?? 1"): SHOWN,
    ("web/standalone/measurements.mjs", 'precision ?? "f32"'): SHOWN,
    ("web/standalone/page.html", '<select id="quota"'): PAGE,
    ("web/standalone/page.html", '<select id="budget"'): PAGE,
    ("web/standalone/page.html", '<select id="precision"'): PAGE,
    ("web/standalone/page.mjs", "CONTEXT = 512"): PAGE,
}

COUNT = r"(?<![\w.])(?!0+(?![\d._]))\d[\d_]*(?:\.\d+)?"  # not the end of a name, as in u64
VALUES = {"Count": COUNT, "Choice": r"(?:\"[^\"\n]+\"|'[^'\n]+')", "Switch": r"true\b"}
QUOTED = rf"(?:{COUNT}|\"{COUNT}\"|'{COUNT}')"  # a page reads its numbers as text
# The calls that answer for an absent value, up to what they answer with: never past their end.
CALL = r"\b(?:unwrap_or|unwrap_or_else|map_or|map_or_else|or|or_else)\("
INSIDE = r"(?:[^;{}()]|\([^;{}()]*\)|\()*?"
ABSENT = r"(?:[!=]==?\s*(?:undefined|null|[\"']undefined[\"'])\s*)"


def spellings(name):
    """A name as each language writes it, alone or as the default of itself."""
    first, *rest = name.split("-")
    snake, camel = name.replace("-", "_"), first + "".join(word.capitalize() for word in rest)
    return (name, snake, camel, snake.upper(), "DEFAULT_" + snake.upper(), "default_" + snake,
            "default" + camel[0].upper() + camel[1:])


def either(names):
    """One of these names, in any spelling, the longest first."""
    forms = {form for name in names for form in spellings(name)}
    return "(?:" + "|".join(sorted(map(re.escape, forms), key=len, reverse=True)) + ")"


def patterns(kinds, language):
    """Every way to write a default in this language, for the names of each kind."""
    named = either(name for names in kinds.values() for name in names)
    # A constant that is not itself named after a setting: its own declaration says nothing.
    # MAX is the bound of a type: a file not read, or no budget.
    constant = rf"\b(?!(?:{named}|MAX)\b)[A-Z][A-Z0-9_]+\b(?![.:(])"
    for kind, names in kinds.items():
        name, value = rf"(?<![\w$-]){either(names)}(?![\w$-])", VALUES[kind]
        bare = rf"(?<![\"'`]){name}"  # a name between quotes is not declared
        if language == LINE_COMMENT:
            yield rf"{bare}(?:\s*:\s*[\w<>&' ]+)?\s*=\s*{value}"
            yield rf"{name}[^;{{}}]*?{CALL}{INSIDE}(?:{value}|{constant})\)*"
            yield rf"{name}[^;{{}}]*?\{{[^{{}}]*?\bNone\s*=>\s*(?:{value}|{constant})"
            yield rf"\b(?:set|give)\(\s*\"{name}\"\s*,\s*(?:\w+(?:::\w+)*\()*(?:{value}|{constant})"
            if kind == "Count":
                yield rf"{bare}\s*:\s*(?:{value}|{constant})"
            continue
        value = QUOTED if kind == "Count" else value
        yield rf"{bare}\s*=\s*(?:{value}|{constant})"
        yield rf"{name}[^;,{{}}=\n]*?(?:\?\?|\|\|)=?\s*(?:{value}|{constant})"
        yield rf"{name}\s*{ABSENT}\?[^;,\n]*?(?:{value}|{constant})"
        if kind == "Count":
            yield rf"{name}[\"']?\s*:\s*(?:{value}|{constant})"
    if language == LINE_COMMENT:
        yield r"\bStanding::\w+\([^)]*\)"
    if language == MARKUP:
        control = rf"(?=[^<>]*\b(?:id|name)=[\"']?(?:{named}|{either(CONTROLS)})[\"'\s>])"
        written_value = r"=[\"']?[^\"'\s>]+[\"']?"
        yield rf"<select\b{control}[^<>]*"
        yield rf"<input\b{control}[^<>]*\bvalue{written_value}"
        yield rf"\bdata-{named}{written_value}"


def written(source, language, kinds):
    """Each default of a file: (line, how it is written, on one line)."""
    def blank(match):
        return match[0] if match[0][0] in '"`' else re.sub(r"[^\n]", " ", match[0])
    code = COMMENTS.sub(blank, source)
    return sorted({(code.count("\n", 0, match.start()) + 1, " ".join(match[0].split()))
                   for pattern in patterns(kinds, language) for match in re.finditer(pattern, code)})


def check(root=ROOT, known=None):
    """Returns (number of files read, faults). A fault names the file, the line and the text."""
    known, kinds = KNOWN if known is None else known, {kind: [] for kind in VALUES}
    rows = ROW.findall((root / TABLE).read_text(encoding="utf-8"))
    for name, kind in rows + list(WEB.items()):
        if kind in kinds:  # a path is the caller's: no file of ours can guess one
            kinds[kind].append(name)
    faults, seen, count = [] if rows else [f"{TABLE}: no setting is read there"], set(), 0
    for path in watched_files(root, WATCHED):
        place = path.relative_to(root)
        if "tests" in place.parts:
            continue
        count += 1
        name, source = place.as_posix(), path.read_text(encoding="utf-8")
        for line, text in written(source, LANGUAGES[path.suffix], kinds):
            seen.add((name, text))
            if (name, text) not in known:
                faults.append(f"{name}:{line}: {text}")
    for (name, text), reason in known.items():
        if not str(reason).strip():
            faults.append(f"listed without a reason: {name}: {text}")
        if (name, text) not in seen:
            faults.append(f"listed, and written there no more: {name}: {text}")
    return count, faults
