"""Scenarios y03 and y04: the first gap and nothing after it, then its class."""
import compare

WITNESS = [1, 2, 3, 4, 5]
RANKED = [(4, -0.25), (7, -0.5), (6, -3.0)]
NEAR = compare.SETTINGS["near_tie"]
END = compare.SETTINGS["end_tokens"][0]


def bdd_y03_first_gap():
    # Étant donné une requête où le témoin et la référence CUDA divergent
    reference = [1, 2, 3, 7, 6]
    asked = []

    def ranked(prefix):
        asked.append(list(prefix))
        return RANKED

    # Quand je compare les deux suites
    gap = compare.described(WITNESS, reference, ranked)
    # Alors le relevé donne la position du premier écart, le choix de chacun, les deux meilleurs candidats et leur marge
    assert gap == {"position": 3, "witness": 4, "reference": 7, "candidates": [4, 7],
                   "margin": RANKED[0][1] - RANKED[1][1]}
    # Et la marge est calculée hors chronométrage, sur le préfixe commun
    assert asked == [WITNESS[:3]], "the candidates are asked once, for the common prefix"
    # Et une suite plus courte que l'autre compte comme un écart
    short = compare.described(WITNESS, WITNESS[:2], ranked)
    assert (short["position"], short["witness"], short["reference"]) == (2, 3, compare.ENDED)
    assert compare.first_gap(WITNESS[:2], WITNESS) == 2
    assert compare.described(WITNESS, list(WITNESS), ranked) is None
    assert len(asked) == 2, "equal sequences ask for no candidate"


def gap(witness, reference, candidates, margin):
    return {"position": 0, "witness": witness, "reference": reference,
            "candidates": candidates, "margin": margin}


def bdd_y04_gap_class():
    # Étant donné la marge d'un écart et le seuil de quasi-égalité
    under, over = NEAR / 2, NEAR * 2
    # Quand je classe l'écart
    # Alors il est « quasi-égalité » seulement si les deux choix sont les deux meilleurs candidats et si la marge est sous le seuil
    tie = gap(4, 7, [7, 4], under)
    assert compare.classed(tie, NEAR) == compare.NEAR_TIE
    explain = [gap(4, 7, [7, 4], over), gap(4, 7, [7, 4], NEAR), gap(4, 7, [7, 5], under),
               gap(4, 7, [5, 4], under), gap(4, compare.ENDED, [4, 7], under),
               gap(4, 7, [7, 4], None), gap(4, 7, [7], under), gap(4, 4, [4, 7], under)]
    ended = gap(4, compare.ENDED, [END, 4], under)
    assert compare.classed(ended, NEAR, [END]) == compare.NEAR_TIE, "an end is a choice like another"
    explain += [ended, gap(4, compare.ENDED, [END, 4], over), gap(4, compare.ENDED, [7, 4], under)]
    # Et sinon il est « à expliquer » et le contrôle échoue pour ce modèle
    for one in explain:
        ends = [END] if one["margin"] == over or END not in one["candidates"] else []
        assert compare.classed(one, NEAR, ends) == compare.TO_EXPLAIN, one
        assert not compare.passes([tie, one], NEAR)
    assert compare.passes([tie, tie], NEAR) and compare.passes([], NEAR)
