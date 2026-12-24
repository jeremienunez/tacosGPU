"""A reference reader already on disk is reused only if it is exactly the pinned one.

No network: a small local repository stands in for llama.cpp. The script is
copied with its two pins (address and revision) pointed at that repository;
everything else runs as written.
"""
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from grep_failure import check_grep_failure

SCRIPT = Path(__file__).resolve().parents[1] / "fetch_reference_reader.sh"
PINNED_ADDRESS = "https://github.com/ggml-org/llama.cpp"
PINNED_REVISION = "868803eb50d0c014f8c68a6ab94a877e90920416"
PACKAGE = "gguf-py/pyproject.toml"
MODULE = "gguf-py/gguf/__init__.py"
README = "gguf-py/README.md"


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
        (PACKAGE, '[project]\nname = "gguf"\n'),
        (MODULE, "VERSION = 3\n"),
        (README, "reader\n"),
        ("src/runtime.cpp", "// not fetched\n"),
    ]:
        (upstream / name).parent.mkdir(parents=True, exist_ok=True)
        (upstream / name).write_text(text)
    git(upstream, "init", "--quiet")
    git(upstream, "config", "uploadpack.allowFilter", "true")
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


def fetch(script, reader):
    return subprocess.run(["bash", str(script), str(reader)], capture_output=True, text=True)


def snapshot(folder):
    """Every file under the folder with its bytes, Git's own files left aside."""
    files = (path for path in sorted(folder.rglob("*")) if path.is_file())
    return {str(path.relative_to(folder)): path.read_bytes()
            for path in files if ".git" not in path.relative_to(folder).parts}


def edit(reader):
    (reader / PACKAGE).write_text('[project]\nname = "something-else"\n')


def delete(reader):
    (reader / PACKAGE).unlink()


def delete_module(reader):
    (reader / MODULE).unlink()


def add_file(reader):
    (reader / "gguf-py/gguf/extra.py").write_text("print('not in the pinned revision')\n")


def stage_edit(reader):
    (reader / MODULE).write_text("VERSION = 4\n")
    git(reader, "add", MODULE)


def stage_then_restore(reader):
    """The index holds a change although the file on disk is the pinned one again."""
    original = (reader / MODULE).read_text()
    stage_edit(reader)
    (reader / MODULE).write_text(original)


def break_index(reader):
    (reader / ".git" / "index").write_bytes(b"not a Git index")


def status(reader):
    return git(reader, "--no-optional-locks", "status", "--porcelain",
               "--untracked-files=all", "--", "gguf-py")


def assume_unchanged_then_edit(reader):
    """Git is told to take the file as unchanged, then the file is edited."""
    git(reader, "update-index", "--assume-unchanged", MODULE)
    (reader / MODULE).write_text("VERSION = 4\n")
    assert status(reader) == "", "this change is meant to be invisible to git status"


def skip_worktree_then_edit(reader):
    """Git is told to leave the file out of its comparisons, then the file is edited.

    This checkout is a partial one: there, recent versions of Git drop the mark
    of a file that is present and see the edit, older ones keep the mark. The
    folder must be refused either way."""
    git(reader, "update-index", "--skip-worktree", MODULE)
    (reader / MODULE).write_text("VERSION = 4\n")


def skip_worktree_then_delete(reader):
    """A file left out and deleted looks like a file that was never fetched."""
    git(reader, "update-index", "--skip-worktree", README)
    (reader / README).unlink()
    assert status(reader) == "", "this change is meant to be invisible to git status"


with TemporaryDirectory() as work:
    upstream, revision = stand_in_upstream(work)
    script = script_pointed_at(work, upstream, revision)

    # A first fetch, then two reuses of the untouched folder.
    clean = Path(work) / "clean"
    first = fetch(script, clean)
    assert first.returncode == 0, first.stderr
    assert (clean / PACKAGE).is_file() and (clean / MODULE).is_file()
    assert not (clean / "src").exists(), "only gguf-py is fetched"
    fetched = snapshot(clean)
    for _ in range(2):
        again = fetch(script, clean)
        assert again.returncode == 0, again.stderr
        assert snapshot(clean) == fetched

    # A folder that differs from the pinned revision is refused and left as found.
    hidden = [assume_unchanged_then_edit, skip_worktree_then_delete]
    changes = [edit, delete, delete_module, add_file, stage_edit, stage_then_restore, break_index,
               skip_worktree_then_edit, *hidden]
    for change in changes:
        reader = Path(work) / change.__name__
        assert fetch(script, reader).returncode == 0
        change(reader)
        before = snapshot(reader)
        index = (reader / ".git" / "index").read_bytes()
        if change in hidden:
            check_grep_failure(script, reader)
        result = fetch(script, reader)
        context = (change.__name__, result.returncode, result.stdout, result.stderr)
        assert result.returncode != 0, context
        assert "is in" not in result.stdout, context  # no success line for a refused folder
        assert snapshot(reader) == before, (change.__name__, "local files were touched")
        assert (reader / ".git" / "index").read_bytes() == index, (change.__name__, "index touched")
        if change in hidden:
            assert "gguf-py/" in result.stderr and "skip-worktree" in result.stderr, context

print(f"fetch_reference_reader.sh: clean reuse accepted, {len(changes)} altered folders refused untouched.")
