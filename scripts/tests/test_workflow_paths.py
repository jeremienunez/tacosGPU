"""The workflows that start on some paths only start when what their steps run changes.

.github/workflows/model.yml fetches the 248 MB model, and reference.yml builds llama.cpp
as well, only when some paths change. Each lists them twice: for a push to main and for a
pull request. A file that a step runs and that is in neither list can change without the
workflow running. This test reads each workflow as text, with no YAML library:

- the two lists are the same, in the same order;
- every path of a list exists; a path with a `*` names at least one file;
- every script that a step names, and the file of every Rust test that a step runs,
  is in both lists;
- for model.yml, so are the two files that the review of pull request 24 found missing,
  and the two that the review of pull request 27 named;
- for reference.yml, so are the modules of this repository that its scripts import, in
  chain, the files that its Rust tests take in with `#[path]`, in chain, and the
  stand-in that one of its script tests runs as a program.

Then it alters the text to see each of these refused. The other modules that the scripts
of model.yml import in chain are not required here: docs/BLOCK.md says so in its limits.
"""
import re
from fnmatch import fnmatchcase
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"
ITEM = "      - "
# block_reference.py reads the configuration and compares the records through
# model_weights.py, and its test is run by the workflow on the files of BitGPU.
# block_reference.py and session_reference.py write the records that B07 and S08 read:
# each takes the words of its values from operator_float32.py and the fields of its
# lines from operator_oracle.py.
NAMED_BY_REVIEW = ["scripts/tests/test_block_reference.py", "scripts/model_weights.py",
                   "scripts/operator_float32.py", "scripts/operator_oracle.py"]
CLI = ["Cargo.toml", "Cargo.lock", "crates/tacosgpu-cli/Cargo.toml"]
CLI += sorted(path.relative_to(ROOT).as_posix() for path in (ROOT / "crates/tacosgpu-cli/src").rglob("*.rs"))
LOGITS = ["fixtures/bonsai-1.7b/scalar_logits.tsv"]
LOGITS += sorted(path.relative_to(ROOT).as_posix() for path in
                 (ROOT / "crates/tacosgpu-core/tests/support/logits").glob("*.rs"))
# test_reference_chat.py, which reference.yml runs, starts this file as a program: no
# import names it.
RUN_AS_A_PROGRAM = ["scripts/tests/stand_in_chat.py"]


def path_lists(text):
    """The paths under each `paths:` key of the triggers, in the order of the file."""
    lists, current = [], None
    for line in text.split("\njobs:")[0].splitlines():
        if line.strip() == "paths:":
            current = []
            lists.append(current)
        elif current is not None and line.startswith(ITEM):
            current.append(line[len(ITEM):].strip())
        else:
            current = None
    return lists


def covered(name, paths):
    """Whether a path of a list is this file, a folder above it, or a pattern for its name."""
    return any(name == path or (path.endswith("/**") and name.startswith(path[:-2]))
               or ("*" in path and "/" not in name[len(path.rpartition("/")[0]) + 1:] and fnmatchcase(name, path))
               for path in paths)


def exists(path, root):
    if path.endswith("/**"):
        return (root / path[:-3]).is_dir()
    return any(root.glob(path)) if "*" in path else (root / path).exists()


def run_by(text):
    """The scripts that the steps name, and the file of each Rust test that they run."""
    steps = text.partition("\njobs:")[2]
    scripts = set(re.findall(r"scripts/[\w/-]+\.(?:py|sh|mjs)\b", steps))
    # Cargo names the crate with -p and may wrap --test onto the next line.
    pairs = re.findall(r"(?:-p|--package)\s+([\w-]+)(?:\s+--features\s+\S+)?\s+--test\s+([\w-]+)", steps)
    assert len(pairs) == len(re.findall(r"--test\s+", steps)), "cannot identify the crate of a test"
    tests = {f"crates/{package}/tests/{name}.rs" for package, name in pairs}
    return sorted(scripts), sorted(tests)


def taken_in(names, root):
    """The modules of scripts/ that these scripts import and the files that these Rust
    tests take in with `#[path]`, in chain, but the names themselves."""
    found, left = set(), list(names)
    while left:
        name = left.pop()
        file = root / name
        text = file.read_text(encoding="utf-8") if file.is_file() else ""
        if name.endswith(".py"):
            modules = re.findall(r"^(?:import|from) (\w+)", text, re.MULTILINE)
            more = [f"scripts/{module}.py" for module in modules if (root / "scripts" / f"{module}.py").is_file()]
        else:
            folder = name.rpartition("/")[0]
            more = [f"{folder}/{path}" for path in re.findall(r'^#\[path = "([\w/.]+)"\]', text, re.MULTILINE)]
        for other in more:
            if other not in found and other not in names:
                found.add(other)
                left.append(other)
    return sorted(found)


def required(text, named, chain, root=ROOT):
    """Every file that both lists of a workflow must hold."""
    scripts, tests = run_by(text)
    more = [name for name in named if name not in scripts]
    return scripts + tests + more + (taken_in(scripts + tests, root) if chain else [])


def problems_of(text, named, chain, root=ROOT):
    lists = path_lists(text)
    if len(lists) != 2:
        return [f"{len(lists)} lists of paths: one for a push and one for a pull request are expected"]
    push, pull = lists
    found = []
    if push != pull:
        apart = sorted(set(push) ^ set(pull))
        found.append("the two lists differ: " + (", ".join(apart) if apart else "the same paths in another order"))
    found += [f"{path} is listed and does not exist" for path in sorted(set(push + pull)) if not exists(path, root)]
    scripts, tests = run_by(text)
    if not scripts or not tests:
        found.append(f"the steps name {len(scripts)} scripts and {len(tests)} Rust tests: the workflow is not read")
    for name in required(text, named, chain, root):
        found += [f"{name} is not in the paths of a {event}"
                  for event, paths in (("push", push), ("pull request", pull)) if not covered(name, paths)]
    return found


def without(text, path, lists=(0, 1)):
    """The workflow with one path taken out of the given lists."""
    parts = text.split(f"{ITEM}{path}\n")
    assert len(parts) == 3, f"{path}: listed {len(parts) - 1} times"
    kept = [f"{ITEM}{path}\n" if place not in lists else "" for place in (0, 1)]
    return parts[0] + kept[0] + parts[1] + kept[1] + parts[2]


def held(name, named, chain, problems):
    """Check a committed workflow, then altered ones. Gives what the last line says of it."""
    text = (WORKFLOWS / name).read_text(encoding="utf-8")
    before = len(problems)
    problems += [f"{name}, as committed: {found}" for found in problems_of(text, named, chain)]
    lists = path_lists(text)
    listed = lists[0] if lists else []
    needed = required(text, named, chain)
    cases = 0
    if len(problems) > before:
        return f"{name}: not held"

    def must(what, altered, expected):
        found = problems_of(altered, named, chain)
        if found != expected:
            problems.append(f"{name}, {what}: expected {expected}, got {found}")

    # The path that covers each required file: out of both lists, every file that only it
    # covers is named twice; out of one list, the lists differ too.
    for path in listed:
        lost = [file for file in needed if covered(file, [path]) and not covered(file, [p for p in listed if p != path])]
        if lost:
            cases += 3
            must(f"{path} out of both lists", without(text, path),
                 [f"{file} is not in the paths of a {event}" for file in lost for event in ("push", "pull request")])
            for place, event in enumerate(("push", "pull request")):
                must(f"{path} out of the list of a {event}", without(text, path, (place,)),
                     [f"the two lists differ: {path}"] + [f"{file} is not in the paths of a {event}" for file in lost])
        else:
            # Every other path: out of one list only, the lists differ.
            cases += 1
            must(f"{path} out of the list of a pull request", without(text, path, (1,)), [f"the two lists differ: {path}"])
    first, second = listed[0], listed[1]
    swapped = text.replace(f"{ITEM}{first}\n{ITEM}{second}\n", f"{ITEM}{second}\n{ITEM}{first}\n", 1)
    must("two paths of one list exchanged", swapped, ["the two lists differ: the same paths in another order"])
    for gone in ("scripts/no_such_script.py", "scripts/no_such_*.py", "no_such_folder/**"):
        must(f"the path {gone}, which does not exist", text.replace(f"{ITEM}{first}\n", f"{ITEM}{first}\n{ITEM}{gone}\n"),
             [f"{gone} is listed and does not exist"])
    must("a workflow with one list", text.replace("    paths:\n", "    other:\n", 1),
         ["1 lists of paths: one for a push and one for a pull request are expected"])
    stepless = text.partition("\njobs:")[0] + "\njobs:\n"
    must("a workflow whose steps name nothing", stepless,
         ["the steps name 0 scripts and 0 Rust tests: the workflow is not read"])
    scripts, tests = run_by(text)
    return (f"{name}: two identical lists of {len(listed)} paths, each one existing; the {len(scripts)} scripts and "
            f"the {len(tests)} Rust tests that its steps run are in both, as is every other file required of it "
            f"({len(needed) - len(scripts) - len(tests)}); {cases + 6} altered workflows refused.")


problems = []
said = [held("model.yml", NAMED_BY_REVIEW + CLI + LOGITS, False, problems),
        held("reference.yml", RUN_AS_A_PROGRAM, True, problems)]
model_tests = run_by((WORKFLOWS / "model.yml").read_text())[1]
assert "crates/tacosgpu-cli/tests/pinned.rs" in model_tests
assert "crates/tacosgpu-bench/tests/generation.rs" in model_tests
assert "crates/tacosgpu-core/tests/model_logits.rs" in model_tests
# A pattern covers the files of its folder that it names, and no file of a folder below.
assert covered("scripts/reference_rows.py", ["scripts/reference_*.py"])
assert not covered("scripts/tests/reference_rows.py", ["scripts/*.py"])
assert not covered("scripts/vocabulary_file.py", ["scripts/reference_*.py"])
assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print("\n".join(said))
