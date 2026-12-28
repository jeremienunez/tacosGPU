# Décodage INT8 · fusion des opérations et partage du cache KV

Les deux expériences partent du [profil OnePlus](ADRENO.fr.md) et
du [laboratoire PC](README.md). Elles gardent le modèle local, les
poids Q1_0, le cache F32, les bandes de 32 positions, les 512 places
et les 360 846 312 octets de buffers par moteur. Chaque option est
désactivée par défaut. La voie F32 et le worker standard restent inchangés.

## Résultats sur ces deux entrées

La [comparaison avec BitGPU](../../icm/runs/s6-gpu-variants/03-validation.md)
et les [essais mesurés](decode.csv) donnent deux informations distinctes.
Les quatre variantes, témoin inclus, devancent BitGPU en débit médian
sur chaque GPU. En comparant directement la combinaison au témoin,
la variation médiane sur trois sessions PC à 128 tokens d’entrée est de
+0,12 % sur RTX et de −6,42 % sur Intel. Sur le OnePlus, les débits des
deux séries sont proches de 120,3 tokens/s, avec des pauses différentes.
On conserve les deux options pour la recherche.

## Les deux opérations

**Fusion.** Dans [pack.wgsl](pack.wgsl), les 128 fils de chaque groupe
combinent les résultats partiels d’une tête. Ils partagent les valeurs
en mémoire de groupe. Trente-deux fils quantifient quatre composantes
chacun et huit écrivent les plans de bits, les signes, les échelles et
les totaux. La projection de sortie consomme ce résultat directement.
Le chemin fusionné évite de matérialiser dans la mémoire globale une
ligne de 2 048 flottants puis de la relire dans chaque couche. Pour 28
couches, le volume logique évité est de 448 Kio par position avec
sortie. Le trafic physique dépend des caches. Le nombre de lancements
passe de 370 à 342 par position avec sortie. Les normalisations et les
autres quantifications ne changent pas.

**Partage.** Dans [shared.wgsl](shared.wgsl), les requêtes des têtes
2h et 2h+1 utilisent la même tête de clés et valeurs h. Huit groupes
traitent chacun deux requêtes sur une bande au lieu de seize groupes
indépendants. Les maxima, poids, dénominateurs et vecteurs de sortie
restent distincts. La grille couvre exactement les bandes visibles.
Le dernier groupe ignore les positions futures. En contrepartie de
la réutilisation, le noyau doit maintenir deux accumulations et expose
moins de groupes à l’ordonnanceur. Le cache ne change ni de taille
ni de précision.

[variants.mjs](variants.mjs) assemble les passes de manière indépendante.
Avec les deux options, les résultats partiels des 16 requêtes alimentent
la même fusion. Le préremplissage en panneaux ne change pas.

## Reproduire les essais

Depuis la racine, reprendre les [réglages des pilotes](../../icm/runs/s5-resident-decode/03-validation.md)
et compiler [la référence externe épinglée](../../docs/WEBGPU_GENERATION.md#desktop-checks-and-reproduction).
Chaque dossier doit rester distinct afin que les résultats d’un essai
n’écrasent pas les suivants.

```sh
scripts/build_web.sh
node --test research/prefill/tests/plan.mjs
FUSE_PACK=0 SHARE_KV=0 node research/prefill/build.mjs artifacts/control
FUSE_PACK=1 SHARE_KV=0 node research/prefill/build.mjs artifacts/fusion
FUSE_PACK=0 SHARE_KV=1 node research/prefill/build.mjs artifacts/shared
FUSE_PACK=1 SHARE_KV=1 node research/prefill/build.mjs artifacts/combined
PREFILL_LAB=1 HEADED=1 REQUIRE_HARDWARE=1 LONG=1 \
  xvfb-run -a node web/gpu/tests/generation.mjs artifacts/combined
```

Sous Linux, définir `VENDOR` à `nvidia` ou `intel` et exporter
`CHROME_ARGS` pour cet adaptateur avant chaque série. Le premier
programme vérifie les quatre variantes à tour de rôle dans le même
onglet, à 128 tokens d’entrée. Il charge quatre instances. Le second
alterne chaque variante et BitGPU dans un navigateur neuf par couple.

```sh
export FLAGS="$CHROME_ARGS"
COMPARE_PHASE=decode xvfb-run -a node research/prefill/compare.mjs
for size in 128 15; do
  for variant in control fusion shared combined; do
    INPUT_TOKENS="$size" PRECISION=int8 xvfb-run -a \
      node web/gpu/tests/comparison.mjs "artifacts/$variant" "artifacts/paired/$variant"
  done
done
```

Le test PC a inversé l’ordre des variantes pour l’entrée de 15 tokens.
Sur le OnePlus, ajouter `PREFILL_PROFILE=four` aux quatre compilations.
Suivre le [protocole USB](../../icm/runs/s6-adreno/02-implementation.md)
avec un seul couple de moteurs à la fois. Ne pas charger les quatre
instances de la comparaison directe sur le téléphone.

## Critères de contrôle

- [plan.mjs](tests/plan.mjs) vérifie les dimensions, le nombre de
  lancements et les combinaisons interdites, dont la désactivation
  de l’attention par bandes avec une variante active.
- [attention.mjs](tests/attention.mjs) compare les 2 048 sorties aux
  calculs en double précision pour 13 longueurs. Les cases futures
  contiennent des valeurs volontairement excessives.
- [packing.mjs](tests/packing.mjs) compare chaque mot aux deux passes
  initiales sur 14 longueurs, contrôle la précision après décompression
  et vérifie les zones mémoire voisines et le signal d’erreur.
- Les [deux entrées numériques](../../web/gpu/tests/workload.mjs)
  ont chacune une empreinte de 128 identifiants natifs. Un écart
  invalide la comparaison du débit. Le contrôle ne mesure ni la qualité
  sur du texte libre, ni la stabilité sur 30 minutes.
