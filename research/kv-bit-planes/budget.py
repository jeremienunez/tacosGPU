"""Octets gardes et octets lus par token pour Bonsai 1.7B. Un compte du cache exactement juge, pas une vitesse.

Sont comptes : les deux jeux d'echelles d'un code lu en deux fois, la moyenne de chaque page de cles, la page
en cours d'ecriture en F32, les matrices, et la relecture eparse par lignes entieres de 64 octets."""
import csv
import sys

HEADS, WEIGHTS, PAGE, LINE = 28 * 8, 241_861_536, 128, 64      # tetes de cle ; poids relus a chaque token
SIGNS, SCALE, MEAN = 16, 2, 2                       # octets : un plan de 128 signes, son echelle, une moyenne de page
MATRIX = (128 * 128 + 128) * 4                       # par tete et par cote ; sans matrice, la moyenne seule : 128 * 4


def side(rough, full, mean):
    """(octets lus partout, octets du reste, lus pour ce reste) par position pour une cle ou une valeur."""
    if rough == full:
        return full * (SIGNS + SCALE) + mean, 0, 0
    rest = (full - rough) * SIGNS + full * SCALE     # le code complet a ses propres echelles
    return rough * (SIGNS + SCALE) + mean, rest, rest + LINE - 2     # codes serres : en moyenne, une ligne coupee


def planes(t, key, value, part):
    """key, value : (plans lus partout, plans du code complet). part : positions relues par tete de requete."""
    k, v = side(*key, MEAN), side(*value, 0 if value[0] else MEAN)
    past, fixed = t - PAGE, HEADS * (2 * MATRIX + PAGE * 256 * 4)
    kept = HEADS * past * (k[0] + k[1] + v[0] + v[1]) + fixed
    return kept, HEADS * past * (k[0] + v[0] + 2 * part * (k[2] + v[2])) + fixed     # deux tetes disjointes au pire


def flat(t, bits):
    return (HEADS * t * 256 * bits / 8,) * 2


def main():
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(("positions", "format", "garde_Mio", "lu_par_token_Mio", "borne_de_vitesse_face_a_Q8"))
    for t in (512, 2048, 8192, 32768):
        rows = [("F32", flat(t, 32)), ("Q8 par 16 (M1)", flat(t, 9)), ("cles 6 / valeurs 4, par 16", flat(t, 6)),
                ("plans 6/5", planes(t, (6, 6), (5, 5), 0)),
                ("lus 3/3 + 7.65 %", planes(t, (3, 6), (3, 5), .0765))]      # part mesuree avec @u0.5 a 2 048
        rows += [(f"lus {a}/{b} + {100 * part:g} %", planes(t, (a, 6), (b, 5), part))
                 for a, b in ((2, 2), (1, 1), (2, 0), (1, 0)) for part in (.05, .02)]
        base = WEIGHTS + flat(t, 9)[1]
        for name, (kept, seen) in rows:
            out.writerow((t, name, round(kept / 2**20, 1), round(seen / 2**20, 1), round(base / (WEIGHTS + seen), 2)))


if __name__ == "__main__":
    main()
