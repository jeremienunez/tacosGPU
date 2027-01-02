"""Checks run side by side: every one runs, each says how it ended, and one failure is enough to fail."""
from pathlib import Path
import subprocess

SCRIPT = Path(__file__).resolve().parents[2] / "ci/side-by-side.sh"


def run(*commands):
    return subprocess.run([SCRIPT], input="\n".join(commands) + "\n", capture_output=True, text=True)


good = run("echo one", "echo 'two words' | tr a-z A-Z")
assert good.returncode == 0, good
assert "== echo one: passed in " in good.stdout and "\none\n" in good.stdout and "\nTWO WORDS\n" in good.stdout

bad = run("echo one", "echo lost >&2; exit 255", "echo last")
assert bad.returncode == 1, bad
assert "== echo lost >&2; exit 255: FAILED with 255 in " in bad.stdout and "\nlost\n" in bad.stdout
assert "\none\n" in bad.stdout and "\nlast\n" in bad.stdout, "the others run all the same"
print("Checks side by side: all of them run, and one failure is enough.")
