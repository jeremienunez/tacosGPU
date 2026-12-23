# Projections binaires et mémoire du cache KV

Rapport technique du projet TacosGPU, 23 décembre 2026. La source de référence
est [main.tex](main.tex). Le [résumé sur GitHub](https://github.com/jeremienunez/tacosGPU/blob/main/research/edge/RESULTS.fr.md)
permet de retrouver rapidement les décisions. Ce rapport interne n'a pas fait
l'objet d'une évaluation par les pairs.

## Obtenir le PDF

Dans [Edge research PDF](https://github.com/jeremienunez/tacosGPU/actions/workflows/edge-paper.yml),
ouvrir une exécution réussie et télécharger l'artefact **TacosGPU-Edge**.
La compilation est déclenchée par les changements des sources ou des données
et peut aussi être lancée manuellement.

Sur Overleaf, importer le ZIP des sources, puis choisir `main.tex` comme
document principal et pdfLaTeX comme compilateur. Les quatre fichiers
`main.tex`, `figures.tex`, `results.tex` et `references.bib` suffisent
pour compiler le rapport. BibTeX produit la bibliographie.

Pour compiler localement depuis ce dossier, utiliser l'une des deux commandes
suivantes avec TeX Live et latexmk, ou avec Tectonic.

```sh
latexmk -pdf -interaction=nonstopmode -halt-on-error main.tex
# ou
tectonic main.tex
```

Le résultat est `main.pdf`. TeX Live doit inclure le français, TikZ,
les polices TeX Gyre et Palatino, booktabs, microtype et fancyhdr.
Tectonic récupère ses ressources à la première compilation.

## Contrôler les résultats

```sh
python3 tables.py --check
```

Le script utilise la bibliothèque standard de Python 3. Il compare
[results.tex](results.tex) aux fichiers CSV et JSON du
[jeu de données](https://github.com/jeremienunez/tacosGPU/tree/f4a318d7310d9923703c9e0668aa0a392c550dd8/research/edge/data).
Dans le dépôt ils se trouvent dans `../data/`, dans l'archive dans `data/`.
Le script exploite les durées, les règles de sélection, les volumes, les
simulations d'attention et les scores des deux paires de documents.

Après une nouvelle campagne, exécuter `python3 tables.py`, relire les
conclusions et les axes des figures, réviser les chiffres du texte et la
référence des données, puis recompiler. Le contrôle automatique porte sur
les valeurs générées. Il ne valide ni le récit ni l'interprétation.
Le [protocole expérimental](https://github.com/jeremienunez/tacosGPU/blob/f4a318d7310d9923703c9e0668aa0a392c550dd8/research/edge/README.md)
décrit les mesures et la simulation séparément. La compilation du PDF
ne télécharge aucun poids de modèle.
