"""Check the rules of scripts/native_requests.py on a program that answers what it is told."""
import contextlib
import io
import json
import stat
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import native_requests as runner  # noqa: E402

LIMIT, TOKENS = 4, [11, 12, 13, 14]
NEAR, MOVED, FAR = ([[12, -1.0], [99, -1.0 - gap]] for gap in (0.04, 0.12, 0.2))

# An answer leaves the recorded one at its first other token, or at the end of the shorter one. The
# token that ended the text of the reference is no gap, unless the quota ended it.
assert runner.gap(TOKENS, "Limit", TOKENS, LIMIT) is None
assert runner.gap([11, 99, 13, 14], "Limit", TOKENS, LIMIT) == 1
assert runner.gap([11, 12], "Eos", [11, 12, 2], LIMIT) is None
assert runner.gap([11, 12], "Limit", [11, 12, 2], LIMIT) == 2
assert runner.gap([11, 12, 13], "Eos", TOKENS, LIMIT) == 3
assert runner.gap([11, 12, 13], "Limit", [11, 12], LIMIT) == 2

# A gap is told when the other token was one of the best two, and close enough.
for facts, told, words in ((NEAR, True, "near tie"), (MOVED, True, "as far as the rounding"),
                           (FAR, False, "to explain"), (None, False, "nobody gives")):
    said = runner.tied(99, facts)
    assert said[0] is told and words in said[1], said
assert not runner.tied(98, NEAR)[0] and not runner.tied(None, NEAR)[0]
assert runner.tied(99, {"candidates": [12, 99], "margin": 0.01})[0]

PROGRAM = """#!/usr/bin/env python3
import json, sys
words, asked = sys.argv[1:], sys.stdin.read()
if "--memory-plan" in words:
    sys.exit(print('{"opening_bytes":200,"kv_bytes_per_token":4}'))
assert words[words.index("--backend") + 1] == "gpu" and "--trace-ids" in words, words
told = json.load(open(words[words.index("--model") + 1]))[asked]
if "fault" in told:
    sys.exit("tacosgpu: " + told["fault"])
for token in told["tokens"]:
    print("token", token, file=sys.stderr)
print("card holds", told["held"], "of 900\\nstop Limit", file=sys.stderr)
"""


def run(root, told, outputs, *more):
    """The count of the gaps to explain, or the reason of a stop, and what was printed."""
    files = {"model": {f"{at} 7": one for at, one in enumerate(told)}, "answers": {"outputs": outputs},
             "requests": [{"input": [at, 7], "limit": LIMIT} for at in range(len(told))]}
    for name, kept in files.items():
        (root / name).write_text(json.dumps(kept))
    words, said = [str(root / name) for name in ("program", "model", "requests", "answers")], io.StringIO()
    with contextlib.redirect_stdout(said):
        try:
            code = runner.main([*words, *more])
        except SystemExit as stopped:
            code = stopped.code
    return code, said.getvalue()


with TemporaryDirectory() as work:
    root = Path(work)
    (root / "program").write_text(PROGRAM)
    (root / "program").chmod(stat.S_IRWXU)
    right, other = {"tokens": TOKENS, "held": 300}, {"tokens": [11, 99, 1, 2], "held": 500}
    plain, known = {"tokens": TOKENS}, {"tokens": TOKENS, "steps": [NEAR, NEAR]}
    code, said = run(root, [right, right], [plain, plain, plain], "--plays", "2")
    assert (code, said) == (0, "rows 0 to 2: 3 of 3 the same, 0 to explain; the card held 300 bytes at most, "
                               "of 900 for the whole context\n"), said
    code, said = run(root, [right, other], [plain, known])
    assert code == 0 and "row 1 (request 1) at 1 of 4: near tie" in said and "500 bytes" in said, said
    code, said = run(root, [right, other], [plain, plain])
    assert code == 1 and "nobody gives the margin" in said and "1 of 2 the same, 1 to explain" in said, said
    (root / "margins").write_text(json.dumps({"1:1": {"candidates": [12, 99], "margin": 0.1}}))
    code, said = run(root, [right, other], [plain, plain], "--margins", str(root / "margins"))
    assert code == 0 and "as far as the rounding moves it" in said, said
    # A part of the rows, and a program that fails: its reason, and no count.
    code, said = run(root, [right, other], [plain, plain], "--rows", "0:1")
    assert code == 0 and said.startswith("rows 0 to 0: 1 of 1 the same"), said
    # The table gets one line for each row, in one or several runs: the gap, its token, the bytes.
    for part in ("0:1", "1:2"):
        run(root, [right, other], [plain, known], "--rows", part, "--record", str(root / "table.csv"))
    assert (root / "table.csv").read_text().splitlines() == [
        ",".join(runner.FIELDS), "model,512,0,2,4,,,300,900,200,4", "model,512,1,2,4,1,99,500,900,200,4"]
    code, said = run(root, [{"fault": "--backend: the card is lost"}], [plain])
    assert "--backend: the card is lost" in str(code) and not said, (code, said)

print("The recorded requests of the native program are held to the rules of the page.")
