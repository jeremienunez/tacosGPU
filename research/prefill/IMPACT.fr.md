# Le calibrage réduit-il la durée d’une génération sur Intel ?

Sur Intel Xe-LPG avec 384 tokens d’entrée et 128 en sortie, le
calibrage économise **10,65 ms par requête** face au noyau d’origine
en médiane appariée. Le partage permanent du cache KV gagne les
24 comparaisons face au mode calibré, avec une avance médiane de
**74,70 ms**. Le seuil fixe de 481 positions est également plus
rapide que le calibrage dans 19 comparaisons sur 24.

Le choix appris à partir de la première passe d’attention intervient
tard dans la réponse. Il conserve le noyau d’origine sur 113 ou 121
des 128 prédictions. Ces résultats portent sur une seule entrée
longue et trois chargements. Ils motivent un essai à d’autres
longueurs avant tout changement du moteur standard.

## Résultats face au noyau d’origine

| Stratégie | Premier token en ms | Débit en tok/s | Durée en ms | Variation du débit | Variation de durée |
|---|---:|---:|---:|---:|---:|
| Noyau d’origine | 902,20 | 107,38 | 2 083,50 | — | — |
| Seuil calibré | 897,90 | 108,63 | 2 069,25 | +0,97 % | -0,51 % |
| Partage permanent | 902,20 | 116,17 | 1 998,05 | +8,49 % | -4,37 % |
| Seuil fixe à 481 | 901,65 | 109,64 | 2 059,65 | +2,36 % | -1,20 % |

## Décision et coût à chaque chargement

| Session | Seuil | Prédictions avec partage | Sondes en ms | Pipeline en ms | Gain par requête en ms | Tours gagnés | Requêtes pour amortir |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 497 | 15 | 325,2 | 5,0 | +20,20 | 8/8 | 17 |
| 2 | 505 | 7 | 330,5 | 5,5 | +1,15 | 5/8 | 293 |
| 3 | 497 | 15 | 316,4 | 5,3 | +10,65 | 7/8 | 31 |

[Résultats par session](profile/impact-sessions.csv) ·
[Requêtes individuelles](profile/impact-requests.csv) ·
[Comparaisons directes du mode calibré](profile/impact-pairs.csv) ·
[Validation](../../icm/runs/s6-calibration-impact/03-validation.md)

Dans le CSV par session, les colonnes `threshold`, `reason` et les
durées de préparation décrivent le modèle résident et se répètent sur
les quatre lignes. La colonne `shared_steps` donne le nombre de
prédictions avec partage réellement planifiées pour chaque stratégie.

Dans la deuxième session, l’écart absolu médian des économies atteint
27,25 ms pour un gain médian de 1,15 ms. L’estimation de 293 requêtes
est donc particulièrement incertaine. Dans les deux autres sessions,
le seuil de 497 a réduit la durée dans 15 comparaisons sur 16.

## Comparaison dans un seul worker

Le test utilise le [modèle local](../../docs/MODEL.md) Bonsai 1.7B Q1_0
et le [cas public](../../web/gpu/tests/workload.mjs) de 384 tokens
en entrée et 128 en sortie. Il vérifie l’empreinte des identifiants
natifs pour chaque génération, y compris les échauffements. Chaque
lancement de Chrome utilise un seul modèle résident et le même jeu
de buffers GPU, soit 360 846 312 octets. Les activations sont INT8 et
le cache KV est F32. Les 28 couches utilisent la même règle à chaque
position. Le changement de seuil a lieu avant la mesure de la requête.
Les deux noyaux restent compilés. Le worker applique la décision réelle
du [calibrage](CALIBRAGE.fr.md) dans le cas `calibrated`.

| Stratégie | Positions visibles avec partage | Nombre de prédictions |
|---|---|---:|
| `original` | Aucune | 0 |
| `fixed481` | 481 à 511 | 31 |
| `shared` | 384 à 511 | 128 |
| `calibrated` | Du seuil appris jusqu’à 511, ou aucune en cas de repli | Variable |

Après un premier tour et un tour de chauffe, huit tours sont mesurés.
Chaque stratégie occupe deux fois chacune des quatre places. Dans un
tour, chaque paire ordonnée de stratégies voisines apparaît deux fois
au total sur les huit tours. Une session correspond à un nouveau
navigateur et à une nouvelle décision de calibrage. Les 24 comparaisons
par stratégie se répartissent donc entre trois décisions indépendantes.

La durée va de l’appel de génération à sa résolution. Le débit utilise
les 127 intervalles entre le premier et le dernier token. Pour chaque
tour, on soustrait la durée de la stratégie à celle du témoin du même
tour. La médiane de ces huit économies donne le gain en millisecondes
pour une session. Un résultat négatif indique un ralentissement. Les
écarts relatifs sont aussi calculés dans chaque tour. Les chiffres
globaux sont les médianes des trois résultats par session. Les
médianes des différentes composantes ne s’additionnent pas forcément.

### Coût au chargement

Pour estimer le nombre de requêtes nécessaires face à l’original, on
divise le temps des sondes et de préparation du pipeline supplémentaire
par l’économie médiane par requête, puis on arrondit à l’entier
supérieur. On laisse le résultat vide si le chemin est identique ou si
l’économie est nulle ou négative. Cette estimation suppose le même
contexte répété au même rythme. Les deux intervalles de préparation
font déjà partie du chargement. Le contrôle suivant mesure séparément
le délai avant la première réponse.

### Première réponse avec chargement

Dans [huit autres lancements de Chrome](profile/impact-startup.csv),
les quatre versions du worker se succèdent dans un ordre équilibré.
Chaque worker charge le même fichier et produit une seule réponse.
Le chronomètre part du chargement du modèle, après sélection du fichier
et import du module principal. Les caches système et pilote restent en
place. Les 32 sorties correspondent à la référence native.

Le calibrage finit après les trois autres versions dans chaque session.
Pour la réponse complète, il ajoute en médiane appariée 166,35 ms face
à l’original, 294,45 ms face au seuil 481 et 302,25 ms face au partage
permanent. Ces [mesures de démarrage](../../icm/runs/s6-calibration-impact/03-validation.md#supplementary-startup-control-at-5ac04d5)
portent sur la même entrée longue. Elles ne déterminent pas le nombre de
requêtes nécessaire pour amortir les sondes en usage réel.

## Reproduire sur Intel Xe-LPG

Renseigner les [paramètres du navigateur et du pilote Vulkan](../../icm/runs/s5-resident-decode/03-validation.md)
dont `CHROME`, `CHROME_ARGS`, `NODE_PATH` pour Playwright et
`TACOSGPU_BONSAI_GGUF`. Depuis la racine du dépôt, exécuter les
sessions à la suite. Chaque appel du [banc](profile/impact-trial.mjs)
prépare une copie de test en mémoire et conserve le résultat dans
`artifacts/impact-1.json`, `impact-2.json` ou `impact-3.json`.

```sh
scripts/build_web.sh
node --test research/prefill/tests/impact.mjs
for session in 1 2 3; do
  VENDOR=intel SESSION="$session" xvfb-run -a node research/prefill/profile/impact-trial.mjs
done
node research/prefill/profile/report-impact.mjs
```

[Le calcul par session](profile/impact.mjs) contrôle la rotation,
l’empreinte des sorties, les nombres de prédictions avec partage et les
horloges. [Le rapprochement des sessions](profile/impact-series.mjs)
vérifie aussi les versions du navigateur et les empreintes des fichiers
servis. [L’export](profile/report-impact.mjs) écrit `artifacts/impact.json`
et trois CSV, par requête, par session et par comparaison avec le mode
calibré. La colonne `same_path` marque les trajets identiques. Une
différence observée dans ces cas donne une indication du bruit de mesure.
