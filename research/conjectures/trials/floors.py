"""Run the three Magnitude commands and keep their outputs in one table."""
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = Path("research/conjectures/trials/floors.csv")
COMMANDS = (
    ["taskset", "-c", "0-7", "bash", "research/magnitude/run.sh", "288", "7", "1"],
    ["taskset", "-c", "0-7", "bash", "research/magnitude/run.sh", "288", "15", "4,8"],
    ["bash", "research/magnitude/run.sh", "288", "15", "24"],
)


def main():
    outputs = []
    for command in COMMANDS:
        result = subprocess.run(
            command, cwd=ROOT, stdout=subprocess.PIPE, text=True, encoding="utf-8")
        if result.returncode != 0:
            raise SystemExit(
                f"a command failed with status {result.returncode}: {' '.join(command)}")
        lines = result.stdout.splitlines()
        if not lines:
            raise SystemExit("a command printed nothing: no header")
        outputs.append(lines)
    headers = [lines[0] for lines in outputs]
    if len(set(headers)) != 1:
        raise SystemExit("the three headers differ")
    body = [line for lines in outputs for line in lines[1:]]
    text = "\n".join([headers[0], *body]) + "\n"
    with open(ROOT / OUT, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)


if __name__ == "__main__":
    main()
