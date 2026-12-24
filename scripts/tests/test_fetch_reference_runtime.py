"""A reference runtime already on disk is reused only if it is exactly the pinned source.

No network: a small local repository stands in for llama.cpp. The script is
copied with its two pins (address and revision) pointed at that repository;
everything else runs as written.
"""
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from grep_failure import check_grep_failure

SCRIPTS = Path(__file__).resolve().parents[1]
SCRIPT = SCRIPTS / "fetch_reference_runtime.sh"
PINNED_ADDRESS = "https://github.com/ggml-org/llama.cpp"
PINNED_REVISION = "868803eb50d0c014f8c68a6ab94a877e90920416"
BUILD_FILE = "CMakeLists.txt"
HEADER = "include/llama.h"
SOURCE = "src/llama.cpp"


def git(folder, *arguments):
    identity = ["-c", "user.name=test", "-c", "user.email=test@example.invalid"]
    done = subprocess.run(
        ["git", "-C", str(folder), *identity, *arguments],
        check=True, capture_output=True, text=True,
    )
    return done.stdout.strip()


def stand_in_upstream(work):
    upstream = Path(work) / "upstream"
    for name, text in [
        (BUILD_FILE, "project(llama)\n"),
        (HEADER, "// public interface\n"),
        (SOURCE, "// runtime\n"),
        ("gguf-py/gguf/__init__.py", "VERSION = 3\n"),
        (".gitignore", "build/\n*.o\n"),
    ]:
        (upstream / name).parent.mkdir(parents=True, exist_ok=True)
        (upstream / name).write_text(text)
    git(upstream, "init", "--quiet")
    git(upstream, "config", "uploadpack.allowAnySHA1InWant", "true")
    git(upstream, "add", ".")
    git(upstream, "commit", "--quiet", "-m", "stand-in for the pinned revision")
    return upstream, git(upstream, "rev-parse", "HEAD")


def script_pointed_at(work, upstream, revision):
    """A copy of the script, in a stand-in repository, with only the pins changed."""
    text = SCRIPT.read_text()
    assert text.count(PINNED_ADDRESS) == 1 and text.count(PINNED_REVISION) == 1, "pins moved"
    text = text.replace(PINNED_ADDRESS, upstream.as_uri()).replace(PINNED_REVISION, revision)
    copy = Path(work) / "repository" / "scripts" / SCRIPT.name
    copy.parent.mkdir(parents=True)
    copy.write_text(text)
    return copy


def fetch(script, runtime):
    return subprocess.run(["bash", str(script), str(runtime)], capture_output=True, text=True)


def snapshot(folder):
    """Every file under the folder with its bytes, Git's own files left aside."""
    files = (path for path in sorted(folder.rglob("*")) if path.is_file())
    return {str(path.relative_to(folder)): path.read_bytes()
            for path in files if ".git" not in path.relative_to(folder).parts}


def edit(runtime):
    (runtime / SOURCE).write_text("// another runtime\n")


def delete(runtime):
    (runtime / SOURCE).unlink()


def delete_header(runtime):
    (runtime / HEADER).unlink()


def add_file(runtime):
    (runtime / "src/extra.cpp").write_text("// not in the pinned revision\n")


def add_ignored_file(runtime):
    """A file that the project's own .gitignore hides from a plain status."""
    (runtime / "build").mkdir()
    (runtime / "build" / "left-over.o").write_text("object code of an earlier build\n")


def stage_edit(runtime):
    (runtime / HEADER).write_text("// another interface\n")
    git(runtime, "add", HEADER)


def stage_then_restore(runtime):
    """The index holds a change although the file on disk is the pinned one again."""
    original = (runtime / HEADER).read_text()
    stage_edit(runtime)
    (runtime / HEADER).write_text(original)


def break_index(runtime):
    (runtime / ".git" / "index").write_bytes(b"not a Git index")


def status(runtime):
    return git(runtime, "--no-optional-locks", "status", "--porcelain",
               "--untracked-files=all", "--ignored")


def assume_unchanged_then_edit(runtime):
    """Git is told to take the file as unchanged, then the file is edited."""
    git(runtime, "update-index", "--assume-unchanged", SOURCE)
    edit(runtime)
    assert status(runtime) == "", "this change is meant to be invisible to git status"


def skip_worktree_then_edit(runtime):
    """Git is told to leave the file out of its comparisons, then the file is edited."""
    git(runtime, "update-index", "--skip-worktree", SOURCE)
    edit(runtime)
    assert status(runtime) == "", "this change is meant to be invisible to git status"


def skip_worktree_then_delete(runtime):
    git(runtime, "update-index", "--skip-worktree", SOURCE)
    delete(runtime)
    assert status(runtime) == "", "this change is meant to be invisible to git status"


# The runtime and the reader come from the same revision of llama.cpp.
reader_script = (SCRIPTS / "fetch_reference_reader.sh").read_text()
assert reader_script.count(PINNED_REVISION) == 1, "the reader and the runtime are pinned apart"

with TemporaryDirectory() as work:
    upstream, revision = stand_in_upstream(work)
    script = script_pointed_at(work, upstream, revision)

    # A first fetch brings the whole source, then two reuses of the untouched folder.
    clean = Path(work) / "clean"
    first = fetch(script, clean)
    assert first.returncode == 0, first.stderr
    fetched = snapshot(clean)
    assert set(fetched) == {BUILD_FILE, HEADER, SOURCE, "gguf-py/gguf/__init__.py", ".gitignore"}
    for _ in range(2):
        again = fetch(script, clean)
        assert again.returncode == 0, again.stderr
        assert snapshot(clean) == fetched

    # A folder that differs from the pinned revision is refused and left as found.
    hidden = [assume_unchanged_then_edit, skip_worktree_then_edit, skip_worktree_then_delete]
    changes = [edit, delete, delete_header, add_file, add_ignored_file,
               stage_edit, stage_then_restore, break_index, *hidden]
    for change in changes:
        runtime = Path(work) / change.__name__
        assert fetch(script, runtime).returncode == 0
        change(runtime)
        before = snapshot(runtime)
        index = (runtime / ".git" / "index").read_bytes()
        if change in hidden:
            check_grep_failure(script, runtime)
        result = fetch(script, runtime)
        context = (change.__name__, result.returncode, result.stdout, result.stderr)
        assert result.returncode != 0, context
        assert "is in" not in result.stdout, context  # no success line for a refused folder
        assert snapshot(runtime) == before, (change.__name__, "local files were touched")
        assert (runtime / ".git" / "index").read_bytes() == index, (change.__name__, "index touched")
        if change in hidden:
            assert f"src/llama.cpp" in result.stderr and "skip-worktree" in result.stderr, context

    # A folder that holds something else, and a place inside the repository, are refused.
    other = Path(work) / "other"
    other.mkdir()
    (other / "notes.txt").write_text("not a checkout\n")
    result = fetch(script, other)
    assert result.returncode == 2 and snapshot(other) == {"notes.txt": b"not a checkout\n"}, result
    inside = script.parents[1] / "llama"
    result = fetch(script, inside)
    assert result.returncode == 2 and not inside.exists(), result

print(f"fetch_reference_runtime.sh: clean reuse accepted, {len(changes)} altered folders, "
      "a foreign folder and a place inside the repository refused untouched.")
