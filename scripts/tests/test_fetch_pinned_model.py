"""A failed or interrupted download must leave the previous file as it was.

No network: a stand-in `curl` plays the bad transfers. The script is run as a
user would run it, against a directory that already holds a model file whose
SHA-256 is not the pinned one.

A place where a file is expected can also hold a directory, or a link to one.
The script must refuse it before any download and leave it alone. Those cases
need a download that would succeed, so they run a copy of the script whose
pinned sizes and SHA-256 are those of three small stand-in files.
"""
import hashlib
import os
import signal
import subprocess
import time
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPT = Path(__file__).resolve().parents[1] / "fetch_pinned_model.sh"
MODEL = "Bonsai-1.7B-Q1_0.gguf"
TEMPLATE = "chat_template.jinja"
# file: (pinned bytes, pinned SHA-256, small stand-in content)
PINS = {
    MODEL: (248302272, "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3",
            b"stand-in model\n"),
    "tokenizer.json": (11422654, "aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4",
                       b'{"stand-in": "tokenizer"}\n'),
    TEMPLATE: (4063, "30a75d10e60b57e2f260420163dd59720dacf9f63b9a8de070d65dd80a7b30f7",
               b"stand-in template\n"),
}
PREVIOUS = b"previous file, kept by the user\n" * 64

# Writes where the script asks (-o), as the real curl does, then misbehaves.
STAND_IN_CURL = r"""#!/usr/bin/env bash
while [ $# -gt 0 ]; do
  case "$1" in
    -o) out=$2; shift ;;
    --max-filesize) size=$2; shift ;;
    https://*) name=${1##*/} ;;
  esac
  shift
done
[ -z "${STAND_IN_CALLED:-}" ] || : > "$STAND_IN_CALLED"
case "$STAND_IN_MODE" in
  valid) cp "$STAND_IN_FILES/$name" "$out"; exit 0 ;;
  valid_while_a_directory_appears)
    cp "$STAND_IN_FILES/$name" "$out"; mkdir "$(dirname "$out")/$name"; exit 0 ;;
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


def environment(tools, mode, started=None, **extra):
    env = dict(os.environ, STAND_IN_MODE=mode, PATH=f"{tools}{os.pathsep}{os.environ['PATH']}")
    if started:
        env["STAND_IN_STARTED"] = str(started)
    env.update({name: str(value) for name, value in extra.items()})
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


def with_small_pins(work):
    """A copy of the script whose pins are the stand-in files; nothing else differs."""
    text = SCRIPT.read_text()
    files = Path(work) / "files"
    files.mkdir()
    for name, (size, digest, content) in PINS.items():
        assert text.count(f" {size} ") == 1 and text.count(digest) == 1, f"pin of {name} moved"
        text = text.replace(f" {size} ", f" {len(content)} ")
        text = text.replace(digest, hashlib.sha256(content).hexdigest())
        (files / name).write_bytes(content)
    copy = Path(work) / "repository" / "scripts" / SCRIPT.name
    copy.parent.mkdir(parents=True)
    copy.write_text(text)
    return copy, files


def run_with_small_pins(work, folder, tools, mode):
    script, files = with_small_pins(work)
    called = Path(work) / "curl-was-called"
    result = subprocess.run(
        ["bash", str(script), str(folder)], capture_output=True, text=True,
        env=environment(tools, mode, STAND_IN_FILES=files, STAND_IN_CALLED=called),
    )
    return result, called.exists()


def kept(directory):
    return {path.name: path.read_bytes() for path in directory.iterdir()}


def successful_download():
    """The stand-in files are accepted: the refusals below are not accidents."""
    with TemporaryDirectory() as work:
        tools, folder = prepare(work)
        result, called = run_with_small_pins(work, folder, tools, "valid")
        assert result.returncode == 0 and called, (result.returncode, result.stderr)
        assert kept(folder) == {name: pin[2] for name, pin in PINS.items()}, sorted(kept(folder))
        current = os.umask(0)
        os.umask(current)
        for name in PINS:
            assert (folder / name).stat().st_mode & 0o777 == 0o666 & ~current, name


def directory_in_the_way(name, through_a_link):
    """A directory, or a link to one, sits where a pinned file is expected."""
    with TemporaryDirectory() as work:
        tools, folder = prepare(work)
        directory = folder / name
        if through_a_link:
            directory = Path(work) / "elsewhere"
            (folder / name).symlink_to(directory, target_is_directory=True)
        directory.mkdir()
        (directory / "notes.txt").write_bytes(PREVIOUS)
        result, called = run_with_small_pins(work, folder, tools, "valid")
        context = (name, through_a_link, result.returncode, result.stdout, result.stderr)
        assert result.returncode != 0, context
        assert not called, (context, "a download started before the refusal")
        assert [path.name for path in folder.iterdir()] == [name], (context, sorted(kept(folder)))
        assert directory.is_dir() and kept(directory) == {"notes.txt": PREVIOUS}, context
        if through_a_link:
            assert (folder / name).is_symlink(), context
            assert os.readlink(folder / name) == str(directory), context


def directory_appears_during_download():
    """The last step must not move the download into a directory that took the place."""
    with TemporaryDirectory() as work:
        tools, folder = prepare(work)
        result, called = run_with_small_pins(work, folder, tools, "valid_while_a_directory_appears")
        context = (result.returncode, result.stdout, result.stderr)
        assert called and result.returncode != 0, context
        assert [path.name for path in folder.iterdir()] == [MODEL], (context, sorted(kept(folder)))
        assert (folder / MODEL).is_dir() and kept(folder / MODEL) == {}, context


cases = 0
for transfer in ("interrupted", "refused", "error_page", "right_size_wrong_bytes"):
    for previous in (True, False):
        failed_transfer(transfer, previous)
        cases += 1
for number in (signal.SIGINT, signal.SIGTERM):
    interrupted_by(number)
    cases += 1
print(f"fetch_pinned_model.sh: {cases} failed or interrupted transfers left the folder as it was.")

successful_download()
refused = 0
for expected in (MODEL, TEMPLATE):
    for link in (False, True):
        directory_in_the_way(expected, link)
        refused += 1
directory_appears_during_download()
print(f"fetch_pinned_model.sh: {refused} directories in the way refused before any download and "
      "left as they were; a directory that appears during a download is not written into.")
