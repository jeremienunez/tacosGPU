"""Exercise both source checks when grep cannot report a hidden edit."""
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def check_grep_failure(script, checkout):
    with TemporaryDirectory() as tools:
        grep = Path(tools) / "grep"
        env = {**os.environ, "PATH": tools + os.pathsep + os.environ["PATH"]}
        for status in (2, 127):
            grep.write_text(f"#!/bin/sh\nexit {status}\n")
            grep.chmod(0o755)
            result = subprocess.run(["bash", script, checkout], env=env,
                                    capture_output=True, text=True)
            assert result.returncode != 0 and "is in" not in result.stdout, (status, result)
            assert "index flags" in result.stderr, (status, result)
