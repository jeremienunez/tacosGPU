# Partage permanent du cache KV sur RTX et Adreno

Le premier témoin est le laboratoire TacosGPU avec une tête par groupe.
La variante testée fait lire les clés et valeurs communes à deux têtes
d’une même couche, pour chaque position de décodage. Le second témoin,
BitGPU, sert à comparer deux moteurs complets. Le test ne réutilise
aucun préfixe entre requêtes.

## Décodage en tokens par seconde

| GPU | Entrée | Partage KV | Origine | BitGPU | Écart face à l’origine | Écart face à BitGPU |
|---|---:|---:|---:|---:|---:|---:|
| RTX 5070 Ti Laptop | 128 | 543,78 | 552,17 | 425,03 | -1,52 % | +27,49 % |
| RTX 5070 Ti Laptop | 384 | 524,04 | 527,74 | 396,57 | -0,70 % | +32,17 % |
| Adreno 840 | 128 | 118,72 | 118,04 | 93,41 | +0,61 % | +27,17 % |
| Adreno 840 | 384 | 105,60 | 103,93 | 81,93 | +1,56 % | +28,67 % |

Sur RTX, le partage a allongé la durée médiane appariée de 1,10 %
puis de 0,88 %. Sur le OnePlus il a raccourci les douze comparaisons,
avec une baisse médiane de 0,74 % puis de 0,70 %. Le partage a gagné
les 48 comparaisons de durée face à BitGPU. Sur RTX à 384 tokens, BitGPU
a toutefois donné le premier token plus vite en médiane.

Chaque chiffre résume les requêtes à modèle déjà chargé. Les écarts
sont calculés pour chaque tour avant de prendre la médiane des six
tours. Sur RTX, on prend ensuite la médiane des trois sessions par
longueur. Le OnePlus a effectué une session avec refroidissement. Les
résultats du moteur complet face à BitGPU et le gain propre au partage
répondent à deux questions différentes.

Les [mesures de validation](../../icm/runs/s6-permanent-kv/03-validation.md)
détaillent le premier token, les durées, les contrôles de température,
les interruptions et les limites. Les [requêtes individuelles](profile/sharing-requests.csv)
et les [sessions](profile/sharing-sessions.csv) incluent les deux
longueurs. Les colonnes `*_vs_*_pct` mesurent la variation relative du
partage face au témoin. Une baisse de durée et une hausse de débit sont
favorables. Les colonnes `*_mad` donnent l’écart absolu médian des
variations en points de pourcentage.

## Reproduire les calculs

Depuis la racine du dépôt, ces commandes relisent les données publiques
sans modèle, navigateur ni accès réseau.

```sh
node --test research/prefill/tests/sharing.mjs
node research/prefill/profile/sharing.mjs
```

Pour reconstruire les quatre workers, utiliser les [outils du laboratoire](README.md)
et les mêmes [entrées](../../web/gpu/tests/workload.mjs).

```sh
scripts/build_web.sh
SHARE_KV=0 node research/prefill/build.mjs artifacts/control
SHARE_KV=1 node research/prefill/build.mjs artifacts/shared
PREFILL_PROFILE=four SHARE_KV=0 node research/prefill/build.mjs artifacts/phone-control
PREFILL_PROFILE=four SHARE_KV=1 node research/prefill/build.mjs artifacts/phone-shared
```

Le dossier local du rapport contient les pilotes Chrome et ADB pour
une nouvelle campagne, les relevés des capteurs et les métadonnées
de contrôle. Les temps sont obtenus avec trois workers distincts.
Le [test Intel](IMPACT.fr.md) utilisait un seul worker pour comparer
les politiques avec les mêmes buffers. Une variation inférieure à
quelques pour cent mérite une nouvelle mesure dans un worker unique
et sur plusieurs textes avant une modification du comportement par défaut.
