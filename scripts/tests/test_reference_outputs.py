"""reference_outputs.py accepts what it recorded and refuses what differs.

No model and no llama.cpp: stand_in_runtime.py takes the place of
reference_run, and an environment variable makes it misbehave in one chosen way.
"""
import json
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPT = Path(__file__).resolve().parents[1] / "reference_outputs.py"
STAND_IN = Path(__file__).resolve().parent / "stand_in_runtime.py"
PROMPTS = {"prompts": [
    {"name": "first", "special": False, "new_tokens": 3, "text": "abcd"},
    {"name": "second", "special": True, "new_tokens": 2, "text": "é\n"},
    {"name": "cut-only", "special": True, "text": "xyz"},
]}


def run(work, *options, fault=""):
    command = [sys.executable, str(SCRIPT), str(work / "stand-in"), str(work / "model.gguf"),
               "--prompts", str(work / "prompts.json"), *options]
    return subprocess.run(command, capture_output=True, text=True,
                          env={**os.environ, "STAND_IN_FAULT": fault})


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    (work / "stand-in").symlink_to(STAND_IN)
    (work / "model.gguf").write_bytes(b"not a model")
    (work / "prompts.json").write_text(json.dumps(PROMPTS), encoding="utf-8")
    recorded = work / "recorded.tsv"

    written = run(work, "--write", str(recorded))
    assert written.returncode == 0, written.stderr
    lines = [line for line in recorded.read_text(encoding="utf-8").splitlines()
             if not line.startswith("#")]
    kinds = [line.split("\t")[0] for line in lines]
    assert kinds.count("tokens") == 3 and kinds.count("added") == 2, kinds
    assert kinds.count("row") == (4 + 3) + (3 + 2) and kinds.count("digest") == 2, kinds
    assert "tokens\tcut-only\tspecial\t3\t1120 1121 1122" in lines, lines
    assert "tokens\tfirst\tplain\t4\t97 98 99 100" in lines, lines

    # The same computation is accepted, to the last digit or within the tolerance.
    for options in (["--exact"], []):
        again = run(work, "--check", str(recorded), *options)
        assert again.returncode == 0 and "reproduced" in again.stdout, (options, again)
    # Both actions in one run: the fresh file is written, then compared.
    both = run(work, "--write", str(work / "fresh.tsv"), "--check", str(recorded), "--exact")
    assert both.returncode == 0 and (work / "fresh.tsv").read_bytes() == recorded.read_bytes()

    # A continuation that the runtime ends itself: the end token is a choice like the others.
    ended = run(work, "--write", str(work / "ended.tsv"), fault="ends early")
    assert ended.returncode == 0, ended.stderr
    assert "added\tfirst\tend token " in (work / "ended.tsv").read_text(encoding="utf-8")

    # The full logits can be kept, in a new directory only: nothing is overwritten.
    kept = run(work, "--check", str(recorded), "--keep", str(work / "kept"))
    assert kept.returncode == 0 and (work / "kept" / "first" / "out.logits").is_file(), kept
    again = run(work, "--check", str(recorded), "--keep", str(work / "kept"))
    assert again.returncode != 0 and "already there" in again.stderr, again

    # Logits moved by less than the tolerance: accepted, but not as identical.
    near = run(work, "--check", str(recorded), fault="tilt 0.2")
    assert near.returncode == 0 and "0 of 2 prompts identical" in near.stdout, near
    assert run(work, "--check", str(recorded), "--exact", fault="tilt 0.2").returncode != 0

    # What must be refused, and the words that say why.
    refusals = [
        ("tilt 0.8", ["--check"], "differences over"),
        # Each logit within the tolerance, but all moved the same way: the mean says so.
        ("shift 0.2", ["--check"], "mean: "),
        ("spike", ["--check"], "highest logit on token 7"),
        ("other tokens", ["--check"], "'tokens' lines differ"),
        ("short", ["--check"], "no logits for position"),
        ("crash", ["--check"], "asked to fail"),
        ("close race", ["--write"], "leads by"),
        ("wrong end", ["--write"], "the row says"),
    ]
    for fault, action, words in refusals:
        target = recorded if action == ["--check"] else work / "never-written.tsv"
        result = run(work, *action, str(target), fault=fault)
        assert result.returncode != 0 and words in result.stderr, (fault, result)
    assert not (work / "never-written.tsv").exists()

    # A logit that is not a finite number is never recorded and never accepted,
    # wherever it sits: after the first token, in the middle, after the last.
    non_finite = [f"non-finite {value} {where}" for value in ("nan", "inf", "-inf")
                  for where in ("first", "middle", "last")]
    for fault in non_finite:
        invalid = work / "invalid.tsv"
        for action, target in ((["--write"], invalid), (["--check"], recorded),
                               (["--exact", "--check"], recorded)):
            result = run(work, *action, str(target), fault=fault)
            assert result.returncode != 0 and "non-finite logits" in result.stderr, (
                fault, action, result.returncode, result.stdout, result.stderr[-300:])
        assert not invalid.exists(), (fault, "an invalid reference was written")

    # A recorded value edited by hand is refused too.
    edited = work / "edited.tsv"
    text = recorded.read_text(encoding="utf-8")
    assert text.count(":9 ") >= 1
    edited.write_text(text.replace(":9 ", ":10 ", 1), encoding="utf-8")
    result = run(work, "--check", str(edited))
    assert result.returncode != 0 and "instead of 10" in result.stderr, result

print(f"reference_outputs.py: identical and near outputs accepted, "
      f"{len(refusals) + 1} kinds of difference and {len(non_finite)} non-finite logits refused.")
