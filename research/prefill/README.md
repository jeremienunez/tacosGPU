# Bonsai · expériences WebGPU sur les entrées longues

Prototype INT8 optionnel. [Mesures et limites](../../icm/runs/s6-prefill-lab/03-validation.md).
La commande habituelle de compilation conserve le moteur de référence.
Le correctif du nombre de groupes pour Xe-LPG s’applique aux deux versions.

Sur Android, consulter [le profil optionnel pour Adreno 840 et la revue
arXiv et PubMed](ADRENO.fr.md). Les [mesures OnePlus](oneplus.csv)
distinguent le profil générique, le pilote à quatre voies et la
confirmation contre BitGPU.

Les [deux expériences de décodage](DECODE.fr.md) isolent la fusion
des opérations et le partage du cache entre têtes. Elles sont
désactivées par défaut. Le [test du partage permanent](PARTAGE.fr.md)
compare cette variante à l’original et à BitGPU sur RTX et Adreno.

Le [profilage de la première passe d’attention](profile/README.md)
mesure séparément les barrières et le regroupement des têtes. Le même
guide décrit la vérification des scores des entrées en texte brut et
le test de génération à la limite du contexte.

Le [sélecteur adaptatif](ADAPTIVE.fr.md) teste une bascule à la
seizième bande sur Intel Xe-LPG. Le mode reste optionnel.
Le [calibrage par appareil](CALIBRAGE.fr.md) compare les noyaux
au chargement sur le GPU présent. Les essais incluent le OnePlus,
la RTX et le GPU intégré Intel face à BitGPU.

## Sélection expérimentale par famille WebGPU

Le [test sur cinq entrées](ARCHITECTURE.fr.md) confirme le gain
du partage sur Intel. L’essai Adreno n’a pas confirmé le gain
précédent. Sur RTX, le profil de projection a changé le choix du
45ᵉ token en français.

Avec `SHARE_KV=architecture`, le [sélecteur](architecture.mjs) essaie le
partage permanent sur les adaptateurs matériels déclarant exactement
`intel` et `xe-lpg`, ou `qualcomm` et `adreno-8xx`. Ce dernier libellé
recouvre plusieurs modèles possibles. Les résultats d’un OnePlus ne
s’étendent donc pas à toute cette famille. Les RTX, les adaptateurs
logiciels, les libellés inconnus ou incomplets et les échecs de
compilation du noyau optionnel conservent le noyau d’origine.

La décision reste fixe pour un graphe. Elle concerne les prédictions
INT8 et laisse inchangés le préremplissage et le choix du nombre de
voies. Le profil à quatre voies sur Android reste une option distincte.
Depuis la racine du dépôt, après `scripts/build_web.sh`, exécuter les commandes suivantes.

```sh
SHARE_KV=architecture node research/prefill/build.mjs artifacts/architecture
PREFILL_PROFILE=four SHARE_KV=architecture node research/prefill/build.mjs artifacts/phone-architecture
node --test research/prefill/tests/architecture.mjs
```

## Ordre des projections sur RTX Blackwell

Les [essais sur les cinq entrées](RTX.fr.md) reproduisent la trace
native du récit français, y compris au-delà du token 45. La médiane
de débit reste très proche du témoin sur les quatre sorties comparables.
Le réglage est expérimental et désactivé par défaut.

Le laboratoire peut essayer une [réduction ordonnée](fma.wgsl)
sur le chemin INT8 de la [stratégie par architecture](ARCHITECTURE.fr.md).
Ce réglage conserve seize voies par paire de lignes et sépare chaque
produit de son coefficient jusqu’à l’accumulation. Les quatre sommes
partielles suivent l’ordre du profil à quatre voies. Les voies de
projection et le partage des lectures KV restent indépendants.

```sh
SHARE_KV=architecture RTX_REDUCTION=fma node research/prefill/build.mjs artifacts/rtx-fma
node --test research/prefill/tests/rtx.mjs
```

Le champ `gpu.projectionReduction` indique `fma` pour le calcul
sélectionné sur Blackwell et `original` sur les autres GPU.
La [règle WGSL](https://www.w3.org/TR/WGSL/#fma) permet au pilote
d’arrondir séparément la multiplication et l’addition. La concordance
des identifiants doit donc être contrôlée sur le matériel ciblé.

## Reproduire sur PC

Utiliser le [modèle local vérifié](../../docs/MODEL.md), Rust, la cible
`wasm32-unknown-unknown`, Node et Playwright. Définir `CHROME`,
`TACOSGPU_BONSAI_GGUF`, `VENDOR` (`nvidia` ou `intel`), le pilote Vulkan
et `CHROME_ARGS` pour [l’adaptateur choisi](../../icm/runs/s5-resident-decode/03-validation.md).
Le lancement des essais matériels utilise Xvfb sur Linux.

```sh
scripts/build_web.sh
node research/prefill/build.mjs
node --test research/prefill/tests/plan.mjs
PREFILL_LAB=1 HEADED=1 REQUIRE_HARDWARE=1 LONG=1 \
  xvfb-run -a node web/gpu/tests/generation.mjs artifacts/prefill
xvfb-run -a node research/prefill/compare.mjs
```

[compare.mjs](compare.mjs) charge simultanément quatre instances. Réserver
la mémoire de quatre modèles pour ce diagnostic. Chaque worker dispose
de son propre budget. Le script alterne les variantes, démarre le calcul
hors ligne, contrôle les identifiants natifs et écrit
`artifacts/prefill-<vendor>.json`. La première série et les trois suivantes
servent au démarrage et à la chauffe. Les cinq dernières donnent les médianes.
Le temps par token est observé depuis la page, avec les transferts.

Pour le face-à-face, préparer [BitGPU à la révision indiquée](../../docs/WEBGPU_GENERATION.md#desktop-checks-and-reproduction)
et définir les deux variables du moteur externe. Chaque essai charge une
instance par moteur, dans un nouveau navigateur.

```sh
export FLAGS="$CHROME_ARGS"
for n in 128 15; do
  INPUT_TOKENS="$n" PRECISION=int8 xvfb-run -a node web/gpu/tests/comparison.mjs \
    artifacts/prefill artifacts/paired
done
```

Pour essayer le prototype dans une page autonome, réutiliser les outils
du [générateur HTML](../../docs/WEB.md#build-the-offline-page).

```sh
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
node web/standalone/build.mjs artifacts/prefill artifacts/TacosGPU-RD.html
```

## Ce que chaque essai modifie

- [build.mjs](build.mjs) prépare une copie séparée des ressources.
  `SPAN=1` conserve le parcours position par position et `SPLIT=0`
  conserve l’attention initiale. Les autres largeurs admises sont 4, 8
  et 16 (par défaut). Les sélecteurs servent au diagnostic.
- [prompt.mjs](prompt.mjs) spécialise les opérateurs de la version
  épinglée. [panels.wgsl](panels.wgsl) traite deux lignes de poids
  sur quatre positions déjà connues. [graph.mjs](graph.mjs) ordonne
  les passes. Les rotations écrivent les clés et valeurs avant
  l’attention. La position locale ajoute uniquement les positions
  antérieures et la sienne au préfixe visible. Les positions générées
  restent séquentielles. Les opérations flottantes changent d’ordre.
- [stripes.wgsl](stripes.wgsl) partage une tête d’attention en bandes
  de 32 clés. Pour chaque bande, le shader calcule un maximum local,
  un numérateur vectoriel et un dénominateur. Avant de les additionner,
  le second noyau les multiplie par l’exponentielle de la différence
  entre maximum local et maximum global. Il ignore les cases invisibles.
- Les deux modules réutilisent l’espace de travail de 786 432 octets.
  Le préremplissage consomme 2 064 octets d’en-tête et 16 lignes de
  40 448 octets. Les valeurs QKV occupent la partie haute des activations
  avant SwiGLU. Le décodage emprunte 33 280 flottants sur les 151 669
  emplacements des logits avant leur calcul. Aucune allocation GPU
  supplémentaire dans le moteur. Les tests de précision utilisent un
  périphérique distinct et leurs propres buffers.
- [plan.mjs](tests/plan.mjs) vérifie les dimensions et refus.
  [context.mjs](tests/context.mjs) vérifie les fins de groupe et la
  réutilisation. [attention.mjs](tests/attention.mjs) compare les 2 048
  valeurs à une référence en double précision pour 13 longueurs de cache.
  Les cases invisibles contiennent volontairement de grandes valeurs.

Avant une intégration, remplacer les spécialisations textuelles du banc
par des modules partagés et élargir le contrôle de qualité. Le gain CPU,
le pic mémoire total, la consommation, la tenue thermique et ARM restent
hors de cette expérience.
