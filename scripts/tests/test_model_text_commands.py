"""X10 and S12 each load a GGUF. Keep the documented joint runs serial."""
import shlex
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCES = (
    "docs/DEVELOPMENT.md",
    "docs/TEXT.md",
    "docs/GENERATION.md",
    "crates/tacosgpu-core/tests/model_text.rs",
    ".github/workflows/model.yml",
)


def check(name, text):
    seen = False
    for number, line in enumerate(text.splitlines(), 1):
        command = line.strip().removeprefix("//!").strip()
        # The workflow's separate missing-file checks each filter a single test.
        if not command.startswith("cargo test ") or "--test model_text " not in command:
            continue
        seen = True
        words = shlex.split(command, comments=True)
        args = words[words.index("--") + 1:] if "--" in words else []
        threads = [arg for arg in args if arg.startswith("--test-threads")]
        if "--ignored" not in args or threads != ["--test-threads=1"]:
            yield f"{name}:{number} must run X10 and S12 with --ignored and --test-threads=1"
    if not seen:
        yield f"{name} has no model_text command"


errors = [error for name in SOURCES for error in check(name, (ROOT / name).read_text(encoding="utf-8"))]
# A serial command can still skip one test or simply list the tests.
example = "cargo test --release --locked --offline -p tacosgpu-core --test model_text"
both = f"{example} -- --ignored --nocapture --test-threads=1"
errors.extend(check("valid example", both))
for wrong in (both + " --skip bdd_s12", both + " bdd_x10", both + " --list",
              both.replace("--release", "--release --no-run"), both.replace("threads=1", "threads=2")):
    if not list(check("altered example", wrong)):
        errors.append(f"accepted an invalid joint run: {wrong}")
if errors:
    raise SystemExit("\n".join(errors))
print("X10 and S12 run serially in the four examples and the model workflow.")
