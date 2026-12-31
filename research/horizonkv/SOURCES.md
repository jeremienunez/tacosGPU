# HorizonKV : leurs lignes

Chaque affirmation de [RESULTS.fr.md](RESULTS.fr.md) sur HorizonKV renvoie ici. Dépôt
[ashhart/HKV](https://github.com/ashhart/HKV), commit
`9e08461fee4a88f48292170f832b155ad542dc96` du 30 décembre 2026, licence MIT. Rien de ce
dépôt n'a été construit ni lancé : tout vient de la lecture des fichiers.

**Lu** : j'ai rouvert et affiché ces lignes dans le clone le 31 décembre 2026.
**Lecture déléguée** : relevé par une lecture confiée à un agent, non rouvert par moi.
Les numéros de ligne valent pour ce commit seulement.

## A. Ce que fait le code

| | Affirmation | Lignes | État |
|---|---|---|---|
| S1 | Défauts du cache : 512 positions récentes, 4 premières positions gardées, 256 emplacements choisis, relecture du froid tous les 16 pas, blocs de 16 positions, 48 blocs par requête. | [gqa_cache.py:185-199](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/gqa_cache.py#L185-L199) | Lu |
| S2 | Défauts de `attach()` : pas de disque (`nvme_dir=None`, le froid reste alors en mémoire vive), `l4_frac=0.50`, résidu de moments désactivé, froid en `int8`. | [attach.py:199-212](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/attach.py#L199-L212), [attach.py:243](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/attach.py#L243) | Lu |
| S3 | Une paire (couche, groupe KV) sans archive jette définitivement les positions sorties de la fenêtre ; avec `l4_frac=0.50`, c'est la moitié des paires. | [attach.py:224-229](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/attach.py#L224-L229) | Lu |
| S4 | Arrondi 8 bits : symétrique, `max|x|/127`, une échelle binary16 par vecteur de 128 valeurs. | [engine.py:327-332](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/engine.py#L327-L332) | Lu |
| S5 | Enregistrement froid : un bloc de B positions tient les clés et les valeurs en int8, deux échelles binary16 et un numéro de position par position. Pour 128 valeurs par tête : 264 octets par position et par tête KV (calcul : 128 + 128 + 2 + 2 + 4). | [l4_archive.py:635-644](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/l4_archive.py#L635-L644) | Lu |
| S6 | Le froid s'écrit par blocs pleins ; les positions en trop attendent dans une queue en mémoire. | [l4_archive.py:1571-1597](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/l4_archive.py#L1571-L1597) | Lu |
| S7 | Borne supérieure du score d'un bloc à partir du minimum et du maximum de ses clés, « following Quest […] ArkVale ». | [l4_archive.py:15-20](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/l4_archive.py#L15-L20) | Lu |
| S8 | Choix des blocs relus : si l'archive tient dans le budget, tout est lu ; sinon moitié par borne supérieure, moitié par milieu de boîte ; budget `max(48, 2k)` blocs. | [l4_archive.py:1756-1765](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/l4_archive.py#L1756-L1765), [l4_archive.py:2278](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/l4_archive.py#L2278) | Lu |
| S9 | Froid sur 2 à 4 bits : la moyenne est figée sur les 64 premières positions au plus, les clés et les valeurs sont centrées puis tournées, et ce qui entre est déjà passé par l'arrondi 8 bits. | [l4_archive.py:1134-1142](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/l4_archive.py#L1134-L1142) | Lu |
| S10 | À la relecture : rotation inverse, moyenne rajoutée, puis nouvel arrondi sur 8 bits avant le noyau. | [l4_archive.py:1159-1181](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/l4_archive.py#L1159-L1181) | Lu |
| S11 | Niveaux de Lloyd et Max pour une loi normale, sur 2, 3 et 4 bits ; un enregistrement pèse 2 octets d'échelle plus `dim × bits / 8`. | [wht_quant.py:36-68](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/wht_quant.py#L36-L68), [wht_quant.py:134-141](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/wht_quant.py#L134-L141) | Lu |
| S12 | Une RMS binary16 par vecteur tourné, puis un code par valeur selon des seuils fixes. | [wht_quant.py:296-302](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/wht_quant.py#L296-L302) | Lu |
| S13 | Le centrage est exact : retirer un même vecteur à toutes les clés ne change pas le softmax, et la moyenne des valeurs se rajoute une fois puisque les poids somment à 1. Le biais visé est nommé : `k_proj.bias` de Qwen2.5. | [wht_quant.py:448-454](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/wht_quant.py#L448-L454) | Lu |
| S14 | Noyau Metal : il lit les int8 du froid sans copie flottante. Le produit est flottant × `float(int8)` ; l'échelle de la clé multiplie la somme finie, celle de la valeur multiplie le poids. | [flash_decode.py:190-219](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/palimpsest/mlx_x0/flash_decode.py#L190-L219) | Lu |
| S15 | Pré-remplissage couche par couche : une seule couche de clés et de valeurs vit sur le GPU, l'attention du prompt se calcule sur les valeurs exactes, puis la couche part au froid. | [gqa_cache.py:1067-1084](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/gqa_cache.py#L1067-L1084) | Lu |
| S16 | « Zero-drift » est tenu par un essai à 1e-3 près sur les logits du dernier jeton, avec le même argmax. | [test_horizonkv_universal.py:2330-2332](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/tests/test_horizonkv_universal.py#L2330-L2332) | Lu |
| S17 | Écriture atomique : fichier temporaire, `fsync`, remplacement, `fsync` du dossier. | [gqa_cache.py:1527-1539](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/gqa_cache.py#L1527-L1539) | Lu |
| S18 | L'empreinte SHA-256 de l'état chaud n'est calculée que si la session est chiffrée ; l'empreinte du modèle est facultative ; le manifeste est écrit en dernier. | [gqa_cache.py:2019-2029](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/gqa_cache.py#L2019-L2029), [gqa_cache.py:2040-2055](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/gqa_cache.py#L2040-L2055) | Lu |
| S19 | Le sous-dossier de génération `gen_…` n'est créé que lorsqu'on remplace une session existante. | [gqa_cache.py:1844](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/horizonkv/gqa_cache.py#L1844) | Lu |
| S20 | Format de session : version entière stricte, empreinte canonique du modèle, chemins confinés au dossier, générations remplacées par renommage du manifeste. | [SESSION_FORMAT.md:9-29](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/SESSION_FORMAT.md#L9-L29) | Lu |

## B. Ce que disent leurs documents

| | Affirmation | Lignes | État |
|---|---|---|---|
| S21 | Titre : mémoire GPU plate, par exemple 16,16 Mio actifs à 16 000 jetons. | [README.md:11](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/README.md#L11) | Lu |
| S22 | Toutes les mesures MLX viennent d'un Apple M5 Max de 128 Gio ; 24 tables sont contrôlées contre les reçus. | [README.md:212](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/README.md#L212) | Lu |
| S23 | Compromis reconnu : chaque pas ne lit qu'une fenêtre bornée (512 à 2 048 positions), c'est une approximation. | [README.md:756-760](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/README.md#L756-L760) | Lu |
| S24 | Résultat négatif publié : sur de vraies clés, l'élagage exact écarte 0,00 % à 0,04 % des blocs (rang effectif 56 à 73 sur 128). | [README.md:434](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/README.md#L434) | Lu |
| S25 | Simulation sur un groupe KV à 65 536 jetons : leur sélection retrouve 85,99 % des 32 meilleures positions et 34,33 % de la masse du softmax, cosinus de sortie 0,8556. Une réduction de rang avant la rotation de position fait 94,09 %, la même après rotation 28,56 %. | [README.md:541-554](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/README.md#L541-L554) | Lu |
| S26 | Leur propre borne : garder tout rappeler demande un état qui croît avec le contexte ; seul l'étage GPU est constant, le disque croît en O(T). | [TECHNICAL_REPORT.md:41-48](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/TECHNICAL_REPORT.md#L41-L48) | Lu |
| S27 | Sur Qwen2.5-7B, la moyenne des clés pèse jusqu'à 39,49 fois ce qui bouge autour (couches 0 et 27) ; d'où le centrage avant d'arrondir. | [TECHNICAL_REPORT.md:280-290](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/TECHNICAL_REPORT.md#L280-L290) | Lu |
| S28 | Octets par position et par tête KV de 128 : 512 en 16 bits, 264 en 8 bits, 132 sur 4 bits, 100 sur 3 bits. | [TECHNICAL_REPORT.md:300-306](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/TECHNICAL_REPORT.md#L300-L306) | Lu |
| S29 | RULER et LongBench v2, version 0.9.0. Qwen2.5-7B à 32 000 jetons : 72,0 % cache complet, 55,0 % froid 8 bits, 53,5 % froid 4 bits ; à 64 000 : 63,5 %, 63,5 %, 47,5 %. Bras de contrôle qui cesse de lire le milieu (`streaming_llm`) : 25,0 % et 35,0 %. LongBench : 3 sur 11 pour tous les bras. | [TECHNICAL_REPORT.md:429-445](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/TECHNICAL_REPORT.md#L429-L445) | Lu |
| S30 | Limites reconnues : le résidu de moments fait pire que l'abandon sur Phi-3.5 à un rafraîchissement tous les 16 pas (KL 0,173 contre 0,115) ; les bras « résidu » de la version 0.7 tournaient en fait à un rafraîchissement par pas. | [TECHNICAL_REPORT.md:454-466](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/TECHNICAL_REPORT.md#L454-L466) | Lu |

## C. Leurs reçus

| | Affirmation | Lignes | État |
|---|---|---|---|
| S31 | Le contrôle des reçus vérifie que chaque cellule du README égale, en texte, une valeur d'un JSON de `reports/`. L'intégration continue lance ce contrôle et aucun banc. | [verify_receipts.py:8-10](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/scripts/verify_receipts.py#L8-L10), [verify_receipts.py:48](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/scripts/verify_receipts.py#L48), [ci.yml:31-32](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/.github/workflows/ci.yml#L31-L32) | Lu |
| S32 | Reçu de la version 0.8 : KL moyens 0,048122, 0,115284, 0,173227, 0,022502, 0,137992, 0,021208, chacun sur 32 jetons. | [v080_fused_flash_mbox_receipt.json:156](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v080_fused_flash_mbox_receipt.json#L156), [v080_fused_flash_mbox_receipt.json:220](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v080_fused_flash_mbox_receipt.json#L220), [v080_fused_flash_mbox_receipt.json:245](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v080_fused_flash_mbox_receipt.json#L245), [v080_fused_flash_mbox_receipt.json:320](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v080_fused_flash_mbox_receipt.json#L320), [v080_fused_flash_mbox_receipt.json:384](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v080_fused_flash_mbox_receipt.json#L384), [v080_fused_flash_mbox_receipt.json:484](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v080_fused_flash_mbox_receipt.json#L484), [v080_fused_flash_mbox_receipt.json:103](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v080_fused_flash_mbox_receipt.json#L103) | Valeurs lues ; le bras auquel chacune appartient vient de la lecture déléguée |
| S33 | Reçu de la version 0.6 : 1,61 % des blocs froids lus ; rapport moyenne sur résidu 39,49 ; les deux bras du gain « 6,84 fois », que le rapport dit « single-step », portent `n_tokens: 1`. | [v060_certified_eps_wht_dense_code_qwen25_7b_16k.json:37](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v060_certified_eps_wht_dense_code_qwen25_7b_16k.json#L37), [v060_certified_eps_wht_dense_code_qwen25_7b_16k.json:39](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v060_certified_eps_wht_dense_code_qwen25_7b_16k.json#L39), [v060_certified_eps_wht_dense_code_qwen25_7b_16k.json:146](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v060_certified_eps_wht_dense_code_qwen25_7b_16k.json#L146), [v060_certified_eps_wht_dense_code_qwen25_7b_16k.json:163](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v060_certified_eps_wht_dense_code_qwen25_7b_16k.json#L163), [TECHNICAL_REPORT.md:26](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/TECHNICAL_REPORT.md#L26) | Lu |
| S34 | Les graines des prompts RULER passent par `hash(task)`, que Python sale à chaque processus sauf réglage contraire. | [58_bench_ruler_longbench_v2.py:152](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/scripts/58_bench_ruler_longbench_v2.py#L152) | Lu |
| S39 | Reçus RULER de la version 0.9, recomptés par [digit_recall.py](digit_recall.py) ([lignes](digit_recall.csv)). Qwen2.5-7B, 36 nombres de sept chiffres : le cache complet en manque 1, le bras sans archive 14, le froid 8 bits 5, le froid 4 bits 9 ; 0, 7, 3 et 8 de ces réponses manquées donnent pourtant les quatre premiers chiffres. DeepSeek-V2-Lite, 18 nombres : 1, puis 2 pour chacun des deux codes. Qwen4-35B, 36 nombres : 1, puis 2 en 8 bits. Réglages lus dans les reçus : le bras sans archive (`l4_frac` 0.0) garde 512 positions récentes et 256 choisies et se pré-remplit en flux, les autres couche par couche ; le bras 4 bits active aussi le résidu. Deux exemples par tâche. | [v090_ruler_longbench_v2_qwen25_7b.json:47](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v090_ruler_longbench_v2_qwen25_7b.json#L47), [v090_ruler_longbench_v2_qwen25_7b.json:871](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v090_ruler_longbench_v2_qwen25_7b.json#L871), [v090_ruler_longbench_v2_qwen25_7b.json:1701](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v090_ruler_longbench_v2_qwen25_7b.json#L1701), [v090_ruler_longbench_v2_qwen25_7b.json:2531](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v090_ruler_longbench_v2_qwen25_7b.json#L2531), [v090_ruler_longbench_v2_deepseek_v2_lite.json](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v090_ruler_longbench_v2_deepseek_v2_lite.json), [v090_ruler_longbench_v2_qwen4_35b.json](https://github.com/ashhart/HKV/blob/9e08461fee4a88f48292170f832b155ad542dc96/reports/v090_ruler_longbench_v2_qwen4_35b.json) | Lu |

## D. Ce que d'autres ont mesuré

| | Affirmation | Adresse | État |
|---|---|---|---|
| S35 | Par défaut, la moitié des groupes KV d'un modèle GQA n'a pas d'archive : 3 324 positions sur 4 096 disparaissent pour un tel groupe, sans avertissement. La correction a ajouté un compteur et de la documentation ; le défaut de 0,50 est resté ([S2]). | [issue 3](https://github.com/ashhart/HKV/issues/3) | Lu (corps de l'issue) |
| S36 | Qwen2.5-7B, 216 codes à retrouver : cache complet 214, version 0.5.1 175, version 0.5.2 210. À 16 000 jetons : 36,1 Mio contre 896 Mio de KV, et 3,936 s par question contre 0,245 s. | [issue 30](https://github.com/ashhart/HKV/issues/30) | Lu (commentaire du 27 décembre) |
| S37 | DeepSeek-V2-Lite sur RTX 5090, version 0.9.0, 32 questions : cache complet 29, HorizonKV par défaut 23, limites de relecture élargies 28 ; 11 jetons/s contre 27. L'auteur : « still a small test ». | [issue 31](https://github.com/ashhart/HKV/issues/31) | Lu (commentaire du 30 décembre) |
| S38 | Portage CUDA indépendant, Qwen3.8-27B sur deux Tesla T4 : KV GPU fixe à 33 Mio de 48 000 à 700 000 jetons ; à 48 000 avec relecture à chaque pas, 98,05 % d'accord top-1 et KL 0,01247 ; à 262 000, 0,37 jeton/s à chaque pas et 4,65 tous les 32 pas, contre 9,55 pour un cache 4 bits gardé en mémoire (ExLlamaV3), 8 sur 8 des deux côtés ; 1 sur 10 à 700 000. Conclusion de l'auteur : « You don't need NVMe offloading at 262K ». | [README de noobed-max](https://github.com/noobed-max/horizonkv-vs-exl3-t4) | Lu (README seul, lu le 31 décembre ; leurs JSON non rouverts) |

## E. Relevé par lecture déléguée, non rouvert

Ces points viennent des trois lectures confiées à des agents. Ils ne portent aucune
conclusion de la note à eux seuls. Leurs rapports complets sont consignés tels quels,
à la demande du propriétaire : [mécanismes](readings/mechanisms.md),
[preuves](readings/evidence.md), [reproductions et tickets](readings/replications.md).

- Les 256 emplacements choisis gardent les clés les plus « nouvelles » (un moins le plus
  grand cosinus avec 128 clés de référence), pas celles qui reçoivent le plus d'attention :
  `engine.py:866-884`.
- Les théorèmes 2 et 2b du rapport ne sont ni calculés ni imposés sur le chemin de
  décodage attaché ; ils ne servent que dans des essais et deux scripts de banc.
- Le noyau CUDA n'a pas d'appelant hors de son module et de ses essais.
- `O_DIRECT` existe pour le cache MLA PyTorch (désactivé par défaut) et le magasin radix,
  pas pour l'archive GQA.
- Deux des trois reçus de la version 0.9 portent l'empreinte d'un script introuvable dans
  les commits vérifiés ; aucun reçu n'est signé.
- Les essais MLX sont sautés en intégration continue (pas de GPU Metal), dont cinq
  modules entiers.
- [Issue 2](https://github.com/ashhart/HKV/issues/2) : le contrôle des reçus laissait
  passer des chiffres falsifiés dans le README ; corrigé en dix heures environ.
- [Issue 24](https://github.com/ashhart/HKV/issues/24) : rappel de la sélection des blocs
  entre 0,65 et 0,92 pour la pire requête sur de vraies clés.
- [Issue 60](https://github.com/ashhart/HKV/issues/60) : un disque USB tombé après 40 à
  50 Go d'écritures ; l'auteur parle d'anecdote, sans lien de cause établi.
- Dépôts tiers : `47thtechcorner/RayCodes_HorizonKV` n'exécute pas HorizonKV (son script
  appelle Ollama) ; `brumairedev/horizonkv-gguf` est surtout un autre mécanisme ;
  `cr00ster/horizonkv-mlx-linux` compare sa propre adaptation à la version 0.2.0 ;
  `KalonixReal/horizonkv_windows_nanbeige` ne publie aucune mesure sur de vrais poids.
- Chronologie : dépôt créé le 26 décembre 2026, version 0.9.0 publiée le 29, 860 étoiles
  et 87 forks le 31 ; 51 des 77 commits sont du compte principal.

## F. D'autres dépôts du même nom

`PKU-DAIR/HorizonKV` (attention creuse pour la diffusion vidéo) et `STARRY-2026/HorizonKV`
existent aussi. Cette étude porte sur `ashhart/HKV`, le seul qui traite du cache KV d'un
modèle de langage ; ce choix n'a pas été confirmé par le propriétaire du projet.
