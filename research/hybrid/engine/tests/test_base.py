"""Scenarios y02, y05 and y06: a base of hashes, a replay against it, a control request."""
import copy
import json
import pathlib

import compare

ENGINE = pathlib.Path(compare.__file__).parent
BASE = ENGINE / "base.json"
DIGITS = compare.SETTINGS["digest_digits"]
PLAYS = compare.SETTINGS["first_request_plays"]
REQUESTS = [{"input": [1, 2, 3], "limit": 4}, {"input": [4, 5], "limit": 2}, {"input": [6], "limit": 1}]
OUTPUTS = [[7, 8], [1], [2, 3, 4]]
ENVIRONMENT = {"browser": "a browser", "vendor": "a vendor", "architecture": "a family",
               "gpu": "a card", "driver": "a driver"}
SETTINGS = {"token_limit": 4}


def made():
    return compare.base_of("a model", REQUESTS, OUTPUTS, SETTINGS, dict(ENVIRONMENT))


def kept():
    """The bases of the repository, by model: none before the first replay."""
    return json.loads(BASE.read_text())["models"] if BASE.exists() else {}


def bdd_y05_base_file():
    # Étant donné la base d'empreintes d'un modèle
    base = made()
    # Quand je la contrôle face au corpus
    # Alors chaque requête du corpus y est une seule fois, avec ses réglages, le navigateur et le GPU
    assert compare.base_faults(base, REQUESTS, DIGITS) == []
    # Et une requête absente, en trop ou changée d'un token fait échouer le contrôle
    absent, extra, changed = copy.deepcopy(base), copy.deepcopy(base), copy.deepcopy(REQUESTS)
    absent["rows"].pop()
    extra["rows"].append(dict(extra["rows"][0]))
    changed[1]["input"][0] += 1
    for faulty, corpus in ((absent, REQUESTS), (extra, REQUESTS), (base, changed)):
        assert compare.base_faults(faulty, corpus, DIGITS), "a hole or a row in excess is accepted"
    for name in compare.ENVIRONMENT:
        blind = copy.deepcopy(base)
        del blind["environment"][name]
        assert compare.base_faults(blind, REQUESTS, DIGITS) == [f"the environment does not say its {name}"]
    silent = copy.deepcopy(base)
    silent["settings"] = {}
    assert compare.base_faults(silent, REQUESTS, DIGITS)
    # Et la base ne contient ni texte ni identifiant de réponse
    for extra_field in ({"text": "an answer"}, {"tokens": OUTPUTS[0]}):
        told = copy.deepcopy(base)
        told["rows"][0].update(extra_field)
        assert compare.base_faults(told, REQUESTS, DIGITS)
    worded = copy.deepcopy(base)
    worded["rows"][0]["output"] = "an answer"
    assert compare.base_faults(worded, REQUESTS, DIGITS) == ["row 0 holds something that is not a hash"]
    for model, own in kept().items():
        first = [row["request"] for row in own["rows"][:PLAYS]]
        assert len(set(first)) == 1 and len(own["rows"]) > PLAYS, model
        others = [{"input": [index]} for index in range(len(own["rows"]) - PLAYS)]
        stand_in = copy.deepcopy(own)
        for row, request in zip(stand_in["rows"], compare.rows([{"input": []}] + others, PLAYS)):
            row["request"] = compare.digest(request["input"])
        assert compare.base_faults(stand_in, [{"input": []}] * PLAYS + others, DIGITS) == [], model


def bdd_y06_environment_changed():
    # Étant donné une base relevée avec un navigateur et un pilote
    base = made()
    for name in ("browser", "driver"):
        # Quand je la rejoue avec une autre version de l'un d'eux
        now = dict(ENVIRONMENT, **{name: "another"})
        wrong = [list(output) + [0] for output in OUTPUTS]
        result = compare.replay_faults(base, REQUESTS, wrong, now)
        # Alors le résultat signale ce changement avant tout écart
        assert result["environment"] == [f"{name}: {ENVIRONMENT[name]} became another"]
        # Et le témoin est rejoué dans le même environnement avant d'accuser le moteur
        assert result["rows"] is None, "a gap is reported in a changed environment"
    same = compare.replay_faults(base, REQUESTS, OUTPUTS, dict(ENVIRONMENT))
    assert same == {"environment": [], "rows": []}
    moved = [OUTPUTS[0], OUTPUTS[1] + [0], OUTPUTS[2]]
    assert compare.replay_faults(base, REQUESTS, moved, dict(ENVIRONMENT))["rows"] == [1]


def bdd_y02_replay_isolated():
    # Étant donné une requête de contrôle
    output = compare.digest(OUTPUTS[0])
    # Quand je la joue seule, après une plus longue, après une plus courte et après une annulée
    record = {"plays": {name: output for name in compare.PLAYS}, "cancelled": True}
    # Alors ses tokens sont identiques d'un passage à l'autre
    assert compare.isolation_faults(record, DIGITS) == []
    for name in compare.PLAYS[1:]:
        other = copy.deepcopy(record)
        other["plays"][name] = compare.digest(OUTPUTS[1])
        assert compare.isolation_faults(other, DIGITS) == [
            f"the play {name} gave other tokens than the play {compare.PLAYS[0]}"]
        del other["plays"][name]
        assert compare.isolation_faults(other, DIGITS) == [f"the play {name} is missing"]
    assert compare.isolation_faults(dict(record, cancelled=False), DIGITS)
    # Et le témoin ne rend aucun score : seuls ses tokens sont tenus, par leur empreinte
    for model, own in kept().items():
        assert compare.isolation_faults(own["isolation"], DIGITS) == [], model
