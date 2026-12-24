"""reference_upstream.py accepts upstream programs that agree and refuses the others.

No model and no llama.cpp: stand_in_runtime.py plays reference_run,
llama-tokenize and llama-debug. An environment variable makes one of the two
upstream stand-ins give other token ids, or other logits.
"""
import json
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
STAND_IN = Path(__file__).resolve().parent / "stand_in_runtime.py"
PROMPTS = {"prompts": [
    {"name": "plain", "special": False, "new_tokens": 2, "text": "abcd"},
    {"name": "conversation", "special": True, "new_tokens": 2, "text": "é\n"},
    {"name": "cut-only", "special": False, "text": "xyz\n"},
]}


def limit_memory():
    import resource
    limit = 48 * 1024 * 1024
    resource.setrlimit(resource.RLIMIT_AS, (limit, limit))


def run(script, *arguments, fault="", preexec_fn=None):
    return subprocess.run([sys.executable, str(SCRIPTS / script), *map(str, arguments)],
                          capture_output=True, text=True, preexec_fn=preexec_fn,
                          env={**os.environ, "STAND_IN_UPSTREAM_FAULT": fault})


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    (work / "build" / "bin").mkdir(parents=True)
    for program in ("reference_run", "bin/llama-tokenize", "bin/llama-debug"):
        (work / "build" / program).symlink_to(STAND_IN)
    (work / "model.gguf").write_bytes(b"not a model")
    (work / "prompts.json").write_text(json.dumps(PROMPTS), encoding="utf-8")
    written = run("reference_outputs.py", work / "build" / "reference_run", work / "model.gguf",
                  "--prompts", work / "prompts.json", "--write", work / "outputs.tsv",
                  "--keep", work / "kept")
    assert written.returncode == 0, written.stderr

    def check(fault="", preexec_fn=None):
        return run("reference_upstream.py", work / "build", work / "model.gguf", work / "kept",
                   "--prompts", work / "prompts.json", fault=fault, preexec_fn=preexec_fn)

    agreed = check()
    assert agreed.returncode == 0, agreed.stderr
    assert "same token ids on 3 prompts" in agreed.stdout, agreed.stdout
    assert "last token of 1 plain prompts" in agreed.stdout, agreed.stdout
    assert "by 0.125 at most" in agreed.stdout, agreed.stdout  # the stand-in's default settings

    for fault, words in [("other tokens", "llama-tokenize gives"),
                         ("other logits", "disagree on the last token")]:
        refused = check(fault)
        assert refused.returncode != 0 and words in refused.stderr, (fault, refused)

    # Same UTF-8 prefix, then one extra byte. On Linux also use a sparse
    # file larger than the child's address space to catch an unbounded read.
    kept = work / "kept" / "conversation" / "prompt.txt"
    original = kept.read_bytes()
    cases = [(len(original) + 1, None)]
    if sys.platform == "linux":
        cases.append((64 * 1024 * 1024, limit_memory))
    for size, limit in cases:
        with kept.open("r+b") as stream:
            stream.truncate(size)
        refused = check(fault="other tokens", preexec_fn=limit)
        assert refused.returncode != 0, refused
        assert "conversation: stale prompt in kept directory" in refused.stderr, refused
        assert "llama-tokenize" not in refused.stderr, refused
    kept.write_bytes(original)

    # A prompt whose text changed since the kept run, under the same name: the
    # kept directory is stale. Said before any upstream program runs, even for
    # the last prompt of the list and even when an upstream program would fail.
    for position in (0, -1):
        changed = json.loads(json.dumps(PROMPTS))
        changed["prompts"][position]["text"] = "wxyz"
        (work / "prompts.json").write_text(json.dumps(changed), encoding="utf-8")
        refused = check(fault="other tokens")
        name = changed["prompts"][position]["name"]
        assert refused.returncode != 0, (name, refused)
        assert f"{name}: stale prompt in kept directory" in refused.stderr, (name, refused)
        assert "llama-tokenize" not in refused.stderr, (name, refused)

    # A plain evaluated prompt that ends with a line break cannot be checked: say so.
    PROMPTS["prompts"][0]["text"] = "abcd\n"
    (work / "prompts.json").write_text(json.dumps(PROMPTS), encoding="utf-8")
    kept_again = run("reference_outputs.py", work / "build" / "reference_run", work / "model.gguf",
                     "--prompts", work / "prompts.json", "--write", work / "outputs-2.tsv",
                     "--keep", work / "kept-2")
    assert kept_again.returncode == 0, kept_again.stderr
    refused = run("reference_upstream.py", work / "build", work / "model.gguf", work / "kept-2",
                  "--prompts", work / "prompts.json")
    assert refused.returncode != 0 and "final line break" in refused.stderr, refused

print("reference_upstream.py: agreeing upstream programs accepted, other token ids, "
      "other logits, a stale kept directory and an uncheckable prompt refused.")
