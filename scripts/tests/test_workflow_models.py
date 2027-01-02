"""No workflow that starts by itself runs a model.

A hosted runner is a small machine: a job that takes a model through its blocks is slow
there, and one stopped at its limit on a slow runner. The owner, on 2026-12-30: the
hosted checks are not made for inference. So a workflow that starts on a push, on a pull
request or at a set time runs no model, and a workflow that runs one starts by hand
only. This test reads every workflow of .github/workflows as text, with no YAML library,
and each script of ci/ that a step calls, with those that such a script calls there.

A step runs a model when it names one of these:

- a script that fetches the weights of a real file, or the reference runtime that
  computes with them;
- the page used in Chrome, which downloads the real file and talks to it;
- a Rust test asked with `--ignored`: the tests that a default run leaves out are those
  that need a real file;
- a Python reference that takes a small model through its blocks, or the test of one.

Not counted: the Rust tests of the engine in a default run, which compute models of a
few hundred values built in memory and are the tests of the engine itself, and the
directory of a hybrid file, which is read and not computed.

Then it alters the text to see each rule refuse: a workflow by hand given another start,
each of these steps given to a workflow that starts by itself, a workflow left with no
start at all. A line of comment that names a script is not a step.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"
CALLED = re.compile(r"\bci/[\w./-]+\.sh\b")
BY_HAND = "workflow_dispatch"
OTHER_STARTS = ("push", "pull_request", "schedule")
REAL = "fetches the weights of a real file"
SMALL = "takes a small model through its blocks in Python"
RUNS_A_MODEL = {
    "scripts/fetch_pinned_model.sh": REAL,
    "research/edge/probe.sh": REAL,
    "scripts/fetch_reference_runtime.sh": "fetches the reference runtime, built to compute with a real file",
    "web/tests/site-browser.mjs": "uses the page in Chrome with the real file",
    "-- --ignored": "asks for the Rust tests that need a real file",
    "scripts/model_block.py": SMALL,
    "scripts/tests/test_model_block.py": SMALL,
    "scripts/model_session.py": SMALL,
    "scripts/generation_scores.py": SMALL,
    "scripts/tests/test_model_session.py": SMALL,
    "scripts/hybrid_records.py": SMALL,
    "scripts/tests/test_hybrid_reference.py": SMALL,
}
# The tests of the command line, of the native measures and of every score need the real
# file: the workflow of the real model keeps them.
KEPT_ON_THE_REAL_FILE = ("--test pinned", "--test generation", "--test model_logits")


def starts(text):
    """The events that start a workflow, in the order of the file."""
    head = re.search(r"^on:[ \t]*(.*)$", text, re.MULTILINE)
    assert head, "a workflow has no `on:` key"
    if head.group(1):
        return re.findall(r"[a-z_]+", head.group(1))
    found = []
    for line in text[head.end():].splitlines():
        if line and not line[0].isspace() and not line.startswith("#"):
            break
        found += re.findall(r"^  ([a-z_]+):", line)
    return found


def code(text):
    """The lines of a text that are no comment, as one, the continued ones joined."""
    lines = (line.rstrip("\\") for line in text.splitlines() if not line.lstrip().startswith("#"))
    return re.sub(r"\s+", " ", " ".join(lines))


def script(name):
    return (ROOT / name).read_text(encoding="utf-8")


def run(text, read=script):
    """What the steps of a workflow name that runs a model, in themselves or in a script of ci/."""
    said_by = [code(text.partition("\njobs:")[2])]
    seen = set()
    for steps in said_by:  # grows while it is read: a script may call another one
        for name in CALLED.findall(steps):
            if name not in seen:
                seen.add(name)
                said_by.append(code(read(name)))
    return [name for name in RUNS_A_MODEL if any(name in steps for steps in said_by)]


def said(event, name):
    return f"starts on {event} and runs a model: {name} {RUNS_A_MODEL[name]}"


def problems_of(text):
    events = starts(text)
    if not events:
        return ["nothing starts it"]
    return [said(event, name) for event in events if event != BY_HAND for name in run(text)]


def step(name):
    return f"      - run: {'cargo test --test model ' if name.startswith('--') else 'bash '}{name}\n"


texts = {file.name: file.read_text(encoding="utf-8") for file in sorted(WORKFLOWS.glob("*.yml"))}
problems = [f"{name}, as committed: {found}" for name, text in texts.items() for found in problems_of(text)]
assert not problems, "\n".join([f"{len(problems)} problems"] + problems)

by_hand = [name for name, text in texts.items() if run(text)]
alone = [name for name in texts if name not in by_hand]
# The workflows are read: the core one starts by itself, the two of the real file run it,
# and every step that this test knows is named by a committed workflow.
assert "ci.yml" in alone and {"model.yml", "reference.yml"} <= set(by_hand), (alone, by_hand)
unused = [name for name in RUNS_A_MODEL if not any(name in run(texts[workflow]) for workflow in by_hand)]
assert not unused, f"no workflow names {unused}"
for test in KEPT_ON_THE_REAL_FILE:
    assert test in texts["model.yml"], f"the workflow of the real model no longer runs {test}"

cases = 0


def must(what, altered, expected):
    global cases
    cases += 1
    found = problems_of(altered)
    if found != expected:
        problems.append(f"{what}: expected {expected}, got {found}")


for name in by_hand:
    text = texts[name]
    assert starts(text) == [BY_HAND] and text.count(f"on:\n  {BY_HAND}:\n") == 1, name
    for event in OTHER_STARTS:
        must(f"{name} given a start on {event}", text.replace("on:\n", f"on:\n  {event}:\n", 1),
             [said(event, model) for model in run(text)])
    must(f"{name} left with no start", text.replace(f"  {BY_HAND}:\n", "", 1), ["nothing starts it"])
for name in alone:
    text = texts[name]
    others = [event for event in starts(text) if event != BY_HAND]
    assert others and text.endswith("\n"), f"{name} starts by hand only and runs no model"
    for model in RUNS_A_MODEL:
        must(f"{name} given a step that names {model}", text + step(model), [said(event, model) for event in others])
    must(f"{name} given a comment that names a script", text + "      # bash scripts/fetch_pinned_model.sh\n", [])

# A script of ci/ is read, and the one that it calls; its comments are not steps.
behind = {"ci/a.sh": "# scripts/model_block.py\nci/b.sh\n", "ci/b.sh": "bash \\\n  scripts/fetch_pinned_model.sh\n"}
assert run("on: push\njobs:\n      - run: ci/a.sh\n", behind.__getitem__) == ["scripts/fetch_pinned_model.sh"]

# The starts written on the line of the key are read too.
assert starts("on: push\njobs:\n") == ["push"]
assert starts("on: [push, workflow_dispatch]\njobs:\n") == ["push", BY_HAND]
assert problems_of("on: [push, workflow_dispatch]\njobs:\n" + step("scripts/fetch_pinned_model.sh")) == [
    said("push", "scripts/fetch_pinned_model.sh")]
assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print(f"{len(alone)} workflows start by themselves and run no model: {', '.join(alone)}.\n"
      f"{len(by_hand)} run a model and start by hand only: {', '.join(by_hand)}.\n"
      f"{cases} altered workflows held to the rule.")
