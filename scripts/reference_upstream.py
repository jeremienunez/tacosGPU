#!/usr/bin/env python3
"""Check reference_run against the programs that llama.cpp itself provides.

reference_run is ours: a mistake in it would end up in the recorded outputs.
Two upstream programs, built from the same pinned source, can redo part of
its work:

- llama-tokenize cuts every prompt into tokens: the ids must be the same.
- llama-debug saves the logits of the last token of a prompt. For the plain
  prompts that are evaluated, with the same 32-bit settings, they must be the
  same, bit for bit. It cannot read markers as special tokens, so the two
  conversations are left out.

The script also measures how far the default settings of the runtime, with
16-bit keys and values, move these logits. That figure is printed, not judged.

    reference_upstream.py <build directory> <model.gguf> <directory kept by
                          reference_outputs.py --keep>
Needs Python 3.9 and nothing else.
"""
import argparse
import array
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from reference_outputs import PROMPTS

EXACT = ["-fa", "off", "-ctk", "f32", "-ctv", "f32"]  # the settings of reference_run


def require(condition, message):
    if not condition:
        sys.exit(f"reference_upstream.py: {message}")


def upstream(command):
    done = subprocess.run([str(part) for part in command], capture_output=True, text=True)
    require(done.returncode == 0, f"{Path(command[0]).name} failed:\n{done.stderr[-2000:]}")
    return done.stdout


def our_report(folder):
    return dict(line.split("\t", 1) for line in
                (folder / "out.txt").read_text(encoding="utf-8").splitlines())


def floats(path, first, count):
    values = array.array("f")
    with path.open("rb") as stream:
        stream.seek(first * 4)
        values.fromfile(stream, count)
    return values


def last_logits(arguments, prompt_file, settings):
    """The logits that llama-debug saves for the last token of a prompt."""
    # A new folder each time: a file left by an earlier run must never be read.
    with tempfile.TemporaryDirectory() as temporary:
        saved = Path(temporary) / "saved"
        upstream([arguments.build / "bin" / "llama-debug", "-m", arguments.model,
                  "-f", prompt_file, "--no-escape", "--no-warmup", "--save-logits",
                  "--logits-output-dir", saved, "-t", arguments.threads, "-c", 256, *settings])
        files = sorted(saved.glob("llamacpp-*.bin")) if saved.is_dir() else []
        require(len(files) == 2, f"llama-debug wrote {[file.name for file in files]}")
        logits = next(file for file in files if not file.name.endswith("-tokens.bin"))
        return floats(logits, 0, logits.stat().st_size // 4)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("build", type=Path)
    parser.add_argument("model", type=Path)
    parser.add_argument("kept", type=Path)
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--prompts", type=Path, default=PROMPTS)
    arguments = parser.parse_args()
    prompts = json.loads(arguments.prompts.read_text(encoding="utf-8"))["prompts"]
    # The kept directory must be the run of these very prompts. Checked for all
    # of them before any upstream program is called.
    for prompt in prompts:
        kept = arguments.kept / prompt["name"] / "prompt.txt"
        require(kept.is_file(), f"{prompt['name']}: no kept run in {arguments.kept}")
        expected = prompt["text"].encode("utf-8")
        # One extra byte detects a matching prefix without loading a stale file in full.
        with kept.open("rb") as stream:
            require(stream.read(len(expected) + 1) == expected,
                    f"{prompt['name']}: stale prompt in kept directory")
    compared, farthest = 0, 0.0
    for prompt in prompts:
        folder = arguments.kept / prompt["name"]
        ours = our_report(folder)
        printed = upstream([arguments.build / "bin" / "llama-tokenize", "-m", arguments.model,
                            "-f", folder / "prompt.txt", "--ids", "--no-escape", "--log-disable",
                            *([] if prompt["special"] else ["--no-parse-special"])])
        theirs = json.loads(printed[printed.rindex("["):])
        require(theirs == [int(token) for token in ours["prompt"].split()],
                f"{prompt['name']}: llama-tokenize gives {theirs}, reference_run {ours['prompt']}")
        if prompt["special"] or "new_tokens" not in prompt:
            continue
        require(not prompt["text"].endswith("\n"),
                f"{prompt['name']}: llama-debug drops a final line break, the check would not hold")
        vocabulary, last = int(ours["vocabulary"]), len(theirs) - 1
        row = floats(folder / "out.logits", last * vocabulary, vocabulary)
        require(last_logits(arguments, folder / "prompt.txt", EXACT) == row,
                f"{prompt['name']}: llama-debug and reference_run disagree on the last token")
        default = last_logits(arguments, folder / "prompt.txt", [])
        require(len(default) == vocabulary, f"{prompt['name']}: {len(default)} default logits")
        farthest = max(farthest, max(abs(one - other) for one, other in zip(row, default)))
        compared += 1
    print(f"Upstream programs: llama-tokenize gives the same token ids on {len(prompts)} prompts; "
          f"llama-debug gives the same logits, bit for bit, on the last token of {compared} plain "
          "prompts.")
    print(f"For information: the default settings of the runtime (16-bit keys and values) move "
          f"these logits by {farthest:.4g} at most.")


if __name__ == "__main__":
    main()
