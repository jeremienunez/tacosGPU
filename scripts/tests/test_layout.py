"""Check the line limit on both tracked and untracked paths that Git quotes."""
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

with TemporaryDirectory() as work:
    root = Path(work)
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "config", "core.quotePath", "true"], cwd=root, check=True)
    checker = root / "scripts" / "check_layout.py"
    checker.parent.mkdir()
    shutil.copyfile(Path(__file__).resolve().parents[1] / checker.name, checker)

    source = root / "référence.rs"
    for lines, tracked in [(200, False), (201, False), (200, True), (201, True)]:
        source.write_text("// line\n" * lines, encoding="utf-8")
        if tracked:
            subprocess.run(["git", "add", "--", source.name], cwd=root, check=True)
        result = subprocess.run(
            [sys.executable, str(checker)], cwd=root, capture_output=True, text=True,
        )
        if lines == 200:
            result.check_returncode()
        else:
            assert result.returncode != 0, (tracked, result.stdout)
            assert f"{source.name}: 201 lines" in result.stderr, result.stderr
