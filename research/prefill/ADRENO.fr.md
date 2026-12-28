# Bonsai dans Chrome sur OnePlus

**Résultat du 28 décembre 2026.** Sur le OnePlus CPH2747 équipé de
l’Adreno 840, quatre voies de calcul par paire de lignes donnent
120,16 tokens/s sur le texte long, contre 76,12 avec le réglage
générique. BitGPU atteint 92,00 tokens/s lors de la comparaison finale.
La taille du groupe de travail reste à 64. Ces quatre voies ne
correspondent ni à quatre cœurs CPU, ni à un plafond d’utilisation du GPU.

## Ce qui a changé

Le [graphe expérimental](graph.mjs) choisissait 16 voies pour le
décodage sur les adaptateurs hors Xe-LPG. Le [produit WGSL](../../web/gpu/products.wgsl)
confie alors quatre paires de lignes à chaque groupe de 64. Avec quatre
voies, ce groupe traite seize paires. Chaque voie travaille sur davantage
de blocs. La réduction à 16 voies comporte une barrière supplémentaire.
Pour les 28 couches et la tête, les grilles passent de 90 880 à 22 784
groupes de projection par position évaluée avec sortie, remplissage
de la grille de vocabulaire compris. Le nombre de lancements de noyaux
reste identique. Ce calcul ne sépare pas les effets des barrières, des
caches et de l’occupation des unités de calcul.

Sur cet appareil, les projections groupées du texte d’entrée utilisaient
déjà quatre voies. Les tranches d’attention de 32 positions, la précision
INT8, le cache KV en F32, le contexte de 512 et les 360 846 312 octets
de buffers GPU restent identiques. La somme flottante peut changer
d’ordre. Le profil reste optionnel.

| Entrée | Décodage générique | Décodage 4 voies | BitGPU apparié | Premier token, 4 voies / BitGPU | Requête, 4 voies / BitGPU |
|---:|---:|---:|---:|---:|---:|
| 15 | 78,79 t/s | 127,24 t/s | 98,34 t/s | 59,1 / 191,6 ms | 1 057 / 1 485 ms |
| 128 | 76,12 t/s | 120,16 t/s | 92,00 t/s | 393,7 / 1 334,2 ms | 1 450 / 2 714 ms |

Cinq paires mesurées par entrée, après démarrage et trois échauffements.
Deux campagnes distinctes comparent le réglage générique puis le profil
à quatre voies au même moteur externe. Leurs fréquences et conditions
thermiques peuvent différer. Le témoin BitGPU est passé de 92,99 à
92,00 t/s sur le cas long. Les deux moteurs utilisent le même GGUF.
Le chronomètre de TacosGPU inclut la tokenisation. BitGPU reçoit les
identifiants vérifiés. [Protocole, empreintes et limites](../../icm/runs/s6-adreno/03-validation.md).

## Ce que suggèrent arXiv et PubMed

Recherche ciblée sur les noyaux WebGPU, l’inférence mobile, l’attention
groupée, les activations binaires et la stabilité thermique. Les trois axes
ont été examinés séparément. Les articles arXiv sont des prépublications.
Les notices PubMed retenues ne mesurent pas Bonsai sur ce téléphone.

1. **Mesuré ici, spécialiser le parallélisme.** [GPU Goldmines, §8.3](https://arxiv.org/html/2610.17321v1#S8.SS3)
   règle les noyaux WebGPU selon le matériel et la forme des matrices.
   L’amélioration rapportée de 1,48× concerne le préremplissage Q4 de
   llama.cpp. Leur décodage reste inchangé. [ShaderNN, PMID 39802630](https://pubmed.ncbi.nlm.nih.gov/39802630/)
   distingue les opérations et les GPU sur des réseaux de vision,
   notamment sur deux OnePlus. Ces travaux motivent le choix du test.
   Les débits ci-dessus proviennent de nos propres essais.
2. **Prochaine expérience, fusionner la sortie de l’attention et la quantification.**
   [ML Drift, §3.7](https://arxiv.org/html/2505.00232v1#S3.SS7)
   sépare les stratégies de préremplissage et de décodage sur des GPU
   mobiles OpenCL. [Song et al., §3.2](https://arxiv.org/html/2610.39761v1#S3.SS2)
   fusionnent la quantification avec ses producteurs en WebGPU Q4A8.
   Chez nous, chaque groupe de `combine` produit 128 valeurs, soit quatre
   groupes INT8 de 32. Produire les plans et les échelles sur place
   supprimerait 28 lancements par position avec sortie, de 370 à 342.
   Comparer les bits, totaux et échelles à l’original avant de chronométrer.
   Tester séparément les 57 normalisations. Une baisse du nombre de
   lancements ne garantit pas une réduction proportionnelle du temps.
3. **Partager K et V entre les deux requêtes d’un groupe.**
   [FlashInfer, annexe A, figure 11](https://arxiv.org/html/2501.01005v1#A1)
   et [Song et al.](https://arxiv.org/html/2610.39761v1#S3.SS2)
   décrivent cette réutilisation. Dans [stripes.wgsl](stripes.wgsl),
   deux têtes voisines pointent vers le même cache. Tester huit groupes
   doubles par bande au lieu de seize simples. Conserver deux maxima et
   deux dénominateurs. À 128 positions, les lectures logiques de K et V
   passeraient de 56 à 28 Mio par pas pour 28 couches. Le trafic physique
   dépend du cache. Sur Adreno, la pression sur les registres et la perte
   de groupes parallèles pourraient annuler le gain.
4. **Réduire les écritures de la tête de sortie.**
   [FlashSampling, §3.2](https://arxiv.org/html/2603.15854v1#S3.SS2)
   réduit les gagnants locaux du vocabulaire. Pour la sélection gloutonne,
   tester un maximum local par tuile, sans bruit ni changement du sampling.
   Préserver les refus des scores non finis et le plus petit ID à égalité.
   Le vecteur de 151 669 scores occupe 606 676 octets. L’arène est partagée
   avec l’attention, la suppression d’une écriture ne libère donc pas
   automatiquement cette quantité de mémoire.
5. **Avant de changer de précision, mesurer les valeurs extrêmes.**
   [BitNet v2, PMID 42525934](https://pubmed.ncbi.nlm.nih.gov/42525934/)
   et [PrefixQuant, PMID 42424198](https://pubmed.ncbi.nlm.nih.gov/42424198/)
   étudient les difficultés des activations à faible précision. Bonsai
   possède déjà des poids fixés. Aucun passage automatique à INT4 ni
   ajout de préfixe. Mesurer par couche et position les amplitudes, les
   marges des deux meilleurs scores et la première divergence en français,
   en code et sur des données multilingues.
6. **Vérifier la durée.** [L’étude thermique indexée sous le PMID 42817295](https://pubmed.ncbi.nlm.nih.gov/42817295/)
   montre une dégradation après plusieurs minutes sur un Raspberry Pi 5
   et une charge de vision. Sur OnePlus, mesurer par minute la fréquence,
   le débit, les températures et les alertes Android. Séparer chaque
   moteur pour attribuer la chauffe. Les essais USB actuels ne permettent
   pas d’estimer les joules par token.

## Reproduire le profil optionnel

Depuis la racine du dépôt, avec les [outils de la page autonome](../../docs/WEB.md#build-the-offline-page)
et le modèle GGUF local séparé.

```sh
scripts/build_web.sh
PREFILL_PROFILE=four node research/prefill/build.mjs artifacts/adreno
node --test research/prefill/tests/plan.mjs
npm ci --prefix web/standalone --ignore-scripts --no-audit --no-fund
node web/standalone/build.mjs artifacts/adreno artifacts/TacosGPU-OnePlus.html
```

Sans la variable, le profil du laboratoire garde son réglage automatique.
Le moteur standard et la voie F32 ne changent pas.
