# Magnitude · code et documents examinés

Lecture du 31 décembre 2026 du dépôt [magnitudedev/magnitude](https://github.com/magnitudedev/magnitude),
figé au commit [`1691bf5`](https://github.com/magnitudedev/magnitude/tree/1691bf504ded3b44e77471c876579bf64304a24b)
du 30 décembre 2026. Licence Apache-2.0. Rien n'a été compilé ni exécuté chez eux :
tout ce qui suit est lu dans leurs fichiers. Leurs chiffres restent attachés à leur
matériel et n'ont pas été refaits ici.

Chaque lien pointe une ligne du commit figé, rouverte et relue pendant la rédaction.
Un constat d'absence (« aucune occurrence », « aucun tableau ») vient d'une recherche
dans le dépôt. Une phrase marquée **non rouvert** vient d'une passe de lecture
automatique : la vérifier avant de s'appuyer dessus.

## Périmètre et maturité

- **Lu.** Hors périmètre : « Older hardware and phone/mobile GPUs are out of scope »,
  [compatibility.md, l. 9-10](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/compatibility.md#L9-L10).
- **Lu.** Trois paliers ARM, NEON, NEON avec `dotprod`, puis `i8mm` :
  [cpu-tiers/src/lib.rs, l. 51-53](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/cpu-tiers/src/lib.rs#L51-L53).
- **Lu.** Aucune occurrence de `webgpu`, `wgsl`, `wgpu`, `aarch64-linux-android`
  dans `inference/`, et `wasm32` seulement dans des fichiers de verrou Python. Cibles publiées : macOS, Linux et Windows,
  [targets.ts, l. 68-132](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/packages/release/src/targets.ts#L68-L132).
- **Lu.** 4 843 commits depuis le 13 juillet 2026, dont 91 % sous trois noms
  d'auteur. Sous `inference/` : 1 608 fichiers Rust (1,62 million de lignes),
  1 043 fichiers `.seismic`, 137 771 lignes de noyaux Metal, CUDA et Vulkan.
- **Lu.** Le plus petit modèle du catalogue fait 1,73 milliard de paramètres en
  Q4 : [models.json, l. 698-705](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/catalog/models.json#L698-L705).
- **Lu.** Aucun résultat brut de banc dans le dépôt : « Commit the tools and
  commands only; never add generated reports to Git »,
  [hardware/README.md, l. 5-6](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/hardware/README.md#L5-L6).
  Les débits du README sont des constantes écrites à la main dans
  [benchmark-chart.py, l. 11-15](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/scripts/benchmark-chart.py#L11-L15).
- **Lu.** L'intégration continue ne lance ni test de noyau ni GPU ; la
  compilation des noyaux GPU y est coupée (`if: false`),
  [release-build.yml, l. 124-125](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/.github/workflows/release-build.yml#L124-L125).

## Poids à un bit et ternaires

- **Lu.** Q1_0 pris tel quel : « one-bit codes `2 c - 1`, -1 or +1, one f16 scale
  per 128 », [repr.rs, l. 2316-2317](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/lang/src/repr.rs#L2316-L2317).
- **Lu.** TQ1_0 élargi à deux bits à l'import, parce que « no backend's product is
  bound by the 18% of bytes they save »,
  [registry.rs, l. 3331-3335](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/lang/src/registry.rs#L3331-L3335).
- **Lu.** Sur ARM, chaque bit devient un octet (`vtstq_u8`), puis la valeur `2c − 1`
  par une ou deux additions, avant le produit entier :
  [weights.rs, l. 9390-9398](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/native-cpu/src/weights.rs#L9390-L9398)
  et [l. 1372-1376](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/native-cpu/src/weights.rs#L1372-L1376).
  Aucun comptage de bits (`vcnt`, `count_ones`, `popcnt`) dans les noyaux CPU.
- **Lu.** Leur tableau des planchers de décodage, classe « F odd » (Q1_0, Q2_0,
  TQ2_0) : [méthode, l. 8-34](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L8-L34),
  [réserves sur les temps, l. 36-58](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L36-L58),
  [causes par moteur, l. 60-116](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L60-L116),
  parts par rôle de matrice [l. 134-136](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L134-L136),
  [l. 156-159](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L156-L159), [l. 179-182](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L179-L182),
  [l. 202-205](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L202-L205), [l. 221-223](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L221-L223),
  et temps par type [l. 375](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L375), [l. 399](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L399),
  [l. 423](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L423), [l. 436](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/decode-floors.md#L436).
  Le fichier n'a qu'un commit, du 14 novembre 2026 : il peut être en retard sur les
  noyaux actuels.

## Réglage au premier chargement

- **Lu.** Contrat du réglage : unités, objectif, horloge unique de 60 secondes,
  étapes de la recherche, preuves conservées,
  [tuning.md](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/tuning.md).
- **Lu.** Faits d'un appareil établis par requête ou par sonde, jamais par son nom,
  [tuning.md, l. 118-142](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/tuning.md#L118-L142).
  Chaque sonde tourne dans son propre processus, une fois par appareil et par version
  de pilote : [vulkan/src/probe.rs, l. 6-11](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/backends/vulkan/src/probe.rs#L6-L11).
- **Lu.** Test du signe apparié, sans marge en pourcentage ; au risque de 5 %, il
  faut au moins sept tours tous gagnants :
  [statistics.rs, l. 16-25](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/measure/src/statistics.rs#L16-L25)
  et [l. 49-52](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/measure/src/statistics.rs#L49-L52).
- **Lu.** Passes à froid sur des copies valant quatre fois le dernier cache,
  [point.rs, l. 47-49](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/runtime/src/native/point.rs#L47-L49),
  mais seul CUDA déclare un cache : « Metal, Vulkan and the CPU route report none »,
  [backends.rs, l. 855-856](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/runtime/src/backends.rs#L855-L856).
- **Lu.** Un échantillon dure au moins 0,2 ms,
  [tuning/mod.rs, l. 444-449](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/executor/src/native/tuning/mod.rs#L444-L449).
- **Lu.** Réglages du produit dense sous Vulkan (`SIMDGROUPS`, `ROWS`, `LANES`,
  `TILE_M`, `TILE_N`, `SUB_M`, `SUB_N`, `STAGE`, `DECODE`, `SPLIT`),
  [dense.seismic, l. 960-969](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/kernels/kernels/dense.seismic#L960-L969).
  Une forme qui déborde des registres est retirée une fois pour toutes dans le gabarit,
  [gemm.glsl, l. 36-48](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/kernels/kernels/vulkan/lib/projection/gemm.glsl#L36-L48).

## Admission numérique

- **Lu.** Le document décrit une règle `r ≤ α` avec α = 8,
  [precision.md](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/precision.md),
  dernière modification le 20 novembre 2026.
- **Lu.** Le code applique autre chose depuis le commit du 29 novembre 2026,
  « replace alpha rounding-steps with single-parameter fidelity-margin admission » :
  `ε ≤ 2^(−1,85) × √max(b, 1,66 × 10⁻³)`,
  [admission.rs, l. 10-19 et 29-37](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/runtime/src/native/admission.rs#L10-L37),
  calcul [l. 188-253](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/runtime/src/native/admission.rs#L188-L253).
- **Lu.** Le bruit `b` d'un jeu de codes, dont le cas « Binary / ternary » :
  `codebook_relative_rounding_noise` dans
  [registry.rs](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/lang/src/registry.rs).
  [admission.py](admission.py) refait ce calcul.
- **Lu.** Leur défaut ouvert, la barre par ligne qui rejette du bruit :
  [precision.md, l. 380-392](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/precision.md#L380-L392).
- **Lu.** Même ordre de sommation sur tous les paliers CPU, donc mêmes bits :
  [reduce.rs, l. 3-6](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/native-cpu/src/reduce.rs#L3-L6).

## Vulkan

- **Lu.** Conversion d'octets signés refaite en entiers 32 bits, parce que le
  compilateur d'Adreno la compile mal :
  [packets.glsl, l. 796-802](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/native-library/vulkan/packets.glsl#L796-L802).
  Observé sur Adreno X2 sous Windows, pas sur téléphone.
- **Lu.** Le token est choisi sur le GPU,
  [sample_rows.comp, l. 7-10](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/kernels/kernels/vulkan/sample_rows.comp#L7-L10),
  et le pas suivant est mis en file avant la fin du pas courant,
  [options.rs, l. 174-176](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/src/options.rs#L174-L176).
- **Lu.** Adreno annonce 1 024 invocations par groupe et n'en tient pas plus de
  512, [device_info.rs, l. 1086-1101](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/backends/vulkan/src/device_info.rs#L1086-L1101).
- **Lu.** Un pipeline par nombre de lignes, car « pipeline creation is
  superlinear in the unrolled body »,
  [dense.seismic, l. 839-842](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/kernels/kernels/dense.seismic#L839-L842).
  Retirer les branches mortes avant la compilation : 0,5 s contre 9,8 s sur RADV,
  [packets.glsl, l. 41-45](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/native-library/vulkan/packets.glsl#L41-L45).

## Décodage spéculatif et disposition des poids

- **Lu.** Les trois garanties du décodage spéculatif,
  [drafting-and-verification.md](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/drafting-and-verification.md).
- **Lu.** Ordre des codes en mémoire selon la primitive de l'appareil, et le piège de
  mesure du remplissage entrelacé,
  [lane-order.md](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/docs/kernels/lane-order.md).

## Mémoire, cache KV et préfixes

- **Lu.** Cache KV avec perte par défaut, clés sur 8 bits et valeurs sur 4 :
  [layout.rs, l. 768-770](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/state/src/layout.rs#L768-L770).
  Aucun tableau de qualité de ce codec dans le dépôt.
- **Lu.** Préfixes partagés à partir de 64 tokens,
  [prefix_cache.rs, l. 32](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/scheduler/src/prefix_cache.rs#L32).
- **Lu.** Lignes du cache en pages, partagées par compteur de références, copie
  de la seule dernière page :
  [state/src/lib.rs, l. 203-205](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/state/src/lib.rs#L203-L205),
  [advance.rs, l. 67-71](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/state/src/advance.rs#L67-L71).
  Comparaison exacte des tokens, sans empreinte :
  [prefix_cache.rs, l. 295-307](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/scheduler/src/prefix_cache.rs#L295-L307).
- **Lu.** Une allocation n'existe que par une ligne du registre :
  [memory/ledger.rs, l. 29-30](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/engine/executor/src/memory/ledger.rs#L29-L30).
  Un coût non mesuré est compté à une borne haute,
  [cuda/src/graph_cost.rs, l. 62-66](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/backends/cuda/src/graph_cost.rs#L62-L66).
- **Lu.** Lectures disque sans cache du système (`O_DIRECT`, `F_NOCACHE`),
  [io/src/lib.rs, l. 20-25](https://github.com/magnitudedev/magnitude/blob/1691bf504ded3b44e77471c876579bf64304a24b/inference/seismic/io/src/lib.rs#L20-L25).
  **Non rouvert** : le fichier du modèle n'est projeté en mémoire que pour son
  en-tête, et les poids sont recopiés dans des tenseurs possédés à chaque chargement.

## Reprise de code

Nous reprenons des méthodes, pas du code. TacosGPU est sous licence MIT et Magnitude
sous Apache-2.0 : copier un de leurs fichiers demanderait d'en porter la notice.
Leur dossier `inference/ggml/` transcrit lui-même des tables de ggml (MIT).
