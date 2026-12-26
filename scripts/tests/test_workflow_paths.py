"""The workflow of the real model starts when what its steps run changes.

.github/workflows/model.yml fetches the 248 MB model only when some paths change. It
lists them twice: for a push to main and for a pull request. A file that a step runs
and that is in neither list can change without the workflow running. This test reads
the workflow as text, with no YAML library:

- the two lists are the same, in the same order;
- every path of a list exists;
- every script that a step names, and the file of every Rust test that a step runs,
  is in both lists;
- so are the two files that the review of pull request 24 found missing.

Then it alters the text to see each of these refused. The modules that the scripts
import in chain are not required here: docs/BLOCK.md says so in its limits.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "model.yml"
ITEM = "      - "
# block_reference.py reads the configuration and compares the records through
# model_weights.py, and its test is run by the workflow on the files of BitGPU.
NAMED_BY_REVIEW = ("scripts/tests/test_block_reference.py", "scripts/model_weights.py")
TESTS = "crates/tacosgpu-core/tests/"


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
    return any(name == path or (path.endswith("/**") and name.startswith(path[:-2])) for path in paths)


def run_by(text):
    """The scripts that the steps name, and the file of each Rust test that they run."""
    steps = text.partition("\njobs:")[2]
    scripts = set(re.findall(r"scripts/[\w/.-]+", steps))
    tests = {f"{TESTS}{name}.rs" for name in re.findall(r"--test (\w+)", steps)}
    return sorted(scripts), sorted(tests)


def problems_of(text, root=ROOT):
    lists = path_lists(text)
    if len(lists) != 2:
        return [f"{len(lists)} lists of paths: one for a push and one for a pull request are expected"]
    push, pull = lists
    found = []
    if push != pull:
        apart = sorted(set(push) ^ set(pull))
        found.append("the two lists differ: " + (", ".join(apart) if apart else "the same paths in another order"))
    for path in sorted(set(push + pull)):
        if not (root / path[:-3] if path.endswith("/**") else root / path).exists():
            found.append(f"{path} is listed and does not exist")
    scripts, tests = run_by(text)
    if not scripts or not tests:
        found.append(f"the steps name {len(scripts)} scripts and {len(tests)} Rust tests: the workflow is not read")
    for name in scripts + tests + [name for name in NAMED_BY_REVIEW if name not in scripts]:
        found += [f"{name} is not in the paths of a {event}"
                  for event, paths in (("push", push), ("pull request", pull)) if not covered(name, paths)]
    return found


def without(text, path, lists=(0, 1)):
    """The workflow with one path taken out of the given lists."""
    parts = text.split(f"{ITEM}{path}\n")
    assert len(parts) == 3, f"{path}: listed {len(parts) - 1} times"
    kept = [f"{ITEM}{path}\n" if place not in lists else "" for place in (0, 1)]
    return parts[0] + kept[0] + parts[1] + kept[1] + parts[2]


text = WORKFLOW.read_text(encoding="utf-8")
problems = [f"the committed workflow: {found}" for found in problems_of(text)]
scripts, tests = run_by(text)
listed = path_lists(text)[0] if path_lists(text) else []


def must(what, altered, expected):
    found = problems_of(altered)
    if found != expected:
        problems.append(f"{what}: expected {expected}, got {found}")


cases = 0
if not problems:
    # Each script and each Rust test that a step runs, and the two files of the review:
    # out of both lists, each is named twice; out of one list, the lists differ too.
    for name in scripts + tests + [name for name in NAMED_BY_REVIEW if name not in scripts]:
        cases += 3
        must(f"{name} out of both lists", without(text, name),
             [f"{name} is not in the paths of a push", f"{name} is not in the paths of a pull request"])
        for place, event in enumerate(("push", "pull request")):
            must(f"{name} out of the list of a {event}", without(text, name, (place,)),
                 [f"the two lists differ: {name}", f"{name} is not in the paths of a {event}"])
    # Every other path: out of one list only, the lists differ.
    for path in listed:
        if not any(path == name for name in scripts + tests + list(NAMED_BY_REVIEW)):
            cases += 1
            must(f"{path} out of the list of a pull request", without(text, path, (1,)), [f"the two lists differ: {path}"])
    first, second = listed[0], listed[1]
    swapped = text.replace(f"{ITEM}{first}\n{ITEM}{second}\n", f"{ITEM}{second}\n{ITEM}{first}\n", 1)
    must("two paths of one list exchanged", swapped, ["the two lists differ: the same paths in another order"])
    gone = "scripts/no_such_script.py"
    must("a path that does not exist", text.replace(f"{ITEM}{first}\n", f"{ITEM}{first}\n{ITEM}{gone}\n"),
         [f"{gone} is listed and does not exist"])
    must("a workflow with one list", text.replace("    paths:\n", "    other:\n", 1),
         ["1 lists of paths: one for a push and one for a pull request are expected"])
    stepless = text.partition("\njobs:")[0] + "\njobs:\n"
    must("a workflow whose steps name nothing", stepless,
         ["the steps name 0 scripts and 0 Rust tests: the workflow is not read"])
    cases += 4

assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print(f"model.yml: two identical lists of {len(listed)} paths, each one existing; the {len(scripts)} scripts and "
      f"the {len(tests)} Rust tests that its steps run are in both, and so are the 2 files of the review of pull "
      f"request 24; {cases} altered workflows refused.")
