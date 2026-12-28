# Profiler l’attention et vérifier les scores de Bonsai

Le diagnostic suit [les résultats de la #50](../../../icm/runs/s6-gpu-variants/03-validation.md).
Il sépare trois questions. Que coûte une synchronisation dans un groupe ?
Que change le regroupement des têtes ? L’effet mesuré sur la première passe
se retrouve-t-il dans le temps de génération ? Aucun réglage automatique
du moteur ne dépend de ces mesures.

Le [banc de calibrage](../IMPACT.fr.md) mesure les quatre stratégies
de lecture du cache dans un seul worker sur Intel à contexte plein.

## Résultat sur ce PC

Sur Intel Xe-LPG, les trois sessions du [test complémentaire](../../../icm/runs/s6-attention-profile/03-validation.md#follow-up-on-the-16th-stripe)
montrent le même changement entre 480 et 481 positions. À 480 positions,
le partage KV augmente le temps de la première passe de 2,60 %. À 481,
il le réduit de 10,75 %. À 512, la réduction atteint 20,44 %. Sur une
génération complète de 384 + 128 tokens, le débit progresse de 2,10 %
et la durée totale baisse de 7,8 ms. À 128 + 128, le débit baisse de
1,75 %. La suppression d’une barrière seule ne donne pas de gain stable.
Le moteur conserve son réglage initial.

Les [mesures GPU](timings.csv), les [générations](generation.csv) et
les [erreurs de score](quality.csv) correspondent à ces essais. Les
[conditions de mesure](../../../icm/runs/s6-attention-profile/03-validation.md)
précisent les limites et les contrôles numériques.

## Cinq contrôles

Chaque bande contient au plus 32 positions. Les dimensions ci-dessous
sont celles d’une bande. Le nombre de groupes est multiplié par le
nombre de bandes visibles. Le shader de combinaison ne change pas.

| Noyau | Groupes × fils | Barrières par groupe | Comparaison |
|---|---:|---:|---|
| `original` | 16 × 128 | 4 | Une requête par groupe, les poids du softmax remplacent les scores. |
| `scratch` | 16 × 128 | 4 | Les poids sont écrits dans le tableau des produits partiels déjà consommés. |
| `recycle` | 16 × 128 | 3 | Même stockage que `scratch`. La lecture du maximum et l’écriture des poids portent sur deux tableaux distincts. |
| `twin` | 8 × 256 | 3 | Deux demi-groupes indépendants par paire de requêtes. Les lectures K/V restent dupliquées dans le code. |
| `shared` | 8 × 128 | 3 | Les deux requêtes partagent les lectures de chaque clé et valeur. Elles gardent leurs propres sommes et maxima. |

Le couple `scratch` et `recycle` ne diffère que par une barrière.
Les tableaux de travail occupent 640 octets pour les trois premiers
noyaux, 1 280 pour les deux autres. `twin` conserve le nombre total de
fils de `recycle`, modifie la taille des groupes et la portée de chaque
barrière. Il sert de contrôle synthétique. Le nombre de groupes ne
révèle ni les registres alloués ni le taux d’occupation matériel. Les
lectures logiques de la même valeur peuvent bénéficier des caches.

## Horodatage GPU

Lancer depuis la racine du dépôt. Utiliser Node avec Playwright, Chrome
et les [paramètres Vulkan du banc](../../../icm/runs/s5-resident-decode/03-validation.md)
dans `CHROME_ARGS`. Exporter `CHROME` et `VENDOR` (`intel` ou `nvidia`).
Le profilage demande `timestamp-query` et 256 fils par groupe sur un
adaptateur matériel. Il échoue si les prérequis manquent. Le moteur de
génération ne demande toujours aucune de ces capacités supplémentaires.

```sh
scripts/build_web.sh
node --test research/prefill/tests/plan.mjs research/prefill/tests/profile.mjs
xvfb-run -a node research/prefill/profile/run.mjs
node research/prefill/profile/summary.mjs "$VENDOR"
```

[run.mjs](run.mjs) charge le [navigateur local](browser.mjs), teste les
[cinq noyaux](kernels.mjs) face à une [référence F64](../tests/attention.mjs)
avec des valeurs sentinelles hors préfixe, puis appelle [time.mjs](time.mjs).
Les données sont synthétiques. Le calcul répète la première passe avec
les mêmes valeurs F32, sur un cache chaud. Une seule couche, sans
combinaison des bandes, sans projections ni lecture CPU entre deux
lancements du même lot. Chaque longueur reçoit un nombre de répétitions
commun aux cinq contrôles, doublé de 128 à 8 192 jusqu’à obtenir au
moins 4 ms par lot de calibration. Après cinq tours de chauffe, 30 tours
chronométrés déplacent chaque noyau six fois à chaque rang. Une mesure
de moins de 1 ms pour le lot entier invalide la série.

[summary.mjs](summary.mjs) relit les observations, vérifie l’ordre et
écrit les médianes et écarts absolus médians dans
`artifacts/attention-<vendor>.csv`. Conserver les fichiers JSON et CSV
sous des noms distincts pour chaque nouvelle session. Les microsecondes
par lancement incluent les dépendances entre écritures répétées et le
coût des commandes dans la passe. Ne pas les convertir en tokens/s.

## Vérification des logits

Définir `TACOSGPU_BONSAI_GGUF` sur le [GGUF vérifié](../../../docs/MODEL.md)
et compiler le worker comme ci-dessus. La référence scalaire traite
uniquement les 13 entrées publiques marquées `plain`.

```sh
cargo test --locked --offline -p tacosgpu-bench --example prompt_scores
cargo run --release --locked --offline -p tacosgpu-bench --example prompt_scores \
  > artifacts/reference.bin
xvfb-run -a node research/prefill/profile/quality.mjs artifacts/reference.bin
```

[Le programme Rust](../../../crates/tacosgpu-bench/examples/prompt_scores.rs)
charge le modèle validé et repart d’un cache vide pour chaque ligne.
Il écrit l’en-tête des identifiants de référence et 151 669 flottants
petit-boutistes. [quality.mjs](quality.mjs) ajoute une lecture de test à
la copie servie en mémoire sur la boucle locale. Il compare les identifiants
d’entrée, la première décision et **tous** les scores du vocabulaire.
La ligne est lue une fois, après la requête d’un token. La copie de test
fait au plus 608 720 octets. Aucun crochet de lecture ne rejoint le moteur
ni les chronométrages. [scores.mjs](scores.mjs) mesure la marge entre les
deux premiers scores, l’erreur absolue maximale, l’erreur quadratique
moyenne après racine et KL(probabilités CPU || probabilités GPU) en nats.
Le fichier `artifacts/quality-<vendor>.json` contient des métriques et
des identifiants publics. Garder les lignes binaires en local. Il s’agit
d’un contrôle du premier choix, sans conclusion sur un corpus complet.

## Génération avec le modèle réel

Les sélecteurs `ATTENTION_SYNC=scratch` et `ATTENTION_SYNC=recycle`
activent séparément les contrôles à une tête dans [le laboratoire](../build.mjs).
Ils exigent les bandes et refusent les options de fusion ou partage.
Sans sélection explicite, le moteur conserve son comportement antérieur.
La comparaison utilise quatre workers résidents en ordre tournant.

```sh
for n in 128 384; do
  COMPARE_PHASE=sync INPUT_TOKENS="$n" xvfb-run -a node research/prefill/compare.mjs
done
```

Le test exige les 128 identifiants de sortie du moteur natif. Le second
cas complète exactement 512 positions. La sélection des modèles et leur
chargement sont exclus des temps rapportés. Les artefacts sont distincts
pour chaque longueur et chaque adaptateur.

## Tranches incomplètes

Le balayage complémentaire répète la mesure juste avant et après
les transitions à 448 et 480 positions, puis entre 481 et 512. Pour
ces dernières longueurs, le nombre de groupes reste constant. Le test
à 512 positions est synthétique. Dans une génération qui réserve une
place à la sortie, le dernier préfixe visible s’arrête à 511.

```sh
xvfb-run -a node research/prefill/profile/run.mjs --tail
node research/prefill/profile/summary.mjs "$VENDOR" --tail
```

[Les longueurs fixes](lengths.mjs) des deux séries appartiennent toutes
au contrôle numérique. Les fichiers `tail-<vendor>.json` et
`tail-<vendor>.csv` restent distincts de la série principale.

## Refaire la trace longue sur CPU

La [fonction de génération des entrées](../../../web/gpu/tests/workload.mjs)
coupe la suite au 384e caractère ASCII, dans un nombre. Le tokenizer du
modèle a été vérifié sur cette chaîne exacte. Le choix de 384 permet de
tester la dernière place du cache avec une génération de 128 tokens.
Exécuter le bloc avec Bash depuis la racine.

```sh
set -eo pipefail
cargo build --release --locked --offline -p tacosgpu-cli
node --input-type=module -e '
  import {workload} from "./web/gpu/tests/workload.mjs"
  process.stdout.write(workload("384").prompt)
' | target/release/tacosgpu --model "$TACOSGPU_BONSAI_GGUF" \
      --context 512 --threads 1 --max-new-tokens 128 --trace-ids \
      >/dev/null 2>artifacts/trace-384.txt
test "$(tail -1 artifacts/trace-384.txt)" = "stop Limit"
test "$(grep -c '^token ' artifacts/trace-384.txt)" = 128
awk '/^token / { printf "%s%s", sep, $2; sep=" " }' artifacts/trace-384.txt | sha256sum
```
