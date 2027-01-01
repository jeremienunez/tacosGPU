# Arbre des conjectures · ce que les mesures réfutent, ce qui tient, ce qui reste à éprouver

Sur 65 conjectures, les mesures consignées en réfutent 20, en contestent 5 et en laissent 27 debout ; 13 n'ont encore aucune donnée qui puisse les réfuter. Aucune affirmation que le moteur garde aujourd'hui n'est réfutée, mais la racine [T](ARBRE.fr.md) est contestée : quatre affirmations du navigateur et des modèles hybrides ont été contredites une fois, et les exigences d'endurance, d'ARM et de mémoire mesurée n'ont pas de mesure.

Deux essais ont suivi, chacun avec une règle écrite avant la mesure. Le premier réfute la prédiction du compte des additions sur le seuil entre les tables de 4 et de 8 bits ; le second laisse debout l'avantage de la table sur les panneaux.

> **Note du 31 décembre 2026.** Les règles de verdict ont été durcies après la rédaction de cette page, dont le texte n'a pas été repris. Le compte est maintenant de 19 réfutées, 6 contestées, 26 debout et 14 à éprouver ; T reste contestée. N6 passe de réfutée à contestée : ses relevés contraires viennent d'une seule session. M9 passe de « tient » à « à éprouver » : les 49 tailles ont été calculées par la même formule, aucune n'a été relevée. Les phrases de T, X2, X3, W, N, M, H et B ont été corrigées après relecture ; l'[arbre calculé](ARBRE.fr.md) garde les anciennes.

> **Note du 1er janvier 2027.** Le programme de l'étude HorizonKV a tourné sur les vrais poids, à 512 positions ([relevé](../horizonkv/RESULTS.fr.md)). M7 est réfutée : aucun cache en 4 bits tourné ou centré ne tient les seuils, sur les deux paires de textes. M8 tient, et ne repose plus sur des valeurs synthétiques : une échelle par canal et par page perd 24 à 30 fois moins qu'une échelle pour 16 valeurs. M4 passe de contestée à réfutée : une seconde paire de textes donne le même signe. Huit feuilles, K1 à K8, attendent l'essai du [seuil du cache](../kv-threshold/README.md). Le compte est de 21 réfutées, 5 contestées, 27 debout et 20 à éprouver, sur 73 ; T reste contestée.

## Ce que contient ce dossier

Ce dossier contient un arbre de conjectures sur le moteur TacosGPU. Un programme tente de réfuter chaque conjecture sur les mesures déjà enregistrées. Les mêmes données donnent les mêmes verdicts. Le [guide](README.md) dit comment tout relancer ; l'[arbre calculé](ARBRE.fr.md) donne chaque feuille avec ce qu'elle interdit, son relevé et ses données.

## Comment lire un verdict

- **Réfutée** : les données consignées contiennent ce que la conjecture interdit, au moins deux fois ou par un compte exact.
- **Contestée** : elles le contiennent une seule fois, ou par une comparaison non appariée. Il manque une seconde observation pour trancher.
- **Tient** : un test qui pouvait la réfuter sur les données consignées ne l'a pas fait.
- **À éprouver** : aucune donnée consignée ne peut encore la réfuter.

« Écartée » n'est pas un cinquième verdict. La feuille reste affichée et testée, mais ne pèse plus sur sa branche ; « remplacée par » nomme la conjecture qui prend sa place.

« Tient » ne veut pas dire que la conjecture est vraie. Cela veut dire qu'un test qui aurait pu la réfuter ne l'a pas fait.

## Le bilan

Feuilles par verdict : réfutées 20 ; contestées 5 ; tiennent 27 ; à éprouver 13.

La racine T est contestée par les feuilles contestées de [W](ARBRE.fr.md) et [H](ARBRE.fr.md) ; [X](ARBRE.fr.md), [N](ARBRE.fr.md), [M](ARBRE.fr.md), [D](ARBRE.fr.md) et [B](ARBRE.fr.md) n'ont pas encore de feuille décisive.

| Nœud | Verdict | Feuilles qui décident du verdict |
|---|---|---|
| T | contestée | [W3c](ARBRE.fr.md), [W6b](ARBRE.fr.md), [W7b2](ARBRE.fr.md) et [H3](ARBRE.fr.md) |
| X | à éprouver | [X4c](ARBRE.fr.md) et [X5](ARBRE.fr.md) |
| W | contestée | W3c, W6b et W7b2 |
| N | à éprouver | [N4c](ARBRE.fr.md), [N7](ARBRE.fr.md) et [N8](ARBRE.fr.md) |
| M | à éprouver | [M7](ARBRE.fr.md), [M8](ARBRE.fr.md), [M10](ARBRE.fr.md) et [M11](ARBRE.fr.md) |
| H | contestée | H3 ; [H5](ARBRE.fr.md) reste à éprouver |
| D | à éprouver | [D1](ARBRE.fr.md) et [D2](ARBRE.fr.md) |
| B | à éprouver | [B3](ARBRE.fr.md) |

La feuille [M4](ARBRE.fr.md), contestée, est écartée ; elle ne décide donc pas du verdict de M.

## Ce que les données réfutent

Le tableau suit l'ordre de l'arbre : X, W, N, M, H, puis B.

| Feuille | Conjecture en peu de mots | Relevé | Ce qui remplace |
|---|---|---|---|
| [X2a](ARBRE.fr.md) | L'ordre d'addition des seize voies du noyau WebGPU est sans effet sur les identifiants du 1.7B. | 18 sorties sur seize voies libres quittent les identifiants natifs (récit français), 3 sessions. | Remplacée par [X2b](ARBRE.fr.md) : fixer l'ordre des additions. |
| [X3a](ARBRE.fr.md) | Le témoin du 4B ne s'écarte du runtime CUDA que sur les quasi-égalités sous 0,05. | 4 écarts sur 56 lignes, marges 0,0630 à 0,1062 pour une quasi-égalité sous 0,05. | Remplacée par [X3c](ARBRE.fr.md) : le témoin n'est pas un arbitre d'exactitude pour le 4B. |
| [X3d](ARBRE.fr.md) | L'écart du 9B face à BitGPU à la position 83 vient d'un défaut d'un noyau. | Écart à la position 82, marge 0,0092 sous 0,05 ; le témoin prend le premier candidat du runtime CUDA, deux rejeux. | Remplacée par [X3b](ARBRE.fr.md) : la marge est sous 0,05, ce n'est pas un défaut de noyau. |
| [W2](ARBRE.fr.md) | Bonsai 1.7B Q1_0 dépasse BitGPU d'au moins 20 % dans chaque session appariée. | Intel 0 sur 29 sous +20 %, minimum +27,83 % ; RTX 5070 Ti Laptop 14 sur 47 sous +20 %, minimum +11,46 % ; OnePlus 3 sur 19 sous +20 %, minimum +9,87 %. | Remplacée par [W3](ARBRE.fr.md) : le seuil se juge sur la médiane par GPU. |
| [W4](ARBRE.fr.md) | Un même nombre de voies donne un gain sur l'Adreno 840 et l'Intel Xe-LPG, et au moins +20 % sur la RTX 5070 Ti Laptop. | Seize voies sur Adreno : -20,76 à -18,19 % ; quatre voies sur RTX : +0,38 à +10,54 %, 15 séries sur 15 sous +20 %. | Remplacée par [W1](ARBRE.fr.md) : chaque GPU garde son nombre de voies, quatre sur l'Adreno 840 et seize sur la RTX 5070 Ti Laptop. |
| [W5](ARBRE.fr.md) | Le premier token de Bonsai 1.7B Q1_0 n'arrive jamais plus de 5 % après celui de BitGPU. | RTX 5070 Ti Laptop, prompt JSON : premier token plus tardif de 7,70 à 15,14 % dans 5 sessions ; 2 couples GPU-prompt touchés. | Écartée, sans remplaçante : le premier token reste une mesure à contrôler à part du débit de décodage. |
| [W6c](ARBRE.fr.md) | Sur la RTX 5070 Ti Laptop à mémoire dédiée, le rapport du débit à 384 tokens d'entrée sur celui à 128 vaut 0,830. | Rapport mesuré 0,912, 0,923, 0,890 ; attendu 0,830, tolérance 0,03. | Écartée, sans remplaçante : la mémoire dédiée de la RTX 5070 Ti Laptop ne suit pas les octets lus par token. |
| [W7a](ARBRE.fr.md) | Le partage du cache KV accélère le décodage sur l'Adreno 840, l'Intel Xe-LPG et la RTX 5070 Ti Laptop. | RTX 5070 Ti Laptop : débit de -1,82 à -0,58 % face au noyau d'origine, 6 séries sur 6 plus lentes, 3 sessions. | Remplacée par [W7b](ARBRE.fr.md) : le partage reste réservé à l'Intel Xe-LPG et à l'Adreno 840. |
| [W7c](ARBRE.fr.md) | Sur l'Intel Xe-LPG, le calibrage au chargement donne une durée de requête au plus égale à celle du partage permanent. | Calibrage plus lent de 74,05 à 96,05 ms par requête ; 0 tour gagné sur 8, 3 sessions sur 3. | Remplacée par W7b : le partage permanent reste la référence sur l'Intel Xe-LPG. |
| [W7e](ARBRE.fr.md) | La fusion de la sortie de l'attention et de la quantification accélère le décodage sur l'Intel Xe-LPG et la RTX 5070 Ti Laptop. | Fusion seule : Intel -10,70 à -2,58 % ; RTX 5070 Ti Laptop -1,32 à +5,59 % ; 4 sessions sur 6 sans gain. | Écartée, sans remplaçante : la fusion reste une option de recherche, pas un gain acquis. |
| [N2](ARBRE.fr.md) | LUT8 par bloc de 128 colonnes est le plus rapide sur chaque forme, tête de sortie de 151 669 × 2 048 comprise. | Tête de sortie devancée dans 7 séries sur 9 (ARM, Chrome, x86), jusqu'à 2,08 fois le meilleur noyau. | Remplacée par [N3](ARBRE.fr.md) : règle sous 16 Kio, avec LUT8 par panneaux de 1 024 lignes pour la sortie. |
| [N4b](ARBRE.fr.md) | Sur le Core Ultra 9 275HX, le croisement LUT4 vers LUT8 se situe entre 225 et 900 lignes, à un facteur deux de 450. | Séries 1 à 3 : 0,83, 0,86, 0,86 à 225 lignes et 0,72, 0,72, 0,72 à 900 ; croisement vers 131, 127 et 131 lignes. | Remplacée par N4c : croisement à éprouver entre 112 et 160 lignes ; le choix des noyaux n'en dépend pas, les cinq formes de Bonsai 1.7B ont 1 024 lignes ou plus. |
| [N6](ARBRE.fr.md) | Sur le Core Ultra 9 275HX, panel4 reste sous 10 % du plancher mémoire de 1 à 24 threads, à froid comme à chaud. | 1 à 4 cœurs : 4,3 à 7,1 % du plancher ; à 8 et 24 threads : jusqu'à 15,8 %. | Remplacée par N7 : seuil de 10 % pour le OnePlus 15, de 1 à 8 threads. |
| [M2](ARBRE.fr.md) | Q8 à échelle FP16 par 16 valeurs tient les seuils sur chacun des quatre textes. | Accords par texte : 503, 507, 504, 505 pour 505 exigés. | Remplacée par [M1](ARBRE.fr.md) : exigence sur les positions réunies par paire. |
| [M3](ARBRE.fr.md) | Q8 avec une échelle FP16 pour 32 valeurs tient les seuils sur les positions réunies. | 1 005 puis 1 006 accords pour 1 009 exigés. | Remplacée par M1 : Q8 par groupes de 16. |
| [M6](ARBRE.fr.md) | Un cache KV en 4 bits par valeur, sans rotation ni centrage, tient les seuils sur les positions réunies. | 4 bits simples : 385 et 404 accords par texte pour 505 exigés ; clés 8 bits et valeurs 4 bits : 966 sur 1 024. | Remplacée par M7 : piste 4 bits tournée ou centrée selon HorizonKV. |
| [H2](ARBRE.fr.md) | Sur le OnePlus 15, le débit de Bonsai 2 4B et 9B à 4 % de batterie vaut celui du téléphone chargé. | 4B : 30,69 tok/s à 4 % de batterie, 39,10 à 91 % (+27,4 %) ; 9B : 14,20 tok/s à 4 %, 17,66 à 84 % (+24,4 %). | Écartée, sans remplaçante : la cause n'est pas établie. |
| [H4](ARBRE.fr.md) | Sur le PC, les sorties WebGPU de Bonsai 2 4B, 9B et 27B égalent celles de la référence Prism CUDA sur les 56 requêtes. | Sorties WebGPU différentes de CUDA sur 4, 3 et 2 des 56 requêtes (4B, 9B, 27B). | Remplacée par [X3](ARBRE.fr.md) : la divergence mesurée prend la place de l'égalité. |
| [B1](ARBRE.fr.md) | Sur l'Adreno 840 du OnePlus 15, BitGPU garde son débit à 5 % près d'une campagne à l'autre sur la même entrée de 128 tokens. | BitGPU sur Adreno 840 à 128 tokens d'entrée : de 92,00 tok/s (préremplissage, campagne 3) à 107,35 (variantes), 16,7 % d'écart sur 9 campagnes. | Remplacée par B3 : comparaison appariée. |
| [B2](ARBRE.fr.md) | Sur Adreno et Xe-LPG, un écart de moins de 2 % entre deux réglages garde son signe d'un plan de mesure à l'autre. | Adreno, partage : +0,61 à +1,56 % avec des workers distincts, -1,23 à -0,02 % dans un worker ; Xe-LPG, durée : -3,73 à +0,46 % pour le partage et -0,71 à +4,28 % pour le seuil fixe. | Remplacée par B3 : comparaison appariée. |

## Ce qui est contesté

Cinq feuilles sont contestées ; le tableau donne le relevé et la mesure qui manque.

| Feuille | Conjecture en peu de mots | Relevé | Ce qui manque pour décider |
|---|---|---|---|
| W3c | Sur la RTX 5070 Ti Laptop, la médiane des sessions appariées atteint +20 % dans chaque campagne. | Médiane toutes sessions +22,8 % ; par campagne : architecture +24,2 %, calibrage +22,3 %, partage +29,8 %, seize voies ordonnées +21,1 %, variantes +19,7 %. | Une deuxième campagne RTX sous +20 % : la campagne variantes est la seule sous le seuil. |
| W6b | Sur l'Adreno 840, le rapport du débit à 384 tokens d'entrée sur celui à 128 vaut 0,830. | Attendu 0,830, mesuré 0,882 ; intervalle 0,800 à 0,860, une session. | Une seconde mesure indépendante hors de 0,800 à 0,860. |
| W7b2 | Sur l'Adreno 840, le partage du cache KV donne un débit supérieur à celui du noyau d'origine. | Travailleurs distincts +0,61 à +1,56 % ; même worker -1,23 à -0,02 % sur 5 prompts ; une session de chaque signe. | Une seconde session appariée du même signe pour trancher. |
| M4 | Garder les premières positions du cache KV en FP16 augmente l'accord top-1 avec le cache F32. | 1 005 accords sans protection, 1 002 et 1 002 avec ; par texte [501, 504] puis [498, 504] et [497, 505]. | Un second couple de textes indépendant : le relevé ne porte que sur un couple. |
| H3 | Sur le PC, l'importeur TacosGPU garde le débit de BitGPU à moins de 5 % de BitGPU d'origine sur 4B, 9B et 27B. | 4B +14,3 %, 9B -9,4 %, 27B +5,0 % ; sessions distinctes, non appariées. | Des sessions appariées entre l'importeur TacosGPU et BitGPU d'origine, au moins deux par modèle. |

## Ce qui tient, et de combien

La marge est la distance entre le relevé et ce que la conjecture interdit. Pour une égalité exacte, elle se lit dans le compte des écarts : zéro écart sur les unités comptées.

| Feuille | Conjecture en peu de mots | Marge lue au relevé | Unités |
|---|---|---|---|
| [X1](ARBRE.fr.md) | Sur le OnePlus 15, les quatre chemins du 1.7B Q1_0 rendent les mêmes 128 identifiants de sortie pour une entrée de 15 tokens. | 54 sorties sur 6 séries, une empreinte SHA-256 ; aucun écart. | 54 |
| X2b | Sur la RTX 5070 Ti Laptop, les seize voies additionnées dans un ordre fixe rendent les identifiants natifs du 1.7B sur chaque prompt et dans chaque session. | 90 sorties égales aux identifiants natifs, 15 séries, 5 prompts. | 15 |
| [X2c](ARBRE.fr.md) | Le profil WebGPU à quatre voies du 1.7B rend les 128 identifiants natifs sur chaque série. | 15 séries sur 15 égales aux identifiants natifs. | 15 |
| [X2d](ARBRE.fr.md) | Le partage du cache KV garde les mêmes identifiants que le noyau sans partage sur la RTX 5070 Ti Laptop, l'Adreno 840 et l'Intel Xe-LPG. | 35 séries sur 35, mêmes identifiants avec et sans partage, 3 GPU. | 35 |
| X3b | Le témoin du 9B rend les tokens du runtime CUDA sur les 56 lignes, sauf quasi-égalités sous 0,05. | 1 écart sur 56 lignes, marge 0,0143 sous 0,05. | 1 |
| X3c | Le chemin processeur du moteur, sous la règle float, prend le premier candidat du runtime CUDA sur les quatre lignes du 4B. | 4 lignes sur 4 ; sous int8, 3 sur 3 là où le préfixe est suivi. | 4 |
| [X4a](ARBRE.fr.md) | Les quatre noyaux processeur rejoués en Rust donnent le même premier token sur chaque sonde du 1.7B. | 2 positions de sortie, même token, écart relatif au plus 1,75e-06. | 2 |
| [X4b](ARBRE.fr.md) | Sur la matrice Q1_0 synthétique de l'étude Magnitude, panel4 rend les valeurs du chemin scalaire avec un écart relatif nul. | 8 séries sur 8 sans écart au chemin scalaire. | 8 |
| [X4d](ARBRE.fr.md) | Dans une deuxième session sur le Core Ultra 9 275HX, panel4 rend encore exactement les valeurs du chemin scalaire. | 8 séries sur 8 sans écart au chemin scalaire. | 8 |
| [X4e](ARBRE.fr.md) | Sur le OnePlus 15, le noyau à quatre lignes rend au bit près les mots du chemin scalaire sur le premier bloc de Bonsai 1.7B. | 32 rejeux du premier bloc, à 32 et 512 tokens visibles, identiques au bit près ; 16 générations retenues aux mêmes identifiants (comptes lus dans les pages). | 32 |
| W1 | Dans le navigateur, Bonsai 1.7B Q1_0 décode plus vite que BitGPU avec les mêmes tokens dans chaque session appariée sur les trois GPU. | 95 sessions appariées, minimum +9,87 %. | 95 |
| [W3a](ARBRE.fr.md) | Sur l'Adreno 840, la médiane des sessions appariées atteint +20 % dans chaque campagne. | Médiane toutes sessions +23,2 % ; campagne la plus basse +21,8 %. | 19 |
| [W3b](ARBRE.fr.md) | Sur l'Intel Xe-LPG, la médiane des sessions appariées atteint +20 % dans chaque campagne. | Médiane toutes sessions +45,2 % ; campagne la plus basse +35,5 %. | 29 |
| [W6a](ARBRE.fr.md) | Sur l'Intel Xe-LPG, le rapport du débit à 384 tokens d'entrée sur celui à 128 vaut 0,830. | Mesuré 0,826, 0,823, 0,814, dans 0,800 à 0,860 ; attendu 0,830. | 3 |
| [W7b1](ARBRE.fr.md) | Sur l'Intel Xe-LPG, le partage du cache KV donne un débit supérieur à celui du noyau d'origine. | Même worker : débit +1,07 à +7,74 % sur 15 séries ; durée -5,27 à -3,73 % sur 6 sessions ; trois modèles résidents : 2 séries sur 6 plus lentes. | 21 |
| [W7d](ARBRE.fr.md) | Sur l'Intel Xe-LPG, un seuil fixe de 481 positions visibles raccourcit la durée de la requête. | Durée -0,91 à -0,71 % dans un worker (3 sessions) ; -5,77 à +4,28 % avec trois modèles résidents ; partage permanent -4,37 à -3,73 %. | 3 |
| [N1](ARBRE.fr.md) | Sur une projection Q1_0 de 2 048 × 2 048, LUT8 par bloc de 128 colonnes bat le scalaire et le noyau à voies sur six processeurs. | 9 séries sur trois plateformes : 9,2 à 19,3 fois le scalaire, 3,6 à 7,4 fois les voies. | 9 |
| N3 | Avec 16 Kio de tables, une seule règle de choix reste à moins de 5 % du meilleur noyau sur six hôtes. | 6 séries, 1 règle, surcoût au plus 3,98 % du meilleur noyau par forme. | 6 |
| [N4](ARBRE.fr.md) | Sur une projection de 2 048 colonnes, le croisement de LUT4 vers LUT8 se situe entre 16 et 1 024 lignes. | À 16 lignes LUT4 gagne dans 9 séries ; à 1 024 LUT8 dans 9 ; aucune mesure entre. | 18 |
| [N5](ARBRE.fr.md) | Sur le Core Ultra 9 275HX, LUT8 par panneaux de 1 024 lignes lit au moins 2 fois plus de poids par seconde que panel4, à froid comme à chaud, de 1 à 24 threads. | 8 séries, 2,39 à 5,58 fois plus de poids par seconde. | 8 |
| [N5b](ARBRE.fr.md) | Dans une deuxième session sur le Core Ultra 9 275HX, la table lit encore au moins deux fois plus de poids par seconde que panel4. | 8 séries, 3,35 à 5,84 fois. | 8 |
| [N9](ARBRE.fr.md) | Sur le OnePlus 15, à quatre threads, le noyau à quatre lignes décode la génération entière au moins deux fois plus vite que le scalaire. | 5 paires alternées, 2,31 à 2,62 fois ; premier bloc seul, un thread : 3,94 à 3,95 fois. | 5 |
| [N10](ARBRE.fr.md) | Sur le OnePlus 15, à noyau égal, garder les threads d'aide pendant la génération décode plus vite que les recréer à chaque projection. | 5 paires alternées, 1,60 à 1,68 fois, soit +59,6 % au moins. | 5 |
| M1 | Sur Bonsai 1.7B, le cache KV Q8 à échelle FP16 par 16 valeurs atteint au moins 98,5 % d'accord et une KL moyenne de 0,002 au plus sur chaque paire. | 1 010 accords pour 1 009 exigés, KL 0,000887 ; puis 1 009 pour 1 009, KL 0,000676 ; marge de 0 position sur le contrôle. | 2 |
| [M5](ARBRE.fr.md) | À taille égale, garder les clés en FP16 et les valeurs en Q8/32 donne plus d'accords et une KL plus basse que l'inverse. | 1 021 contre 1 005 accords, KL 61 fois plus faible ; 1 020 contre 1 002, KL 53 fois plus faible. | 2 |
| [M9](ARBRE.fr.md) | La taille du cache KV vaut exactement 57 344 × S × (b/8 + 2/G) octets. | 49 tailles sur 49 égales à la formule. | 49 |
| [H1](ARBRE.fr.md) | Sur le OnePlus 15, le premier token prend plus de la moitié de la durée d'une requête pour Bonsai 2 4B et 9B. | 4B à 4 % de batterie 66,7 % ; 4B à 91 % 66,7 % ; 9B à 84 % 62,4 % ; minimum 62,4 %. | 3 |

Les marges les plus minces sont celles de M1, avec 0 position sur le contrôle (1 009 accords pour 1 009 exigés). W6a a une mesure basse de 0,814 pour une borne de 0,800. La campagne la plus basse de W3a atteint +21,8 % pour un seuil de +20 %. X3b garde une marge de 0,0143 pour un seuil de 0,05. N3 a un surcoût de 3,98 % pour une limite de 5 %. W7d et W7b1 ont aussi des gains faibles dans un worker : durée de -0,91 à -0,71 % et débit de +1,07 à +7,74 %. Ce sont les feuilles à éprouver de nouveau en premier.

## Deuxième passe : les essais

Trois feuilles portent un test nommé `trial.…` : X4d, N4b et N5b. Le tableau donne la règle écrite avant la mesure dans `trials/criteria.md`, le relevé, le verdict et l'effet.

| Feuille | Règle écrite avant la mesure | Mesure | Verdict | Effet |
|---|---|---|---|---|
| X4d (`trial.panels_same_bits_again`) | Essai floors, règle de X4b : `rel_rms_vs_scalar` de panel4 doit être exactement zéro sur ses huit lignes ; une seule ligne non nulle réfute. | Deuxième session : 8 séries sur 8 sans écart au chemin scalaire. | tient | X4b est confirmée sur une deuxième session. |
| N4b (`trial.change_within_a_factor_of_two`) | Essai crossover : le changement tombe dans un facteur deux de 450 lignes, donc au-dessus de 225 et sous 900. Médiane sur 16 tours du rapport `temps(lut8_k128)/temps(lut4)` ; médiane < 1 à 225 ou > 1 à 900 contredit. Deux ou trois séries réfutent, une conteste. Série écartée si l'erreur de contrôle dépasse 1e-4 ou si un autre programme charge le processeur. | Séries 1 à 3 : 0,83, 0,86, 0,86 à 225 lignes ; 0,72, 0,72, 0,72 à 900 ; croisement vers 131, 127 et 131 lignes. | réfutée | N4b est réfutée ; N4 tient, car 127 à 131 lignes restent entre 16 et 1 024. N4c doit éprouver 112 à 160 lignes. |
| N5b (`trial.table_doubles_panels_again`) | Essai floors, règle de N5 : pour chacun des huit couples (threads, régime), rapport `gb_per_s` de lut8-panel1024 à panel4 ; un couple sous 2 contredit ; deux ou plus réfutent, un conteste, aucun tient. Série écartée si un autre programme charge le processeur. | Deuxième session, 8 séries : 3,35 à 5,84 fois plus de poids par seconde. | tient | N5 tient sur deux sessions, avec un minimum de 3,35 fois. |

Avant l'essai, N5 et X4b tenaient sur une seule session de l'étude Magnitude. Les trois séries de crossover ont tourné seules sur la machine, une minute en tout. L'erreur de contrôle la plus grande vaut 3,9e-8 pour une limite de 1e-4. À 225 lignes, les 48 tours des trois séries sont sous 1, le plus haut vaut 0,936. Les médianes baissent quand les lignes augmentent. La règle demandait deux séries sur trois pour réfuter ; les trois séries vont dans le même sens. Pour l'essai crossover, la règle écartait aussi une série dont l'erreur de contrôle dépasse 1e-4. Une première tentative n'a rien mesuré : le programme ne se compilait pas, à cause d'un nom de fichier en conflit, corrigé avant toute mesure.

L'essai crossover contredit la prédiction enregistrée du compte des additions, 450 lignes à un facteur deux près. Il réfute N4b. Il ne contredit pas N4 : le croisement mesuré, 127 à 131 lignes, reste entre 16 et 1 024 lignes. Aucun essai ne contredit une conjecture qui tenait déjà dans l'arbre ; N5 et X4b sont confirmées.

La première session de l'essai floors a été écartée, comme la règle l'impose. De petites commandes (recherches de texte, scripts courts) tournaient sur la machine pendant la mesure. Son fichier est gardé, `trials/floors-discarded.csv`. Elle donnait des rapports de 3,56 à 6,71 et un écart nul sur les huit séries de panel4. Elle donnait donc le même verdict que la session retenue. La session retenue a tourné seule, trois minutes.

L'essai floors rapporte sans décider la part du plancher mémoire que panel4 atteint. Dans la session retenue, panel4 atteint 4,4 % et 4,6 % à 1 thread, puis 6,6 % et 7,2 % à 4. À 8 threads, il atteint 8,7 % et 8,9 % ; à 24 threads, 15,3 % et 16,8 %. La session de l'étude Magnitude donnait 10,5 % et 8,7 % à 8 threads, 14,1 % et 15,8 % à 24. À 8 et 24 threads, les tours de panel4 s'écartent de 31 à 56 % entre le plus court et le plus long, dans les trois sessions. La part du plancher n'entre pas dans le verdict de N5 ni de X4b. La dispersion des tours n'entre pas non plus dans le verdict. Ces chiffres ne décident pas N6, déjà réfutée à 8 et 24 threads, ni N7, qui reste à éprouver sur le OnePlus 15, de 1 à 8 threads.

## Ce que la recherche de passages a apporté

Les 632 pages du dépôt ont été découpées en 3 580 passages, et chaque passage comme chaque conjecture a reçu un vecteur (724 492 tokens envoyés au service d'embeddings, liens, adresses et noms retirés). [links.csv](links.csv) donne pour chaque feuille ses huit passages les plus proches. Cette recherche ne décide d'aucun verdict : elle dit où regarder.

Elle a montré que l'arbre ignorait des mesures consignées sur le téléphone, rangées dans les comptes rendus de validation et non dans les pages d'étude. Quatre feuilles en viennent : N9, N10 et X4e pour les noyaux natifs sur le OnePlus 15, X5 pour les tolérances des opérateurs (NFR-01). [coverage.csv](coverage.csv) liste les passages chiffrés les plus éloignés de toute conjecture : il reste surtout l'arithmétique des opérateurs et les limites du chargeur de poids, que les tests du dépôt couvrent et que l'arbre ne lit pas. [tensions.csv](tensions.csv) rapproche 21 couples de passages proches qui partagent un chiffre et diffèrent sur d'autres. Dans les huit couples où une page d'étude redonne la mesure d'un compte rendu, les écarts relus sont des arrondis ou d'autres colonnes du même tableau : aucune contradiction n'y a été relevée. Les treize autres rapprochent des campagnes distinctes.

## Programme de tests

Chaque feuille figure dans un seul groupe : celui du premier moyen que son test demande. La règle est celle de l'arbre. N4, N5 et X4b n'ont pas de ligne : leur suite est portée par N4c, N5b et X4d.

### L'ordinateur de bureau seul

Ces tests ne demandent que l'ordinateur de bureau, sans modèle : 3 feuilles.

| Feuille | Test suivant | Règle de décision |
|---|---|---|
| M9 | Dans le moteur, allouer le cache KV pour plusieurs longueurs, largeurs de bits et tailles de groupe ; relever les octets hors en-tête et les comparer à 57 344 × S × (b/8 + 2/G). | Exact : égalité à l'octet ; une seule taille qui diffère d'un octet réfute. |
| N4c | Nouvel essai sous un nouveau nom, règle dans trials/criteria.md avant la mesure : huit nombres de lignes de 80 à 225, trois séries, un jour différent ; puis la même mesure sur ARM et dans Chrome, où rien ne dit que les bornes sont les mêmes. | Règle à écrire avant la mesure. |
| X5 | Lancer les oracles du dépôt avec --check sur leurs jeux de référence : operator_oracle.py, position_oracle.py et attention_oracle.py, dans le dossier scripts/. | NFR-01 : tolérances absolues et relatives documentées par opérateur ; pas de NaN ni d'infini. |

### Un modèle sur l'ordinateur de bureau

Ces tests chargent un modèle sur l'ordinateur de bureau, processeur ou GPU : 18 feuilles.

| Feuille | Test suivant | Règle de décision |
|---|---|---|
| H3 | Sur le PC de contrôle (Linux x86-64, NVIDIA Blackwell, Chrome 159.0.8154.112), au moins trois sessions appariées alternant l'importeur TacosGPU et BitGPU d'origine ; Bonsai 2 4B, Bonsai 2 9B et Bonsai 2.5 27B, 128 entrées et 128 sorties, trois échauffements et cinq mesures. | Un écart de débit supérieur à 5 % dans un sens ou dans l'autre dans au moins deux sessions appariées réfute. |
| M1 | Rejouer la sonde à 512 positions sur deux nouvelles paires de textes imposés, en lisant tout le cache arrondi, contre les mêmes poids avec activations et cache F32 ; relever l'accord top-1 et la KL moyenne par paire. | Moins de 98,5 % d'accord ou plus de 0,002 de KL moyenne sur les deux paires réfute. |
| M4 | À 512 positions, comparer le cache Q8 avec et sans protection FP16 des premières positions sur les quatre textes, en trois sessions appariées à ordre alterné ; relever l'accord top-1 et la KL moyenne par texte et par paire. | La protection ne gagne pas sur au moins deux paires de textes indépendantes réfute. |
| M5 | À 512 positions, comparer clés FP16 avec valeurs Q8/32 contre clés Q8/32 avec valeurs FP16 sur quatre textes, en trois sessions appariées à ordre alterné ; relever l'accord top-1 et la KL moyenne par paire. | La première configuration ne gagne pas sur les deux écarts dans au moins deux paires réfute. |
| M7 | À 512 positions, lire tout le cache arrondi et le prompt sur PO.md, FORMAT.md, BDD.md et q1.rs, contre les mêmes poids avec activations et cache 32 bits ; vérifier d'abord les contrôles de criteria.md (kv8_g16 : 1 010 accords, KL 0,000887 ; kv4 : 789 accords) ; écarter le passage si l'écart dépasse une position ou 2 % sur la KL. | Le cache 4 bits tourné ou centré manque 98,5 % d'accord ou 0,002 de KL sur les positions réunies (1 009 sur 1 024) réfute. |
| M8 | À 512 positions, comparer l'échelle par canal et par page à l'échelle pour 16 valeurs sur les quatre textes, en trois sessions appariées à ordre alterné ; relever l'accord top-1 et la KL moyenne contre les mêmes poids avec activations et cache F32. | L'échelle par canal et par page donne moins d'accords ou une KL plus haute que l'échelle pour 16 valeurs dans au moins deux paires réfute. |
| M10 | Sur le Core Ultra 9 275HX avec GPU Intel Xe-LPG, décoder 128 tokens avec 128 puis 384 tokens d'entrée, cache F32 contre Q8 par groupes de 16, en trois sessions appariées où l'ordre alterne ; relever le débit et les octets lus par token. | Q8 n'augmente pas le débit dans au moins deux sessions réfute. |
| W3b | Sur l'Intel Xe-LPG, deux campagnes de trois sessions appariées alternant Bonsai 1.7B Q1_0 avec le profil retenu et BitGPU sur les mêmes tokens ; mesurer la médiane des gains de débit de décodage dans chaque campagne. | Deux médianes sous +20 % réfutent. |
| W3c | Sur la RTX 5070 Ti Laptop, une nouvelle campagne de trois sessions appariées alternant Bonsai 1.7B Q1_0 avec le profil retenu et BitGPU sur les mêmes tokens ; mesurer la médiane des gains et la comparer à la campagne variantes à +19,7 %. | Une médiane sous +20 % porte à deux campagnes sous le seuil et réfute. |
| W6a | Sur l'Intel Xe-LPG, trois sessions indépendantes avec Bonsai 1.7B Q1_0, en alternant l'ordre de 128 et 384 tokens d'entrée ; calculer le rapport du débit à 384 sur celui à 128. | Deux sessions hors de l'intervalle 0,800 à 0,860 réfutent. |
| W7b1 | Sur l'Intel Xe-LPG, trois sessions appariées dans un même worker, avec les mêmes tampons et un seul modèle résident Bonsai 1.7B Q1_0, en alternant partage du cache KV et noyau d'origine ; mesurer le débit de décodage. | Deux sessions où le débit du partage ne dépasse pas celui du noyau d'origine réfutent. |
| W7d | Sur l'Intel Xe-LPG, trois sessions dans un même worker avec les mêmes tampons et un seul modèle résident Bonsai 1.7B Q1_0, en alternant le seuil fixe de 481 positions et le noyau d'origine ; mesurer la durée à 384 tokens d'entrée et 128 en sortie. | Deux sessions où le seuil fixe ne raccourcit pas la durée réfutent. |
| X2b | Sur la RTX 5070 Ti Laptop, refaire les cinq entrées du 1.7B avec le noyau à seize voies ordonnées, en trois sessions et en alternant l'ordre des entrées dans le même worker ; comparer chaque sortie de 128 tokens aux identifiants natifs. | Échoue si une seule sortie diffère ; exact : identifiants égaux. |
| X2c | Sur la RTX 5070 Ti Laptop, refaire les cinq entrées du 1.7B avec le profil à quatre voies, en trois sessions et en alternant l'ordre des entrées ; comparer les 128 identifiants de chaque sortie aux identifiants natifs. | Échoue si une seule sortie diffère ; exact : identifiants égaux. |
| X3b | Sur la RTX 5070 Ti Laptop, rejouer les 56 lignes du 9B dans un autre navigateur ou avec un autre pilote, en trois sessions et en alternant l'ordre des lignes ; comparer chaque ligne au runtime CUDA et mesurer la marge des deux premiers candidats à chaque écart. | Échoue si une marge dépasse 0,05 (near_tie écrit avant la mesure). |
| X3c | Sur le 4B, rejouer les quatre lignes sous la règle int8 avec le préfixe imposé jusqu'au point d'écart, en deux sessions et en alternant l'ordre des lignes ; comparer le candidat du chemin processeur au premier candidat du runtime CUDA. | Échoue si un rejeu ne prend pas ce premier candidat ; exact : premier candidat du runtime CUDA. |
| X4a | Sur le 1.7B, rejouer les quatre noyaux processeur en Rust sur les deux positions de sortie, en trois sessions et en alternant l'ordre des noyaux ; comparer le premier token de chaque noyau. | Échoue si une position donne deux premiers tokens différents ; exact : même token. |
| X4c | Sur le 1.7B, faire une génération de 128 tokens avec la table de 8 bits par blocs et une autre avec le chemin scalaire sur la même entrée, en trois sessions et en alternant l'ordre des deux chemins ; comparer les 128 identifiants de chaque paire et l'empreinte SHA-256. | Échoue si un identifiant diffère ; exact : 128 identifiants égaux. |

### Le téléphone

Ces tests demandent le OnePlus 15 : 13 feuilles.

| Feuille | Test suivant | Règle de décision |
|---|---|---|
| D2 | Dans Chrome 159.0.8154.112 sur le OnePlus 15, au moins trois sessions appariées de 30 minutes avec Bonsai 1.7B Q1_0, en alternant l'ordre entre TacosGPU et BitGPU ; mesurer le débit de décodage et le gain session par session. | Un gain qui s'annule ou s'inverse avant 30 minutes dans au moins deux sessions appariées réfute. |
| H1 | Dans Chrome 159.0.8154.112 sur le OnePlus 15, au moins trois sessions appariées avec Bonsai 2 4B et Bonsai 2 9B, à 128 entrées et 128 sorties, en alternant l'ordre des modèles ; mesurer la part du premier token dans la durée de la requête. | Une part inférieure ou égale à 50 % dans au moins deux sessions indépendantes réfute. |
| H5 | Sur le OnePlus 15, dans Chrome 159.0.8154.112, au moins deux paires de sessions, l'une avec Bonsai 2.5 27B et l'autre avec Bonsai 2 4B, en alternant l'ordre et en admettant un modèle à la fois ; mesurer Android MemAvailable avant chargement et le comparer à 7,41 GiB + 320 MiB + 768 MiB. | Deux sessions du 27B où Android MemAvailable est inférieur à cette somme réfutent. |
| N3 | Sur le OnePlus 15, non utilisé pour construire la règle, 16 tours appariés par forme avec la règle à 16 Kio et le meilleur noyau par forme, en alternant l'ordre ; comparer le surcoût pondéré par les multiplicités (56, 56, 56, 28, 1) au meilleur noyau. | La règle est réfutée si le surcoût atteint ou dépasse 5 % dans au moins deux sessions indépendantes. |
| N5b | Sur le OnePlus 15, même mesure que N5, de 1 à 8 threads, avec la même règle. | Même règle que N5 : deux couples de threads et de régime sous un rapport de 2 réfutent, un seul conteste. |
| N7 | Sur le OnePlus 15, mesurer panel4 et la ligne mémoire à 1, 4 et 8 threads, à froid et à chaud, en trois sessions de 16 tours appariés où les deux méthodes alternent ; relever la médiane par tour du rapport entre le débit de panel4 et celui de la ligne mémoire. | La conjecture est réfutée si ce rapport atteint 10 % dans au moins deux sessions. |
| N9 | Sur le OnePlus 15, refaire cinq paires alternées à quatre threads sur la génération de 128 tokens, un autre jour, sans fixer les fréquences, comme dans la mesure d'origine ; puis la même mesure sur un second appareil ARM. | Deux paires sous un rapport de 2 réfutent. |
| N10 | Refaire cinq paires alternées sur le OnePlus 15 un autre jour, puis sur un second appareil ARM. | Deux paires sans gain réfutent. |
| W3a | Sur l'Adreno 840 du OnePlus, deux campagnes de trois sessions appariées alternant Bonsai 1.7B Q1_0 avec le profil retenu et BitGPU sur les mêmes tokens ; mesurer la médiane des gains de débit de décodage dans chaque campagne. | Deux médianes sous +20 % réfutent (NFR-06). |
| W6b | Sur l'Adreno 840 du OnePlus, trois sessions indépendantes avec Bonsai 1.7B Q1_0, en alternant l'ordre de 128 et 384 tokens d'entrée ; calculer le rapport du débit à 384 sur celui à 128. | Deux sessions hors de l'intervalle 0,800 à 0,860 réfutent. |
| W7b2 | Sur l'Adreno 840 du OnePlus, trois sessions appariées dans un même worker et trois sessions avec des workers distincts, en alternant partage du cache KV et noyau d'origine sur les mêmes prompts ; mesurer le débit de décodage par prompt. | Deux sessions où le débit du partage ne dépasse pas celui du noyau d'origine réfutent. |
| X1 | Sur le OnePlus 15, refaire tourner les quatre chemins du 1.7B sur l'entrée de contrôle de 15 tokens, en trois sessions et en alternant l'ordre des chemins ; comparer les 128 identifiants et l'empreinte SHA-256 de chaque sortie. | Échoue si une seule sortie diffère ; exact : même empreinte SHA-256. |
| X4e | Verser dans le dépôt les paquets JSON des 32 rejeux, pour que le test lise les mots et non une phrase ; puis refaire la comparaison sur la tête de sortie et sur les 28 blocs. | Exact : mots identiques au bit près ; le test lit le compte dans la page, pas les mots. |

### Plusieurs GPU

Ces tests demandent au moins deux des trois GPU : 3 feuilles.

| Feuille | Test suivant | Règle de décision |
|---|---|---|
| B3 | Sur le OnePlus 15 (Adreno 840) et sur Xe-LPG, écrire un plan apparié à l'avance et lancer au moins trois sessions par appareil, dans un même worker, en alternant l'ordre des deux réglages de Bonsai 1.7B Q1_0 ; mesurer l'écart de débit ou de durée entre les réglages dans chaque session. | Un écart d'au moins 2 % dont le signe change entre deux sessions réfute. |
| W1 | Sur l'Adreno 840, l'Intel Xe-LPG et la RTX 5070 Ti Laptop, trois sessions appariées par GPU en alternant Bonsai 1.7B Q1_0 avec le profil retenu et BitGPU sur les mêmes tokens ; mesurer le débit de décodage en tokens par seconde. | Deux sessions où le débit de TacosGPU n'est pas supérieur à celui de BitGPU réfutent. |
| X2d | Sur les trois GPU, refaire des paires de séries avec et sans partage sur les cinq prompts, en trois sessions et en alternant l'ordre des deux variantes dans un même worker. | Échoue si une paire diffère d'un seul identifiant ; exact : identifiants égaux. |

### Une machine ARM

Ces tests demandent une machine ARM autre que le téléphone, ou en plus de lui : 5 feuilles.

| Feuille | Test suivant | Règle de décision |
|---|---|---|
| D1 | Sur un appareil ARM64 réel, générer en continu pendant 30 minutes avec Bonsai 1.7B Q1_0, dans trois sessions séparées par un retour à la température de départ ; relever le débit par minute, la mémoire et la température. L'essai natif consigné s'est arrêté après 391 s à la demande du propriétaire : il ne compte pas. | Deux sessions où la génération s'arrête, manque de mémoire, ou finit sous 80 % du débit médian des cinq premières minutes réfutent. |
| M11 | Sur ARM64 Linux réel et Bonsai 1.7B à 512 positions, mesurer la mémoire de travail en trois sessions, en alternant cache KV FP16 et Q8/16 ; relever les pics par poste, hors poids et cache KV, et le budget total avec le KV inclus. | La mémoire de travail dépasse 57,78 Mio, soit 25 % des octets de tenseurs, dans au moins deux sessions réfute (NFR-03). |
| N1 | Sur Neoverse-V3, Neoverse-N2 et les hôtes x86 de l'étude, 16 tours appariés par appareil en alternant LUT8, le scalaire et le noyau à voies ; comparer les médianes des rapports par tour sur la projection 2 048 × 2 048. | La conjecture est réfutée si LUT8 ne dépasse pas les deux noyaux sur au moins deux appareils. |
| N8 | Question A02 de docs/DEVICES.md : sur un même appareil ARM64, à 1, 2 et 4 threads, générer 128 tokens ou jusqu'à EOS avec le noyau scalaire, le noyau NEON et un llama.cpp compatible, en trois sessions appariées et alternées ; relever le débit soutenu, l'énergie par token, la qualité et le budget de mémoire. | La conjecture est réfutée si le gain de débit reste sous +20 % et si l'énergie ne baisse pas de 20 % face à la meilleure référence compatible, ou si la qualité ou la mémoire se dégrade. |
| X4d | La même matrice synthétique sur ARM. Le premier bloc du modèle y est déjà comparé au chemin scalaire, voir X4e. | Même règle que X4b : une seule des huit séries avec un écart non nul réfute. |

## Limites

- Les seuils marqués « posé ici, après les données » ont été choisis après lecture des mesures. Une feuille qui tient sur un tel seuil n'a pas encore rencontré de test écrit d'avance : N3, N5, N9, W6a et H1. Les feuilles contestées W6b et H3 sont dans le même cas.
- Sept feuilles qui tiennent ou sont contestées reposent sur une ou deux unités : X3b, X4a, W6b, W7b2, M1, M4 et M5.
- La comparaison de H3 n'est pas appariée : elle oppose des sessions distinctes.
- X4e lit un compte écrit dans une page, non les mots comparés : les paquets de la mesure ne sont pas dans le dépôt.
- Les deux essais de la deuxième passe ont tourné sur un seul ordinateur de bureau. Ils ne disent rien d'ARM, du téléphone ni d'un navigateur.
- M8 ne repose que sur des valeurs synthétiques. N4c pose ses bornes après l'essai crossover : les mêmes mesures ne peuvent pas la tester.
- La CI hébergée lance les oracles de X5 à chaque poussée, mais l'arbre ne lit pas leur résultat.
- Les vecteurs de la recherche de passages viennent d'un service extérieur et restent hors de Git. Ils disent où regarder et ne décident rien.
