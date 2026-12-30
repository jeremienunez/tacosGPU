#!/usr/bin/env python3
"""Turn a replay of the witness into its base of hashes and its record of gaps.

    control.py order <evaluation> <key>                      the rows and the limit to hand the launcher
    control.py card <replay>                                 note the card and driver of a replay
    control.py gaps <replay> <evaluation> <tools> <models>   first gaps, with the candidates
    control.py base <replay> <evaluation>                    write base.json
    control.py check <replay> <evaluation>                   a replay against base.json

<replay> holds, for each model key, what the launcher wrote (pc-<key>.json), the plays of
the control request (isolated.json) and the card and driver of the run (environment.json).
<evaluation> holds the lab's requests and what the references gave on them. Both stay out
of Git, and so does gaps.json, which names tokens. The candidates of a gap are asked from
the reference runtime, outside any timing, for the request followed by the common prefix.
"""
import http
import json
import pathlib
import subprocess
import sys
import time
import urllib.request

import compare

SETTINGS = compare.SETTINGS
BASE = compare.HERE / "base.json"
REFERENCES = {"cuda": ("cuda.json", "CUDA"), "bitgpu": ("reference.json", "BitGPU")}
KEPT_SETTINGS = ("first_request_plays", "token_limit")
ABOUT = "Hashes of what the witness gave on the lab's requests. No text and no token: see EXACTITUDE.md."
CANCELLED = "AbortError"
CARD = ["nvidia-smi", "--query-gpu=name,driver_version", "--format=csv,noheader"]


def load(path):
    return json.loads(pathlib.Path(path).read_text())


def order(evaluation, key):
    """What the launcher takes after the model key: each row's request, then the limit."""
    requests = load(evaluation / str(key) / "requests.json")
    rows = [0] * SETTINGS["first_request_plays"] + list(range(1, len(requests)))
    print(",".join(str(row) for row in rows), SETTINGS["token_limit"])


def card(replay):
    """Write, beside each replay, the card it ran on and its driver."""
    name, driver = (part.strip() for part in subprocess.run(
        CARD, capture_output=True, text=True, check=True).stdout.splitlines()[0].split(","))
    for key in SETTINGS["models"]:
        (replay / key / "environment.json").write_text(json.dumps({"gpu": name, "driver": driver}) + "\n")
    print(f"control.py: {name}, driver {driver}")


def replayed(replay, evaluation, key):
    """The rows of a replay: (requests, outputs of the witness, environment)."""
    requests = load(evaluation / key / "requests.json")
    run = load(replay / key / f"pc-{key}.json")
    rows = compare.rows(requests, SETTINGS["first_request_plays"])
    order = [0] * SETTINGS["first_request_plays"] + list(range(1, len(requests)))
    if [output["idx"] for output in run["outputs"]] != order:
        raise SystemExit(f"control.py: the replay of {key} is not the whole run: {len(run['outputs'])} rows "
                         f"for {len(order)}")
    limit = SETTINGS["token_limit"]
    rows = [dict(row, limit=min(row["limit"], limit)) for row in rows]
    environment = dict(load(replay / key / "environment.json"),
                       **{name: run["adapter"][name] for name in ("browser", "vendor", "architecture")})
    return rows, [output["tokens"] for output in run["outputs"]], environment


class Runtime:
    """The reference runtime, started once for a model and asked for candidates."""

    def __init__(self, tools, model, log):
        own = SETTINGS["runtime"]
        self.address = f"http://{own['arguments'][own['arguments'].index('--host') + 1]}:{own['port']}"
        command = [str(tools / "llama-server"), "--model", str(model), "--port", str(own["port"])]
        self.log = open(log, "w")
        self.server = subprocess.Popen(command + own["arguments"], stdout=self.log, stderr=subprocess.STDOUT,
                                       env=dict(own["environment"], LD_LIBRARY_PATH=str(tools)))
        started = time.time()
        while not self.ready():
            if self.server.poll() is not None or time.time() - started > own["wait_seconds"]:
                raise SystemExit(f"control.py: the reference runtime did not start for {model.name}")
            time.sleep(1)

    def ready(self):
        try:
            with urllib.request.urlopen(self.address + "/health", timeout=2) as answer:
                return answer.status == http.HTTPStatus.OK
        except OSError:
            return False

    def ranked(self, tokens):
        """The candidates that follow `tokens`, best first, with their log-probabilities."""
        body = dict(prompt=tokens, temperature=0, n_predict=1, n_probs=SETTINGS["candidates"],
                    return_tokens=True, stream=False, cache_prompt=False, seed=1)
        request = urllib.request.Request(self.address + "/completion", json.dumps(body).encode(),
                                         {"Content-Type": "application/json"})
        with urllib.request.urlopen(request, timeout=SETTINGS["runtime"]["wait_seconds"]) as answer:
            found = json.load(answer)["completion_probabilities"][0]["top_logprobs"]
        return sorted(((one["id"], one["logprob"]) for one in found), key=lambda one: -one[1])

    def close(self):
        self.server.terminate()
        self.server.wait(timeout=SETTINGS["runtime"]["wait_seconds"])
        self.log.close()


def gaps(replay, evaluation, tools, models):
    pinned, failed = load(compare.HERE.parent / "models.json"), []
    for key in SETTINGS["models"]:
        rows, outputs, _ = replayed(replay, evaluation, key)
        given = {name: [one["output"] for one in load(evaluation / key / file)["outputs"]]
                 for name, (file, _) in REFERENCES.items()}
        apart = [(name, index) for name in REFERENCES for index in range(len(rows))
                 if compare.first_gap(outputs[index], given[name][index][:rows[index]["limit"]]) is not None]
        found, runtime = [], None
        if apart:
            model = next(one["filename"] for one in pinned if f"-{key}B-" in one["filename"])
            runtime = Runtime(tools, models / model, replay / key / "runtime.log")
        try:
            for name, index in apart:
                theirs = given[name][index][:rows[index]["limit"]]
                gap = compare.described(outputs[index], theirs,
                                        lambda prefix: runtime.ranked(rows[index]["input"] + prefix))
                gap.update(row=index, against=name, input_tokens=len(rows[index]["input"]),
                           limit=rows[index]["limit"],
                           classed=compare.classed(gap, SETTINGS["near_tie"], SETTINGS["end_tokens"]))
                found.append(gap)
        finally:
            if runtime:
                runtime.close()
        (replay / key / "gaps.json").write_text(json.dumps(found, indent=1) + "\n")
        for name, (_, label) in REFERENCES.items():
            own = [gap for gap in found if gap["against"] == name]
            passes = compare.passes(own, SETTINGS["near_tie"], SETTINGS["end_tokens"])
            failed += [] if passes else [f"{key}B against {label}"]
            print(f"{key}B against {label}: {len(rows) - len(own)} of {len(rows)} rows the same, "
                  f"{len(own)} with a gap; passes: {passes}")
        for gap in found:
            ended = gap["candidates"][0] in SETTINGS["end_tokens"]
            first = next((label for side, label in (("witness", "the witness"), ("reference", "the reference"))
                          if gap[side] == gap["candidates"][0] or (ended and gap[side] == compare.ENDED)),
                         "neither")
            print(f"  row {gap['row']}\t{REFERENCES[gap['against']][1]}\tinput {gap['input_tokens']}"
                  f"\tposition {gap['position']}\tmargin {gap['margin']:.4f}\tbest candidate: {first}"
                  f"\t{gap['classed']}")
    sys.exit(f"control.py: gaps to explain: {', '.join(failed)}" if failed else 0)


def isolation(replay, key, requests):
    played = load(replay / key / "isolated.json")
    return {"request": compare.digest(requests[played["control"]]["input"]),
            "plays": {name: compare.digest(tokens) for name, tokens in played["plays"].items()},
            "cancelled": played["stopped"] == CANCELLED}


def base(replay, evaluation):
    kept = {name: SETTINGS[name] for name in KEPT_SETTINGS}
    models = {}
    for key in SETTINGS["models"]:
        rows, outputs, environment = replayed(replay, evaluation, key)
        own = compare.base_of(key, rows, outputs, kept, environment)
        own["isolation"] = isolation(replay, key, load(evaluation / key / "requests.json"))
        faults = (compare.base_faults(own, rows, SETTINGS["digest_digits"])
                  + compare.isolation_faults(own["isolation"], SETTINGS["digest_digits"]))
        if faults:
            raise SystemExit(f"control.py: the base of {key} cannot be kept: {faults}")
        models[key] = own
    BASE.write_text(json.dumps({"about": ABOUT, "models": models}, indent=1) + "\n")
    print(f"control.py: base.json holds {', '.join(f'{len(own['rows'])} rows for {key}B' for key, own in models.items())}")


def check(replay, evaluation):
    failed = False
    for key, own in load(BASE)["models"].items():
        rows, outputs, environment = replayed(replay, evaluation, key)
        faults = compare.base_faults(own, rows, SETTINGS["digest_digits"])
        result = compare.replay_faults(own, rows, outputs, environment)
        if result["environment"]:
            print(f"{key}B: the environment changed, replay the witness first: {result['environment']}")
        else:
            print(f"{key}B: {len(rows) - len(result['rows'])} of {len(rows)} rows give the hashes of the base"
                  + (f"; other tokens on rows {result['rows']}" if result["rows"] else ""))
        again = isolation(replay, key, load(evaluation / key / "requests.json"))
        if not result["environment"] and again != own["isolation"]:
            print(f"{key}B: the control request, replayed after other requests, left the base")
            failed = True
        failed |= bool(faults or result["environment"] or result["rows"])
    sys.exit(int(failed))


if __name__ == "__main__":
    ACTIONS = {"order": order, "card": card, "gaps": gaps, "base": base, "check": check}
    ACTIONS[sys.argv[1]](*(pathlib.Path(argument) for argument in sys.argv[2:]))
