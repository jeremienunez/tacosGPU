# Choisir le noyau d’attention à chaque position

Cette expérience du laboratoire INT8 teste une règle issue du
[profilage sur Intel Xe-LPG](profile/README.md). Dans les essais du noyau
isolé, le partage du cache entre têtes devient intéressant sur Intel
au passage de 15 à 16 bandes de 32 positions. Le profil de la RTX
ne justifie pas la même décision. Le moteur standard et le laboratoire
sans option conservent leurs réglages.

## Résultats

Les [405 requêtes](../../icm/runs/s6-adaptive-attention/03-validation.md)
reproduisent les 128 identifiants natifs. Sur Intel à 384 tokens
d’entrée, le mode adaptatif réduit la durée dans deux sessions sur
trois avec des workers distincts. Avec un seul modèle résident, il
réduit la durée dans les trois sessions, de 0,81 % en médiane. Le
partage fixe gagne 4,23 % dans ce même contrôle. Aucune sélection
automatique n’est activée par défaut.

- [Trois workers résidents](profile/selection.csv) sur Intel et RTX.
- [Un worker commun](profile/one-worker.csv) avec les trois stratégies
  alternées sur Intel.

## Règle testée

| Cas | Noyau employé |
|---|---|
| Préremplissage | Chemin fixe du laboratoire |
| Intel Xe-LPG matériel, 1 à 480 positions visibles | Une tête de requête par groupe |
| Intel Xe-LPG matériel, 481 à 511 positions visibles | Deux têtes de requête par groupe, clés et valeurs partagées |
| Autre GPU, identité incomplète, adaptateur logiciel | Une tête de requête par groupe |
| Échec de compilation du noyau supplémentaire | Retour au premier noyau sur le même GPU |
| Calcul en F32 | Chemin de référence inchangé |

Dans [le sélecteur](adaptive.mjs), la longueur visible d’une prédiction
est le nombre de tokens d’entrée plus le nombre de tokens précédemment
générés. Le graphe sélectionne le noyau pour les 28 couches de cette
position. Le curseur suit la requête même lorsqu’une commande GPU
regroupe huit prédictions. Avec 384 tokens d’entrée et 128 en sortie, les
longueurs vont de 384 à 511 inclus. Il y a 97 positions ordinaires puis
31 avec partage. La limite de contexte ne change pas.

L’adaptateur éligible prépare un seul pipeline supplémentaire au
chargement. Les deux noyaux utilisent les mêmes liaisons et écrivent
les mêmes lignes partielles de 130 flottants. La seconde passe de
réduction reste commune. Les buffers explicites totalisent toujours
360 846 312 octets. La mémoire des pipelines dans le pilote et le pic
du navigateur ne sont pas inclus dans ce chiffre.

Le rapport GPU de cette compilation expérimentale ajoute trois champs.

- `attentionMode` vaut `adaptive` si le pipeline est disponible,
  `original` pour un adaptateur non ciblé et `unavailable` si sa
  préparation a échoué.
- `extraPipelineMs` mesure une seule fois la préparation du module
  et du pipeline supplémentaires dans le worker. C’est une partie du
  chargement. Elle ne s’ajoute pas au temps de chaque génération.
- `sharedSteps` compte les positions avec partage enregistrées pour
  la requête, avant une éventuelle fin de séquence anticipée. Des
  calculs spéculatifs peuvent être inclus.

## Compiler les trois versions

Depuis la racine, avec les [outils du laboratoire](README.md).
`SHARE_KV=auto` exige le découpage en bandes. Les expériences de
fusion et de synchronisation sont incompatibles avec ce mode.

```sh
scripts/build_web.sh
SHARE_KV=0 node research/prefill/build.mjs artifacts/control
SHARE_KV=1 node research/prefill/build.mjs artifacts/shared
SHARE_KV=auto node research/prefill/build.mjs artifacts/adaptive
node --test research/prefill/tests/adaptive.mjs
```

Pour une page locale de démonstration, utiliser les [outils de la page
autonome](../../docs/WEB.md#build-the-offline-page).

```sh
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
node web/standalone/build.mjs artifacts/adaptive artifacts/TacosGPU-Adaptive.html
```

## Vérifier et chronométrer

Définir `CHROME`, `CHROME_ARGS`, `TACOSGPU_BONSAI_GGUF`, `VENDOR`
et le pilote Vulkan selon les [réglages des deux GPU](../../icm/runs/s5-resident-decode/03-validation.md).
Exécuter séparément sur Intel puis NVIDIA. Le test de frontière requiert
les dossiers `artifacts/control` et `artifacts/adaptive` créés ci-dessus.

```sh
xvfb-run -a node research/prefill/tests/switch.mjs
for session in 1 2 3; do
  sizes="128 384"
  if [ "$session" = 2 ]; then sizes="384 128"; fi
  for size in $sizes; do
    COMPARE_PHASE=adaptive SESSION="$session" INPUT_TOKENS="$size" \
      xvfb-run -a node research/prefill/compare.mjs
  done
done
node research/prefill/profile/report-selection.mjs "$VENDOR"
```

[Le contrôle des frontières](tests/switch.mjs) compte les grilles
réellement envoyées et compare les 151 669 scores après chaque
requête au noyau témoin. Il teste plusieurs quotas, dont une entrée
de 478 tokens suivie de neuf choix. Les copies de contrôle appartiennent
à ce seul test. Le chronométrage utilise les workers sans instrumentation
de lecture de scores.

Le [comparatif](compare.mjs) charge trois modèles résidents et alterne
l’ordre de chargement entre trois navigateurs neufs par longueur.
Chaque session comporte un premier tour, trois tours de chauffe puis
cinq tours mesurés. L’ordre des trois requêtes tourne à chaque tour.
Les [statistiques](profile/selection.mjs) calculent les médianes de
chaque session, puis la médiane des trois écarts relatifs au témoin.
Cela évite de comparer les temps de deux navigateurs distincts.
Le rapport `artifacts/selection-<vendor>.json` contient les résultats
par session, y compris les régressions.

## Contrôle Intel avec un seul modèle résident

```sh
for session in 1 2 3; do
  SESSION="$session" xvfb-run -a node research/prefill/profile/same-worker.mjs
done
```

[Ce contrôle](profile/same-worker.mjs) change seulement la sélection
des noyaux dans une copie de test servie en mémoire. L’ordre tourne
à chaque appel. Le même worker et les deux pipelines restent chargés.
Cela permet de vérifier si le résultat à 384 tokens dépend du placement
de trois modèles distincts. Aucune commande de forçage n’entre dans les
pages distribuables. Ne pas mélanger ces temps avec le test de chargement.

## Essayer la page sans serveur

```sh
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
ADAPTIVE_DEMO=1 node web/standalone/build.mjs artifacts/adaptive artifacts/TacosGPU-Adaptive.html
```

Ouvrir cette page et choisir le [GGUF local](../../docs/MODEL.md).
Sélectionner **Contexte plein · 384 + 128**, garder INT8 et cliquer
sur **Générer**. Après la réponse, la note indique le nombre de
prédictions avec partage sur Intel Xe-LPG ou le maintien du noyau
d’origine sur les autres GPU. La démonstration expose les mêmes champs
dans les téléchargements JSON et CSV sous les noms `attention_mode`,
`shared_steps`, `scheduled_steps` et `extra_pipeline_ms`. Le temps de
préparation initial est répété pour information à chaque requête.
Ce bouton et ces ajouts au rapport sont réservés à cette compilation.
