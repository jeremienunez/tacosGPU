# Calibrer le partage du cache sur le GPU présent

Cette expérience de décodage WebGPU INT8 chronomètre la première passe
d’attention au chargement du modèle. Chaque worker conserve sa décision
pour toutes ses requêtes. Il ne consulte ni le nom du GPU ni les données
de l’utilisateur. Le préremplissage, le chemin F32, le moteur standard et
le [mode adaptatif à seuil fixe](ADAPTIVE.fr.md) restent inchangés.

Le [contrôle dans un worker unique](IMPACT.fr.md) isole le gain du
calibrage sur Intel Xe-LPG et son coût au chargement.

## Construire et vérifier

Depuis la racine avec les [outils du laboratoire](README.md), générer
les workers dans des dossiers séparés. Le profil à quatre voies sur
Android reste un choix explicite, indépendant du seuil d’attention.

```sh
scripts/build_web.sh
SHARE_KV=0 node research/prefill/build.mjs artifacts/control
SHARE_KV=calibrate node research/prefill/build.mjs artifacts/tuned
PREFILL_PROFILE=four SHARE_KV=calibrate node research/prefill/build.mjs artifacts/phone-tuned
node --test research/prefill/tests/calibrate.mjs research/prefill/tests/device.mjs
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
ADAPTIVE_DEMO=1 node web/standalone/build.mjs artifacts/tuned artifacts/TacosGPU-PC.html
ADAPTIVE_DEMO=1 node web/standalone/build.mjs artifacts/phone-tuned artifacts/TacosGPU-OnePlus.html
```

Ouvrir la page avec le GGUF de Bonsai 1.7B Q1_0. Le bouton « Contexte
plein » prépare 384 tokens d’entrée et 128 en sortie. Les exports JSON
et CSV donnent le seuil, le nombre de longueurs testées, le motif de
la décision, la durée de calibrage et les prédictions planifiées avec
partage. Un seuil absent signifie que le noyau d’origine reste actif.

Pour le PC, suivre les [réglages des GPU](../../icm/runs/s5-resident-decode/03-validation.md)
et la [préparation de BitGPU](../../docs/WEBGPU_GENERATION.md#longer-paired-input).
Renseigner notamment `VENDOR`, `CHROME`, `CHROME_ARGS`, `NODE_PATH`,
`TACOSGPU_BONSAI_GGUF`, `BITGPU_MODULE` et `BITGPU_REPO`. Garder un
répertoire par session. Les contrôles de scores sont hors chronomètre.

```sh
SHARE_KV=calibrate xvfb-run -a node research/prefill/tests/switch.mjs
for i in 1 2 3; do
  lengths="128 384"
  if [ "$i" = 2 ]; then lengths="384 128"; fi
  for n in $lengths; do
    INPUT_TOKENS="$n" PRECISION=int8 FLAGS="$CHROME_ARGS" xvfb-run -a \
      node web/gpu/tests/comparison.mjs artifacts/tuned "artifacts/paired/$i"
  done
done
```

## Décision

Le [worker](calibration.mjs) remplit temporairement une couche du cache
KV avec quatre Mio de valeurs synthétiques et initialise une requête
d’attention. Il vide les zones utilisées avant la première génération.
Le plan explicite reste à 360 846 312 octets de buffers GPU. Il exclut
la mémoire du pilote, la copie temporaire sur CPU et le reste du
navigateur. Il ne mesure donc pas le pic de mémoire.

La [règle](calibrate.mjs) utilise le temps écoulé entre soumission et
fin des travaux en file. Aucun compteur matériel optionnel n’est requis.
Après deux paires de chauffe, chaque longueur est testée quatre fois,
deux fois dans chaque ordre. Chaque paire exécute autant de répétitions
par noyau, entre 1 et 512. Une victoire demande au moins trois paires
sur quatre, un écart médian de 0,15 ms par lot et un gain médian d’au
moins 6 % et deux écarts absolus médians. Ce filtre limite les choix
dus au bruit, sans garantir le meilleur temps de génération.

La recherche commence à 481 et 511 positions visibles. Si les deux
favorisent le partage, elle remonte par bandes de 32 tant que le gain
reste net. Si seule la fin gagne, elle vérifie 505 puis 497. La
décision vaut pour les 28 couches d’une prédiction. Avec 384 tokens
d’entrée, les 128 prédictions vont de 384 à 511. Un seuil de 497 en
concerne donc 15. Avec 128 tokens d’entrée, la dernière position est 255.

Le budget de 400 ms est vérifié entre les lots. Un lot déjà soumis va
à son terme. L’initialisation et le nettoyage s’ajoutent à ce délai.
Un dépassement, un chronométrage invalide ou une fin de contexte
incertaine conserve le chemin d’origine. Un échec de préparation du
pipeline optionnel laisse le premier pipeline disponible. Une perte
de périphérique interrompt l’opération.

## Comparaison avec BitGPU

Le [protocole et les contrôles](../../icm/runs/s6-device-calibration/03-validation.md)
distinguent le pilote initial de la version affinée. Chaque ligne du
[CSV par session](profile/calibration.csv) indique la version, le GPU,
l’entrée, le choix du worker et les résultats des cinq paires mesurées.
Le tableau résume uniquement la version affinée. Chaque cellule donne
TacosGPU puis BitGPU. Les temps excluent le chargement du modèle.

| GPU | Entrée | Décodage en tok/s | Premier token en ms | Requête en ms |
|---|---:|---:|---:|---:|
| OnePlus Adreno 840 | 128 | 120,50 / 99,06 | 399,1 / 1 355,3 | 1 453,5 / 2 640,2 |
| OnePlus Adreno 840 | 384 | 106,34 / 86,64 | 1 207,6 / 4 203,3 | 2 402,6 / 5 671,4 |
| Intel Xe-LPG | 128 | 131,59 / 91,05 | 267,6 / 276,2 | 1 234,4 / 1 669,6 |
| Intel Xe-LPG | 384 | 107,12 / 83,09 | 901,5 / 903,7 | 2 087,0 / 2 429,0 |
| RTX 5070 Ti Laptop | 128 | 500,39 / 413,41 | 55,9 / 58,3 | 309,3 / 367,4 |
| RTX 5070 Ti Laptop | 384 | 454,87 / 373,42 | 185,7 / 180,1 | 464,9 / 518,7 |

Sur PC, chaque valeur est la médiane des médianes de trois sessions.
Le OnePlus a gardé le même worker pour les deux entrées. Le premier
token de l’entrée longue arrive plus tard sur RTX avec TacosGPU.
Dans les 70 paires chronométrées, le décodage et la durée totale sont
à l’avantage de TacosGPU.

Le calibrage prend 177,9 ms sur le OnePlus, 331,4 ms en médiane sur
Intel et 93,2 ms sur RTX. Sur Intel à 384 tokens, les trois sessions
ont partagé les lectures sur 0, 15 et 7 positions. Aucune autre
série n’a effectivement partagé de lecture. Les résultats portent sur
les moteurs complets. Ils ne permettent pas d’attribuer l’écart au
calibrage. Il reste expérimental.
