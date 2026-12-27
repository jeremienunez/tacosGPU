"""Keep real-model suites serial and unfiltered, in CI and in examples."""
import shlex
from pathlib import Path

CARGO = "cargo test --release --locked --offline -p".split()
RUN_FLAGS = (["--ignored", "--test-threads=1"], ["--ignored", "--nocapture", "--test-threads=1"])
ROOT = Path(__file__).resolve().parents[2]
CORE = (
    "docs/DEVELOPMENT.md",
    "docs/TEXT.md",
    "docs/GENERATION.md",
    "crates/tacosgpu-core/tests/model_text.rs",
    ".github/workflows/model.yml",
)
CLI = ("docs/CLI.md", ".github/workflows/model.yml")
LOGITS = ("docs/LOGITS.md", "docs/DEVELOPMENT.md", ".github/workflows/model.yml")


def check(name, text, package, suite):
    seen = False
    # Pin the Cargo arguments too. A filter before "--" also selects one test.
    prefix = CARGO + [package, "--test", suite, "--"]
    for number, line in enumerate(text.splitlines(), 1):
        command = line.strip().removeprefix("//!").strip()
        # Exclude the workflow's "if cargo test ..." missing-file probes.
        if not command.startswith("cargo test ") or f"--test {suite} " not in command:
            continue
        seen = True
        words = shlex.split(command, comments=True)
        args = words[len(prefix):]
        if words[:len(prefix)] != prefix or sorted(args) not in RUN_FLAGS:
            yield f"{name}:{number} must run all {suite} tests serially"
    if not seen:
        yield f"{name} has no {suite} command"


errors = []
for sources, package, suite, only, skip in (
    (CORE, "tacosgpu-core", "model_text", "bdd_x10", "bdd_s12"),
    (LOGITS, "tacosgpu-core", "model_logits", "bdd_s13", "bdd_s13"),
    (CLI, "tacosgpu-cli", "pinned", "bdd_l03", "bdd_l04"),
):
    for name in sources:
        errors.extend(check(name, (ROOT / name).read_text(encoding="utf-8"), package, suite))
    run = " ".join(CARGO + [package, "--test", suite, "--"] + RUN_FLAGS[1])
    errors.extend(check("valid example", run, package, suite))
    for wrong in (
        run + f" --skip {skip}", run + f" {only}", run + " --list",
        run.replace(" -- ", f" {only} -- "), run.replace("--release", "--release --no-run"),
        run.replace("threads=1", "threads=2"), run.replace(" --test-threads=1", ""),
    ):
        if not list(check("altered example", wrong, package, suite)):
            errors.append(f"accepted an invalid joint run: {wrong}")
if errors:
    raise SystemExit("\n".join(errors))
print("The model_text, model_logits and pinned suites run serially in the examples and model workflow.")
