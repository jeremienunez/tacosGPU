"""Public reference cases. No user text or filesystem paths in a result."""
import json
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "fixtures/bonsai-1.7b"
CASES = ("even-numbers", "chat-with-system", "code")


@dataclass(frozen=True)
class Case:
    text: bytes
    system: bytes | None
    prompt: list[int]
    expected: list[int]
    ends: bool
    model_sha: str
    model_bytes: int


def case(name):
    if name not in CASES:
        raise ValueError("unknown fixture")
    rows = [s.split("\t") for s in (FIXTURES / "reference_outputs.tsv").read_text().splitlines()]

    def record(*prefix):
        row, = [r for r in rows if r[:len(prefix)] == list(prefix)]
        return row

    def ids(row):
        numbers = list(map(int, row[4].split()))
        if not numbers or len(numbers) != int(row[3]):
            raise ValueError("bad reference token count")
        return numbers

    def fixture(group):
        data = json.loads((FIXTURES / f"{group}.json").read_bytes())[group]
        item, = [entry for entry in data if entry["name"] == name]
        return item

    if name == "chat-with-system":
        system, user = fixture("conversations")["messages"]
        system, text = system["text"].encode(), user["text"].encode()
    else:
        system, text = None, fixture("prompts")["text"].encode()
    model = record("model")
    added = record("added", name)
    if added[2] not in ("limit", "end token 151645"):
        raise ValueError("unexpected reference stop")
    return Case(text, system, ids(record("tokens", name)), ids(added),
                added[2] != "limit", model[3], int(model[2]))


def quality(ids, stop, limit, reference):
    """False on divergence, None beyond the reference, True for covered decisions."""
    if stop not in ("eos", "limit") or len(ids) > limit or (stop == "limit") != (len(ids) == limit):
        return False
    if any(type(n) is not int or not 0 <= n < 151669 or n == 151645 for n in ids):
        return False
    expected = reference.expected
    count = min(limit, len(expected))
    if ids[:count] != expected[:count]:
        return False
    if limit <= len(expected):
        return stop == "limit"
    if reference.ends:
        return ids == expected and stop == "eos"
    return None
