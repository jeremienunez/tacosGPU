# TacosGPU · Étude Q1_0 sur petites configurations

[Rapport LaTeX et compilation du PDF](paper/) · [Résultats et décisions](RESULTS.fr.md) · [Travaux publiés et dépôts](SOURCES.md) ·
[Mesures brutes](data/) · [Dossier de reprise](../../icm/runs/edge-q1/01-scope.md)

Ces expériences sont séparées du workspace Cargo. Le moteur expérimental
conserve son API, ses tests et son chemin de référence.

## Reproduire les calculs hors ligne

Depuis la racine, avec Python 3.11+ et NumPy 2.3.5 dans un environnement isolé.
Les données sont déjà versionnées. Les trois dernières commandes régénèrent les simulations et les synthèses.

```sh
export OPENBLAS_NUM_THREADS=1
python3 research/edge/test_lab.py -v
python3 research/edge/attention.py
python3 research/edge/analyze.py
python3 research/edge/dispatch.py
```

- [test_lab.py](test_lab.py) vérifie signes, échelles, préfixes, causalité,
  stabilité du softmax, divergence KL, fin de bloc, mémoire et débordement.
- [attention.py](attention.py) fixe 24 graines par longueur de contexte pour
  trois distributions. Il écrit [attention.csv](data/attention.csv).
- [analyze.py](analyze.py) calcule [les volumes](data/memory.csv),
  [les statistiques appariées](data/summary.csv) et résume les journaux modèle.
- [dispatch.py](dispatch.py) énumère les affectations par forme et écrit
  [policies.csv](data/policies.csv). Le coût est une somme de médianes de
  projections isolées. Les entrées de 16 lignes servent à étudier les petites matrices.

## Refaire les mesures Rust

Avec Rust et, pour la seconde commande, Google Chrome et la cible
`wasm32-unknown-unknown` installés. Les exécutables temporaires sont supprimés à la fin.

```sh
bash research/edge/run.sh native
bash research/edge/run.sh chrome
```

Le [workflow de mesure](../../.github/workflows/edge-lab.yml) lance les mêmes
commandes. Les lignes `SAMPLE M K tour erreur [durées]` donnent des microsecondes
par projection. L’ordre correspond aux colonnes du CSV. Le champ erreur est le
maximum sur les méthodes et les lignes vérifiées de la forme. Le banc réserve de
quoi tester toutes les tailles de tables, tandis que le modèle de choix compte
uniquement les entrées consultées par la variante. Chaque test réutilise les mêmes
poids synthétiques, données et sorties, échauffés sur un seul thread.

| Série | ARM64 | x86-64 | Chrome Linux x86-64 | Exécution |
|---|---|---|---|---|
| [Exploration](data/projections.csv), 6 méthodes, 12 tours | Neoverse-N2 | EPYC 9V74 | EPYC 9V45 | [1fe6717](https://github.com/jeremienunez/tacosGPU/actions/runs/51391829109) |
| [Sélection](data/panels.csv), 8 méthodes, 16 tours | Neoverse-V3 | Xeon 8370C | Xeon 6975P-C | [61f8c05](https://github.com/jeremienunez/tacosGPU/actions/runs/51392661991) |
| [Répétition](data/repeat.csv), 8 méthodes, 16 tours | Neoverse-N2 | EPYC 9V74 | EPYC 7763 | [ab57d12](https://github.com/jeremienunez/tacosGPU/actions/runs/51393436233) |

Rust 1.100.1, Chrome 158.0.8127.88, optimisation 3 et LTO, cible native ou
WASM avec SIMD128 autorisé. L'assemblage n'a pas été instrumenté pour compter
les instructions SIMD. Chrome en mode headless, GPU désactivé. L'export CSV
conserve les valeurs du journal arrondies à sept décimales de microseconde.
La première série utilisait un lot plus court. Pour la reproduire, utiliser
le commit correspondant. Les séries suivantes équilibrent les huit positions
de passage (deux rotations) et traitent au moins 33 554 432 poids par mesure.
Une modification ultérieure de visibilité des symboles Rust permet la relecture.

## Sensibilité sur poids réels

Chacune des commandes suivantes télécharge un GGUF public de 248 302 272
octets dans un répertoire temporaire, vérifie son SHA-256 et supprime le modèle
et les vecteurs en sortie. Utiliser Python, NumPy et Rust sur une machine de
recherche avec plusieurs Go de RAM. Le script court utilise quatre séquences
artificielles de 128 positions. Le second utilise 512 positions de chacun des
fichiers publics [PO](../../docs/PO.md) et [FORMAT](../../docs/FORMAT.md).
Le [workflow dédié](../../.github/workflows/edge-probe.yml), lancé à la main, exécute les
deux variantes de précision supplémentaires. `--refine` reprend ces deux
textes et `--holdout` utilise [BDD](../../docs/BDD.md) et
[q1.rs](../../crates/tacosgpu-core/src/q1.rs).

```sh
bash research/edge/probe.sh
bash research/edge/probe.sh --long
bash research/edge/probe.sh --refine
bash research/edge/probe.sh --holdout
```

[first_positions.py](first_positions.py) relance les dix conditions de `--long` sur les deux
textes de `--holdout`, à partir d'un modèle déjà présent.

Le modèle numérique Python lit les plages exactes d'un seul artefact. Il
décompresse une matrice à la fois et simule la quantification suivie de la
déquantification. La mémoire du processus NumPy ne représente pas celle du
futur moteur. Aucun jeton privé, poids ou vecteur intermédiaire n'est versionné.
Les journaux conservés dans les cinq JSON de [data/](data/) donnent l'identifiant de job s'il existe,
les empreintes du modèle et des entrées, la version de NumPy, les contrôles
intermédiaires et les mesures de qualité. Les entrées longues dépendent de la
révision des documents sources. Pour comparer à l'identique, revenir au commit de
la mesure et contrôler les empreintes des identifiants de tokens.

Une relance peut faire varier les arrondis BLAS, les timings et les premiers
choix proches d'une égalité. Comparer les modes au sein d'une même exécution.

| Jeu | Mesure | Source |
|---|---|---|
| 4 × 128 | [probe128.json](data/probe128.json) | [3a47119](https://github.com/jeremienunez/tacosGPU/actions/runs/51392579305) |
| 2 × 512 | [probe512.json](data/probe512.json) | [ab57d12](https://github.com/jeremienunez/tacosGPU/actions/runs/51393436160) |
| 2 × 512 sélection | [refine.json](data/refine.json) | [94ccf76](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689722/job/158798116463) |
| 2 × 512 contrôle | [holdout.json](data/holdout.json) | [94ccf76](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689722/job/158798117088) |
| 2 × 512 premières positions | [probe512_holdout.json](data/probe512_holdout.json) | textes de 94ccf76, Xeon AVX-512 à quatre fils, le 1er janvier 2027 |

La première campagne précède l'ajout de la [relecture Rust](replay.rs).
Les autres incluent cette comparaison. Les fichiers JSON reprennent les
sorties numériques des lignes PROBE, LAYER, TOP_REFERENCE, QUALITY et,
lorsqu'elles existent, CORPUS et REPLAY. La dernière version emploie les
noms de fichiers relatifs à la racine pour CORPUS.
