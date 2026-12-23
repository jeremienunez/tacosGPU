"""A failed or interrupted download must leave the previous file as it was.

No network: a stand-in `curl` plays the bad transfers. The script is run as a
user would run it, against a directory that already holds a model file whose
SHA-256 is not the pinned one.
"""
import os
import signal
import subprocess
import time
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPT = Path(__file__).resolve().parents[1] / "fetch_pinned_model.sh"
MODEL = "Bonsai-1.7B-Q1_0.gguf"
PREVIOUS = b"previous file, kept by the user\n" * 64

# Writes where the script asks (-o), as the real curl does, then misbehaves.
STAND_IN_CURL = r"""#!/usr/bin/env bash
while [ $# -gt 0 ]; do
  case "$1" in
    -o) out=$2; shift ;;
    --max-filesize) size=$2; shift ;;
  esac
  shift
done
case "$STAND_IN_MODE" in
  interrupted) head -c 1000 /dev/zero > "$out"; exit 18 ;;
  refused) : > "$out"; exit 22 ;;
  error_page) echo '<html>503 Service Unavailable</html>' > "$out"; exit 0 ;;
  right_size_wrong_bytes) truncate -s "$size" "$out"; exit 0 ;;
  stalled) head -c 1000 /dev/zero > "$out"; : > "$STAND_IN_STARTED"; sleep 60; exit 0 ;;
esac
exit 99
"""


def prepare(work):
    tools = Path(work) / "tools"
    tools.mkdir()
    curl = tools / "curl"
    curl.write_text(STAND_IN_CURL)
    curl.chmod(0o755)
    folder = Path(work) / "bonsai"
    folder.mkdir()
    return tools, folder


def environment(tools, mode, started=None):
    env = dict(os.environ, STAND_IN_MODE=mode, PATH=f"{tools}{os.pathsep}{os.environ['PATH']}")
    if started:
        env["STAND_IN_STARTED"] = str(started)
    return env


def check_untouched(folder, had_previous, context):
    """Nothing but the previous file, byte for byte; no leftover of the download."""
    names = sorted(path.name for path in folder.iterdir())
    if had_previous:
        assert names == [MODEL], (context, names)
        assert (folder / MODEL).read_bytes() == PREVIOUS, (context, "previous file changed")
    else:
        assert names == [], (context, names)


def failed_transfer(mode, had_previous):
    with TemporaryDirectory() as work:
        tools, folder = prepare(work)
        if had_previous:
            (folder / MODEL).write_bytes(PREVIOUS)
        result = subprocess.run(
            ["bash", str(SCRIPT), str(folder)], env=environment(tools, mode),
            capture_output=True, text=True,
        )
        context = (mode, had_previous, result.returncode, result.stderr)
        assert result.returncode != 0, context
        assert result.returncode != 99, context  # the stand-in was given a known mode
        check_untouched(folder, had_previous, context)


def interrupted_by(signal_number):
    with TemporaryDirectory() as work:
        tools, folder = prepare(work)
        (folder / MODEL).write_bytes(PREVIOUS)
        started = Path(work) / "started"
        process = subprocess.Popen(
            ["bash", str(SCRIPT), str(folder)], env=environment(tools, "stalled", started),
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True,
        )
        deadline = time.monotonic() + 30
        while not started.exists():
            assert process.poll() is None, "the script ended before the transfer started"
            assert time.monotonic() < deadline, "the transfer never started"
            time.sleep(0.05)
        # Ctrl-C and a stop request reach the script and its curl together.
        os.killpg(process.pid, signal_number)
        code = process.wait(timeout=30)
        assert code != 0, (signal_number, code)
        check_untouched(folder, True, (signal_number, code))


cases = 0
for transfer in ("interrupted", "refused", "error_page", "right_size_wrong_bytes"):
    for previous in (True, False):
        failed_transfer(transfer, previous)
        cases += 1
for number in (signal.SIGINT, signal.SIGTERM):
    interrupted_by(number)
    cases += 1
print(f"fetch_pinned_model.sh: {cases} failed or interrupted transfers left the folder as it was.")
