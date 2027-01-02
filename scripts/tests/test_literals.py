"""The check of hard-coded numbers: every way to write one, what is allowed, what is watched.
It also refuses a default written for a setting, wherever it is planted."""
import atexit
import pathlib
import shutil
import subprocess
import sys
import tempfile

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "check_literals.py"
sys.path.insert(0, str(SCRIPT.parent))
import check_literals as literals  # noqa: E402
import model_constants  # noqa: E402

WATCHED = ("watched",)
# One forbidden number per line: (file, source, line of the number, how it is written).
REFUSED = [
    ("decimal.py", "size = 512\n", 1, "512"),
    ("hexadecimal.py", "\nsize = 0x200\n", 2, "0x200"),
    ("exponent.py", "size = 5.12e2\n", 1, "5.12e2"),
    ("separators.py", "size = 1_024\n", 1, "1_024"),
    ("fraction.py", "share = 0.5\n", 1, "0.5"),
    ("indented.py", "def size():\n    LIMIT = 512\n    return LIMIT\n", 2, "512"),
    ("string.py", 'label = "keep 512 tokens"\n', 1, "512"),
    ("template.py", 'label = f"{count + 512} tokens"\n', 1, "512"),
    ("format.py", 'label = f"{count:>12}"\n', 1, "12"),
    ("shader.py", 'SHADER = """\nfn main() {\n  let size = 4096u;\n}\n"""\n', 3, "4096u"),
    ("suffix.rs", "fn size() -> u32 {\n    512u32\n}\n", 2, "512u32"),
    ("range.rs", "fn all() { for index in 0..512 {} }\n", 1, "512"),
    ("shader.rs", 'const SHADER: &str = r#"\n  let size = 4096u;\n"#;\n', 2, "4096u"),
    ("float.rs", "fn half() -> f32 { 1.5f32 }\n", 1, "1.5f32"),
    ("kernel.wgsl", "fn size() -> u32 {\n  return 4096u;\n}\n", 2, "4096u"),
    ("big.mjs", "export function size() { return 10n; }\n", 1, "10n"),
    ("local.mjs", "export function size() {\n  const LIMIT = 512;\n  return LIMIT;\n}\n", 2, "512"),
    ("template.mjs", "const SHADER = `let size = ${count} * 512;`;\n", 1, "512"),
    ("page.html", '<canvas width="640"></canvas>\n', 1, "640"),
]
ACCEPTED = {
    "constant.py": "LIMIT = 512\nSIZES = (0x200, 5.12e2, 1_024)\nLOW, HIGH = 16, 4096\nNAME = 'SHA-256'\n",
    "table.py": "TABLE = {\n    'short': 128,\n    'long': [1024, 2048],\n}\n",
    "small.py": "pair = values[0:8]\nhalf = total // 2\nwidth = f'{index:04d}'\n",
    "comment.py": '"""Up to 512 tokens."""\n# 512 tokens\nsize = None  # 4096\n\n\ndef f():\n    """4096."""\n',
    "names.py": "import hashlib\nmark = hashlib.sha256(b'')\nutf8 = 'utf-8'\nx512 = f32 = None\n",
    "constant.rs": "const LIMIT: usize = 512;\npub const TABLE: [u32; 2] = [\n    512,\n    1024,\n];\n"
                   "impl A {\n    pub(crate) const HIGH: u32 = 4096;\n}\nstatic mut COUNT: u64 = 100;\n",
    "names.rs": "fn f(x: Vec<f32>) -> u32 { x.len() as u32 } // 512\n/* 4096\n 512 */\n",
    "constant.wgsl": "const LIMIT = 512u;\noverride SIZE = 64;\nfn f(v: vec4<f32>) {}\n",
    "constant.mjs": "const LIMIT = 512;\nexport const SIZES = [512, 1024];\nconst NAME = \"SHA-256\";\n// 512\n",
    "settings.json": '{"limit": 512, "share": 0.5}\n',
}


PLANTED = "\nfn planted() -> usize {\n    2048\n}\n"
PLANTED_LINE, OLD_BOUND = 3, "2048"
# What the files that read a model wrote before they counted it in the file: the places of its
# directory and the bytes of its longest token, each written again in one of them.
CAPACITIES = [
    ("crates/tacosgpu-cli/src/model.rs", "pub(crate) const PLACES: usize = 512;"),
    ("crates/tacosgpu-cli/src/output.rs", "const PIECE: usize = 512;"),
    ("crates/tacosgpu-web/src/lib.rs", "const PLACES: usize = 512;"),
    ("crates/tacosgpu-web/src/processor/session.rs", "const PIECE: usize = 512;"),
    ("crates/tacosgpu-web/src/card/served.rs", "const PIECE: usize = 512;"),
]

# One default planted in each place that answers for no setting: (file, line, what the check
# says of it). The table of the core gives the names; the web module adds its own.
CORE, WORKER = "crates/tacosgpu-core/src/settings/request.rs", "web/worker.mjs"
COMMAND = "crates/tacosgpu-cli/src/command.rs"
DEFAULTS = [
    (CORE, "const DEFAULT_CONTEXT: u64 = 2048;", "DEFAULT_CONTEXT: u64 = 2048"),
    (CORE, 'fn rule() -> Standing { Standing::Choice("float") }', 'Standing::Choice("float")'),
    (COMMAND, 'fn quota(asked: &Resolved<\'_>) -> u64 { asked.count("max-new-tokens").unwrap_or(256) }',
     'max-new-tokens").unwrap_or(256)'),
    ("crates/tacosgpu-web/src/lib.rs", "pub const MAX_NEW_TOKENS: usize = 128;",
     "MAX_NEW_TOKENS: usize = 128"),
    ("crates/tacosgpu-native/src/main.rs", "const DEFAULT_CONTEXT: u64 = 512;",
     "DEFAULT_CONTEXT: u64 = 512"),
    (WORKER, "const rule = ({ activation = \"float\" }) => activation;", 'activation = "float"'),
    (WORKER, "const asked = { activationGroup: 32 };", "activationGroup: 32"),
    ("web/index.mjs", "const length = (asked) => asked.context ?? 2048;", "context ?? 2048"),
    ("web/gpu/generation.mjs", "const count = (threads) => threads || 4;", "threads || 4"),
    ("web/site/page.mjs", "const ASKED = { maxNewTokens: 128 };", "maxNewTokens: 128"),
    ("web/site/index.html", '<select id="context"><option>512</option></select>',
     '<select id="context"'),
    ("web/standalone/page.html", '<input name="threads" value="4">', '<input name="threads" value="4"'),
    # The other ways to write one that the review of the check found unseen.
    (COMMAND, 'fn length(asked: &Resolved<\'_>) -> u64 { asked.count("context").map_or(WINDOW, |n| n) }',
     'context").map_or(WINDOW'),
    (COMMAND, 'fn rule(asked: &Resolved<\'_>) -> &str { asked.text("activation").unwrap_or_else(|| "float") }',
     'activation").unwrap_or_else(|| "float")'),
    (COMMAND, "fn count(options: &Options) -> usize { options.threads.unwrap_or(all().min(engine::MAX_THREADS)) }",
     "threads.unwrap_or(all().min(engine::MAX_THREADS))"),
    (COMMAND, 'fn length(asked: &Asked) -> u64 { match asked.count("context") { Some(n) => n, None => WINDOW } }',
     'context") { Some(n) => n, None => WINDOW'),
    (COMMAND, 'fn fill(asked: &mut Request<\'_>) { let _ = asked.set("context", Value::Count(WINDOW)); }',
     'set("context", Value::Count(WINDOW'),
    (COMMAND, 'fn fill(asked: &mut Request<\'_>) { let _ = asked.give("activation", Some("float")); }',
     'give("activation", Some("float"'),
    (COMMAND, "fn asked() -> Options { Options { context: WINDOW, ..Options::none() } }", "context: WINDOW"),
    (WORKER, "const fill = (asked) => { asked.context ??= 2048; };", "context ??= 2048"),
    (WORKER, "const fill = (asked) => { asked.maxNewTokens ||= 128; };", "maxNewTokens ||= 128"),
    (WORKER, "const length = (asked) => asked.context === undefined ? 2048 : asked.context;",
     "context === undefined ? 2048"),
    (WORKER, "const length = (asked) => asked.context == null ? WINDOW : asked.context;",
     "context == null ? WINDOW"),
    ("web/index.mjs", 'const fill = (asked) => { asked.activation ??= "int8"; };', 'activation ??= "int8"'),
    ("web/site/page.mjs", 'const length = new URLSearchParams(location.search).get("context") ?? "2048";',
     'context") ?? "2048"'),
    ("web/site/index.html", '<main data-context="2048"></main>', 'data-context="2048"'),
    ("web/standalone/page.html", '<input type="number" value="4" id="threads">',
     '<input type="number" value="4"'),
    ("web/standalone/page.html", "<input id='threads' value='4'>", "<input id='threads' value='4'"),
]
# A number written in the plan of a graphics card, or in one of its shaders: (file, line, what the
# check says of it). A size of a model is refused under any name, even where a kernel has as many lanes.
CARD = [
    ("crates/tacosgpu-native/src/main.rs", "fn context(asked: Option<u64>) -> u64 { asked.unwrap_or(512) }", "512"),
    ("crates/tacosgpu-gpu/src/plan/mod.rs", "fn places() -> u64 { 32768 }", "32768"),
    ("crates/tacosgpu-gpu/src/hybrid/mod.rs", "fn width() -> u64 { 2_560 }", "2_560"),
    ("crates/tacosgpu-gpu/kernels/attention.wgsl", "fn places() -> u32 { return 512u; }", "512u"),
    ("crates/tacosgpu-gpu/kernels/new.wgsl", "@workgroup_size(64) fn new_one() {}", "64"),
    ("crates/tacosgpu-gpu/src/plan/mod.rs", "const WIDTH: u64 = 2560;", "const WIDTH: u64 = 2560"),
    ("crates/tacosgpu-gpu/src/hybrid/mod.rs", "const HEAD: u64 = 256;", "const HEAD: u64 = 256"),
    ("crates/tacosgpu-gpu/kernels/attention.wgsl", "const PLACES: u32 = 2560u;", "const PLACES: u32 = 2560u"),
]
# Lines that answer for nobody, in both languages.
NO_DEFAULT = {
    CORE: ["// context = 512", "fn same(context: u64) -> bool { context == 8 || 8 <= context }",
           "fn open() -> Limits { Limits { context: u64::MAX, ..Limits::unknown() } }",
           'fn none(asked: &Resolved<\'_>) -> u64 { asked.count("context").unwrap_or(0) }',
           'const QUOTA: &str = "max-new-tokens";',
           "fn all(asked: Option<u64>, threads: u64) -> u64 { asked.map_or(threads, |count| count) }",
           "fn most(context: Option<u64>) -> u64 { context.unwrap_or(u64::MAX).max(EIGHT) }",
           'fn given(asked: &Asked) -> bool { match asked.count("context") { Some(_) => true, None => false } }',
           'fn fill(asked: &mut Request<\'_>, file: u64) { let _ = asked.set("context", Value::Count(file)); }',
           "fn same(context: usize) -> Options { Options { context, threads: 0 } }"],
    WORKER: ["// context ?? 512", "const same = (context) => context === 512 || context <= 4096;",
             "const given = (asked) => ({ context: asked.context, threads: 0 });",
             "const fill = (asked, file) => { asked.context ??= file.context; };",
             "const length = (asked, file) => asked.context === undefined ? file.context : asked.context;"],
}
COPIED = ("crates", "web", "scripts")
LEFT_OUT = shutil.ignore_patterns("node_modules", "target", "__pycache__")


def folder():
    """A folder of its own for a case, removed when the tests end."""
    root = pathlib.Path(tempfile.mkdtemp())
    atexit.register(shutil.rmtree, root, ignore_errors=True)
    return root


def tree(files):
    root = folder()
    for name, source in files.items():
        (root / "watched" / name).parent.mkdir(parents=True, exist_ok=True)
        (root / "watched" / name).write_text(source, encoding="utf-8")
    return root


def copied():
    """The code of the repository in a folder of its own."""
    root = folder()
    for part in COPIED:
        shutil.copytree(literals.ROOT / part, root / part, ignore=LEFT_OUT)
    return root


def judged(root):
    """What the command itself says of that code: whether it passes, and its diagnostic."""
    run = [sys.executable, "-B", str(root / "scripts" / SCRIPT.name)]
    gave = subprocess.run(run, capture_output=True, text=True)
    return gave.returncode == 0, gave.stderr


def bdd_e27_literals_seen():
    for name, source, line, written in REFUSED:
        count, faults = literals.check(tree({name: source}), WATCHED, {})
        assert (count, faults) == (1, [f"watched/{name}:{line}: {written}"]), (name, faults)
    count, faults = literals.check(tree(ACCEPTED), WATCHED, {})
    assert faults == [] and count == len(ACCEPTED) - 1, faults  # the settings file is not code
    root = copied()  # the command itself fails and names the file, the line and the value
    bench = root / literals.WATCHED[0]
    bench.mkdir(parents=True)
    (bench / "new.py").write_text("LIMIT = 512\n")
    assert judged(root) == (True, ""), judged(root)
    (bench / "new.py").write_text("\nlimit = 512\n")
    passed, diagnostic = judged(root)
    assert not passed and f"{literals.WATCHED[0]}/new.py:2: 512" in diagnostic, diagnostic


def bdd_e28_literals_coverage():
    root = tree({"old.py": "LIMIT = 512\n"})
    assert literals.check(root, WATCHED, {}) == (1, [])
    (root / "watched" / "deep" / "er").mkdir(parents=True)
    (root / "watched" / "deep" / "er" / "new.rs").write_text("fn f() -> u32 { 512 }\n")
    assert literals.check(root, WATCHED, {}) == (2, ["watched/deep/er/new.rs:1: 512"])
    named = {"watched/deep/er/new.rs": "generated table, checked by its own test"}
    assert literals.check(root, WATCHED, named) == (1, [])
    for wrong in ({"watched/deep/er/new.rs": " "}, {"watched/deep/*": "a whole directory"}):
        assert literals.check(root, WATCHED, wrong)[1], wrong
    (root / "watched" / "deep" / "er" / "new.rs").unlink()
    assert "not watched any more" in literals.check(root, WATCHED, named)[1][0]
    count, faults = literals.check()  # the repository itself, as configured
    assert faults == [] and count and all((literals.ROOT / path).exists() for path in literals.WATCHED)
    assert all(str(reason).strip() for reason in literals.EXEMPT.values())


def bdd_n08_no_model_value():
    root = copied()
    for name, line in CAPACITIES:  # written again, each one fails the check, which names it
        place = root / name
        kept = place.read_text(encoding="utf-8")
        place.write_text(kept + line + "\n", encoding="utf-8")
        passed, diagnostic = judged(root)
        fault = f"{name}:{kept.count(chr(10)) + 1}: {line[:-1]}"
        assert not passed and f"  {fault}" in diagnostic.splitlines(), (fault, diagnostic)
        place.write_text(kept, encoding="utf-8")
    assert literals.check()[1] == []  # no number outside a named constant
    read, faults = model_constants.check()
    assert faults == []  # and none in a constant that the list does not explain
    serving = [path.relative_to(literals.ROOT).as_posix()
               for path in literals.watched_files(literals.ROOT, model_constants.WATCHED)]
    serving = [name for name in serving if name not in literals.EXEMPT]
    assert len(serving) == read and {name for name, _ in CAPACITIES} <= set(serving)
    for name in serving:
        source = (literals.ROOT / name).read_text(encoding="utf-8")
        assert OLD_BOUND not in source, name  # the bound of before is written nowhere
        place = folder() / name  # a number planted there fails the check, which names it
        place.parent.mkdir(parents=True)
        place.write_text(source + PLANTED, encoding="utf-8")
        line, root = source.count("\n") + PLANTED_LINE, place.parents[len(pathlib.PurePath(name).parts) - 1]
        assert literals.check(root, (name,), {}) == (1, [f"{name}:{line}: {OLD_BOUND}"]), name


def the_path_of_a_graphics_card_is_watched():
    """A size written in the crate that plans a card, or in a shader, makes the command fail."""
    root = copied()
    for name, line, written in CARD:
        place = root / name
        kept = place.read_text(encoding="utf-8") if place.exists() else ""
        place.write_text(kept + line + "\n", encoding="utf-8")
        passed, diagnostic = judged(root)
        fault = f"{name}:{kept.count(chr(10)) + 1}: {written}"
        assert not passed and f"  {fault}" in diagnostic.splitlines(), (fault, diagnostic)
        place.write_text(kept, encoding="utf-8")
    assert judged(root) == (True, ""), judged(root)


def the_list_of_constants_follows_the_code():
    """A constant that the list does not explain, a reason that says nothing, a line too many."""
    (name, listed), *others = model_constants.ALLOWED.items()
    (constant, reason), *more = listed.items()
    unlisted = model_constants.check(allowed=dict(others, **{name: dict(more)}))[1]
    assert len(unlisted) == 1 and unlisted[0].startswith(f"{name}:") and constant in unlisted[0], unlisted
    for wrong, said in (({constant: " "}, f"listed without a reason: {name}: {constant}"),
                        ({"GONE": reason}, f"listed, and written there no more: {name}: GONE")):
        faults = model_constants.check(allowed=dict(others, **{name: {**listed, **wrong}}))[1]
        assert faults == [said], faults


def bdd_n11_no_default_outside_config():
    root = copied()
    assert judged(root) == (True, ""), judged(root)
    for name, lines in NO_DEFAULT.items():
        place = root / name
        kept = place.read_text(encoding="utf-8")
        place.write_text(kept + "\n".join(lines) + "\n", encoding="utf-8")
        assert judged(root) == (True, ""), judged(root)
        place.write_text(kept, encoding="utf-8")
    for name, line, said in DEFAULTS:  # each one fails the check, which names it
        place = root / name
        kept = place.read_text(encoding="utf-8")
        place.write_text(kept + line + "\n", encoding="utf-8")
        passed, diagnostic = judged(root)
        fault = f"{name}:{kept.count(chr(10)) + 1}: {said}"
        assert not passed and f"  {fault}" in diagnostic.splitlines(), (fault, diagnostic)
        place.write_text(kept, encoding="utf-8")
    # A default that the check knows, and that its slice has removed, leaves the list too.
    name, known = "web/standalone/page.mjs", "CONTEXT = 512"
    place = root / name
    kept = place.read_text(encoding="utf-8")
    assert kept.count(known) == 1
    place.write_text(kept.replace(known, "CONTEXT = 0"), encoding="utf-8")
    passed, diagnostic = judged(root)
    assert not passed and f"written there no more: {name}: {known}" in diagnostic, diagnostic


if __name__ == "__main__":
    for name, test in sorted(globals().items()):
        if name.startswith(("bdd_", "the_")):
            test()
    print("Literals check: every way to write a number is seen, new files are watched, the "
          "1.7B command and web module hold no value of its model, and a default planted in the "
          "core, the command line, the web module or a page is named.")
