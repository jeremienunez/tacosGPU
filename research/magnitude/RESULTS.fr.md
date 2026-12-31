# Magnitude · ce que TacosGPU peut en tirer, et où faire mieux

**État au 31 décembre 2026.** Lecture du dépôt [magnitudedev/magnitude](https://github.com/magnitudedev/magnitude)
au commit `1691bf5`, puis une mesure sur le PC de bureau. Rien de Magnitude n'a été
compilé ni exécuté. Le téléphone n'a pas été mesuré : le banc comparatif le tenait.

Quatre sortes d'affirmations, jamais mélangées :

- **Lu** : présent dans leur code ou leurs documents, [ligne citée](SOURCES.md).
- **Chez eux** : un chiffre qu'ils ont consigné sur leur matériel, non refait ici.
- **Mesuré ici** : [floors.csv](floors.csv) et [admission.csv](admission.csv).
- **Hypothèse** : à vérifier, avec l'expérience qui tranche.

## En bref

1. Magnitude vise le PC et le serveur. Les téléphones sont hors de son périmètre et
   il n'a aucun chemin pour navigateur (lu). Ce n'est pas un concurrent sur notre terrain : c'est une source
   de méthodes.
2. Son point faible est notre cœur de métier. D'après leur propre tableau, les
   poids à un bit tournent entre 15 et 42 % de ce que la machine permet, sur leurs
   quatre moteurs (chez eux). La cause est lue dans le code : chaque bit est déplié
   en octet, puis multiplié.
3. Mesuré ici avec leur méthode : notre chemin natif actuel lit les poids à 4 à 7 %
   du plancher de ce PC sur un à quatre cœurs. La table de sommes de l'étude edge
   monte à 17 à 26 %, soit 3,6 à 5 fois plus vite. Le natif a donc de la marge dans
   le noyau lui-même.
4. Calculé sur nos mesures déjà consignées : sur Intel Xe-LPG, le décodage WebGPU lit
   déjà 31,8 Go de poids par seconde, pour une ligne mémoire de 67 à 80 Go/s sur ce
   PC. Il reste au plus un facteur 2,1 à 2,5 à gagner par le noyau. Au-delà, il faut
   lire moins d'octets par token ou sortir plusieurs tokens par passe.
5. Leur règle d'admission laisse passer 19,6 % d'erreur sur une projection à un bit.
   Nous gardons l'égalité bit à bit, plus stricte et moins chère à vérifier.
6. À reprendre : le plancher de décodage comme unité de mesure, le réglage par
   unités sous budget, les sondes d'appareil, le test du signe apparié.

## 1. Leur point faible : le un bit

Magnitude mesure chaque noyau contre un **plancher de décodage** : le temps qu'il
faut à l'appareil pour seulement lire les poids, soit octets ÷ débit mémoire, plus un
lancement. Un noyau à 100 % ne peut plus gagner qu'en lisant moins d'octets (lu).

Leur tableau pour Q1_0, du rôle de matrice le plus lent au plus rapide (chez eux, un
seul commit du 14 novembre, peut-être en retard) :

| Moteur | Part du plancher | Cause qu'ils donnent |
|---|---:|---|
| CPU, Threadripper 2990WX | 15 à 31 % | « strictly compute-bound » : le produit entier ne suit pas la mémoire |
| CUDA, RTX 3090 | 22 à 33 % | sept colonnes sur huit vides quand il n'y a qu'une ligne |
| Metal, M4 Pro | 35 à 42 % | Q1_0 **plus lent que Q2_0** malgré deux fois moins d'octets |
| Vulkan, RTX 3090 | 24 à 39 % | 6,21 µs par lancement, produits F32 scalaires |

Ce qu'on lit dans le code explique ces chiffres. Q1_0 n'a pas de noyau à lui : il
passe par le chemin commun des petits entiers. Sur ARM, chaque bit devient un octet
valant −1 ou +1, puis entre dans le produit entier `sdot`. Aucun comptage de bits,
aucune table de sommes. TQ1_0 est élargi à deux bits à l'import, parce qu'aucun de
leurs moteurs n'est limité par les 18 % d'octets économisés.

**Ce que cela nous dit.** Un moteur général traite le un bit comme un petit entier.
Un moteur fait pour le un bit n'a aucune multiplication à faire : il choisit un signe,
ou il additionne des sommes déjà calculées. C'est là que nous pouvons passer devant.
Leur dernière remarque se retourne aussi : pour qui est près du plancher, chaque octet
en moins est du débit en plus. Les formats ternaires denses de TG-013 comptent donc.

## 2. Mesuré ici : nos projections Q1_0 contre le plancher du PC

**Hypothèse.** Le chemin natif actuel est loin du plancher, et la table de sommes de
l'[étude edge](../edge/RESULTS.fr.md) s'en rapproche.

**Protocole.** [floors.rs](floors.rs) projette une matrice Q1_0 synthétique de 2 048
colonnes. À froid, 288 Mio de poids, soit 8 fois le dernier cache : chaque thread lit
sa propre bande. À chaud, 576 Kio relus 64 fois, pour voir le calcul seul. La **ligne
mémoire** est le débit de lecture de 2 Gio par les mêmes threads. Chaque tour passe
toutes les méthodes puis la ligne, si bien qu'une dérive pèse sur toutes. La part du
plancher est la médiane, tour par tour, du débit de la méthode sur celui de la ligne.

- **Témoins** : `scalar`, le chemin de référence du moteur ; `panel4`, le chemin
  natif actuel, quatre lignes à la fois.
- **Variable** : `lanes8` et `lut8-panel1024` de l'étude edge. La seconde prépare, par
  bloc de 128 colonnes, 16 tables de 256 sommes : 16 Kio vivants.
- **Machine** : Core Ultra 9 275HX, 8 cœurs rapides et 16 économes, Linux 7.0,
  rustc 1.93.1, sur secteur. Révision `8c3da4c` plus ce dossier.

Régime à froid. Chaque cellule donne les Go de poids lus par seconde, puis la part
du plancher.

| Cœurs | Ligne mémoire | `scalar` | `panel4` | `lanes8` | `lut8-panel1024` |
|---|---:|---:|---:|---:|---:|
| 1 rapide | 26,1 Go/s | 0,05 · 0,2 % | 1,13 · 4,3 % | 0,57 · 2,2 % | 4,49 · 17,2 % |
| 4 rapides | 67,9 Go/s | 0,21 · 0,3 % | 4,47 · 6,6 % | 2,27 · 3,3 % | 16,83 · 24,8 % |
| 8 rapides, bridés | 79,7 Go/s | 0,41 · 0,5 % | 8,56 · 10,5 % | 4,11 · 4,8 % | 20,44 · 27,3 % |
| 24, tous | 77,1 Go/s | 0,81 · 1,0 % | 10,63 · 14,1 % | 7,92 · 10,0 % | 41,62 · 51,8 % |

À chaud, la table atteint 23,0 %, 25,9 %, 37,7 % puis 95,1 % ; `panel4` reste entre
4,6 et 15,8 %.

**Ce qu'on en tire.**

- La table va 3,6 à 5,0 fois plus vite que `panel4` sur un et quatre cœurs, et 2,4 à
  5,6 fois sur l'ensemble des lignes, séries bridées comprises.
- Avec 24 cœurs à chaud, la table calcule aussi vite que la mémoire peut lire : le
  calcul n'est plus la limite. À froid elle s'arrête à 52 %. **Hypothèse** : l'écart
  vient de l'ordre de parcours, bloc de colonnes par bloc de colonnes, qui relit le
  même panneau de 1 024 lignes seize fois par sauts de 288 octets.
- `panel4` rend les mêmes bits que `scalar`. La table s'en écarte de 1,2 × 10⁻⁷ en
  erreur relative : ses sommes F32 suivent un autre ordre. Chez nous c'est un
  changement d'arithmétique, qui demande une preuve sur le modèle (voir la partie 4).
- Ordre de grandeur, **non mesuré sur le modèle** : lire les 241,9 Mo de poids de
  Bonsai 1.7B prend au mieux 3,6 ms sur quatre cœurs rapides, soit 281 passes par
  seconde. À ce débit, `panel4` en ferait 18 et la table 70.

**Comparaison avec Magnitude.** Même mesure, autre machine. À pleins cœurs, leur noyau
Q1_0 est à 15 à 31 % (chez eux), `panel4` à 14 % et la table à 52 % (ici). Ce n'est
pas un classement : ce portable a plus de calcul par Go/s de mémoire que leur
Threadripper de 2018. Seul un essai des deux moteurs sur la même machine trancherait.

**Limites.** Un seul PC, en x86, pas le téléphone. Poids et entrée synthétiques, une
seule forme. Bandes égales par thread : à 24, les cœurs économes fixent le temps. Le
processeur a bridé sa fréquence pour cause de chaleur, 499 fois pendant la série à 4
et 8 cœurs et 151 fois à 24 : les lignes à 8 cœurs varient du simple au double d'un
tour à l'autre. Une autre session travaillait sur la machine. Activations en F32, alors
que notre chemin GPU les passe en INT8.

**Décision.** La méthode est retenue. Le noyau natif est la première cible, et la
mesure qui manque est la même sur le téléphone.

## 3. Calculé : le décodage WebGPU est déjà près du plancher

Aucune mesure nouvelle ici : un calcul sur des séries déjà consignées. À chaque token,
le graphe WebGPU relit tous les poids, soit [241 861 536 octets](../../docs/WEBGPU_GENERATION.md#device-graph-and-memory),
et les clés et valeurs F32 du préfixe, soit 229 376 octets par position visible.
**Hypothèse du calcul** : chaque clé et chaque valeur est lue une fois par token.

Débits de la [comparaison après calibrage](../prefill/CALIBRAGE.fr.md#comparaison-avec-bitgpu),
128 tokens produits :

| GPU | tok/s à 128 puis 384 d'entrée | Go/s de poids seuls | Go/s avec le cache KV | Baisse mesurée |
|---|---:|---:|---:|---:|
| Intel Xe-LPG | 131,59 · 107,12 | 31,8 · 25,9 | 37,6 · 36,9 | −18,6 % |
| OnePlus Adreno 840 | 120,50 · 106,34 | 29,1 · 25,7 | 34,5 · 36,7 | −11,8 % |
| RTX 5070 Ti Laptop | 500,39 · 454,87 | 121,0 · 110,0 | 143,1 · 156,8 | −9,1 % |

De 128 à 384 tokens d'entrée, les octets lus par token passent de 286,0 à 344,7 Mo.
Si la mémoire seule fixait le temps, le débit baisserait de 17,0 %.

- **Xe-LPG.** Ce GPU partage la mémoire du processeur, dont la ligne mesurée ici vaut
  67 à 80 Go/s. Le décodage en lit déjà 31,8 pour les seuls poids : il reste au plus
  un facteur 2,1 à 2,5 pour un noyau qui sort un token par passe. Le débit total reste
  à 37 Go/s d'une longueur d'entrée à l'autre. C'est un indice, pas une preuve : le
  calcul de l'attention grandit lui aussi avec le préfixe.
- **Adreno 840.** Même ordre de grandeur, 34 à 37 Go/s. La ligne du téléphone n'est
  pas mesurée : on ne sait pas encore quelle part du plancher cela fait.
- **RTX.** Le débit lu monte avec le contexte : un coût fixe par token domine encore.
  C'est le régime que Magnitude attribue aux lancements.
- **Natif sur le téléphone.** 2,66 tok/s sur quatre threads, soit 0,64 Go de poids par
  seconde. Sur ce PC, `panel4` en lit 4,47 avec quatre cœurs.

**Ce que cela change.** Sur GPU mobile et intégré, régler encore le noyau rapportera
peu. Les deux leviers qui restent sont ceux que Magnitude nomme pour un noyau au
plancher : moins d'octets par token, et plusieurs tokens par passe.

## 4. Leur règle d'admission ne protège pas un modèle à un bit

Leur document décrit une règle, leur code en applique une autre depuis le 29 novembre
(lu) : un noyau plus rapide est admis si son erreur relative reste sous
2^−1,85 × √b, où b est le bruit d'arrondi supposé des poids. [admission.py](admission.py)
refait ce calcul et mesure ce qu'il laisse passer sur une projection à un bit.

| Jeu de codes | Bruit b | Erreur admise |
|---|---:|---:|
| Un bit, Q1_0 | 0,500 | 19,6 % |
| Ternaire, TQ2_0 | 0,383 | 17,2 % |
| Seize codes, Q4_0 | 0,092 | 8,4 % |
| 256 codes, Q8_0 | 0,006 | 2,1 % |

| Changement essayé sur une projection à un bit | Erreur mesurée | Admis chez eux |
|---|---:|---|
| Activations sur 8 bits | 0,5 % | oui |
| Activations sur 4 bits | 10,0 % | oui |
| 0,5 % des signes lus de travers | 14,6 % | oui |
| 1 % des signes lus de travers | 19,3 % | oui, de justesse |
| Activations sur 3 bits | 21,7 % | non |

La règle compare l'erreur d'un noyau au bruit que l'arrondi a déjà mis dans les
poids. Pour un modèle entraîné en un bit, ce bruit n'existe pas : les bits sont le
modèle. Un noyau qui lirait un signe sur cent de travers passerait.

**Notre règle, plus stricte et moins chère.**

- Un réglage de **forme** ne change aucun bit : largeur des voies quand l'ordre des
  sommes est fixé, taille des panneaux, découpage en threads. On l'admet par égalité
  des empreintes de scores, sans seuil.
- Un réglage d'**arithmétique** change des bits : ordre des sommes, précision des
  activations, cache KV compressé. Il demande une preuve sur le modèle : premier
  token divergent et divergence KL sur les entrées de référence.
- Un seul ordre de sommation pour tous les appareils, comme le [correctif RTX](../prefill/RTX.fr.md)
  l'a fait à la main. Magnitude tient déjà cette règle entre ses paliers de processeur.

## 5. Ce qu'on reprend, en mieux

| Idée | Chez eux (lu) | Chez nous, en mieux | Rattachement |
|---|---|---|---|
| Plancher de décodage | Tableaux par moteur et par format, sans données brutes | Un banc qui l'imprime, CSV versionné, à porter sur le téléphone et en WGSL | Profilage, P1 |
| Noyau à un bit | Bit déplié en octet, puis produit entier | Table de sommes ou choix de signe, sans multiplication | TG-008 |
| Réglage au chargement | 60 s après le chargement, sur les vrais poids, natif seulement | Pendant le téléchargement, sur des bits synthétiques, gardé par adaptateur, pilote et empreinte du shader | TG-012 |
| Unités sous budget | L'effort va où le gain attendu par seconde est le plus grand ; le réglage par défaut reste toujours permis | Étendre le [calibrage de 400 ms](../prefill/CALIBRAGE.fr.md) d'une décision à plusieurs. Les voies 4 ou 16 valent +61 % sur Adreno et restent un choix de compilation | TG-012 |
| Sondes d'appareil | Un petit noyau au résultat attendu, dans son propre processus, une fois par version de pilote | Sondes WGSL : `fma` vraiment fusionné, conversion d'octets signés, 512 ou 1 024 invocations. Jamais de décision sur un nom d'appareil | TG-011, TG-012 |
| Comparer deux noyaux | Test du signe apparié, sept tours tous gagnants au minimum | À reprendre tel quel pour arrêter tôt | Bancs |
| Mesurer à froid | Copies valant 4 fois le dernier cache, mais sur CUDA seulement : processeur, Metal et Vulkan sont chronométrés à chaud | À froid partout, tours appariés, compteur de bridage thermique noté | Bancs |
| Vérifier plusieurs lignes | Huit positions vérifiées en une passe pour le prix d'un pas, une fois au plancher | Nos panneaux de 4, 8 et 16 positions existent pour le premier token : les essayer au décodage | P3 |
| Cache KV | Clés sur 8 bits et valeurs sur 4 par défaut, sans tableau de qualité | Q8 par groupes de 16, admis par premier token divergent | TG-015 |
| Mémoire | Pas d'allocation sans ligne au registre ; un coût non mesuré compté à sa borne haute | Compter ainsi pipelines et alignements du pilote dans le [plan mémoire](../../docs/MEMORY.md) | TG-002 |
| Preuves | Aucun résultat brut versionné ; l'intégration continue ne lance aucun noyau | Garder nos CSV, la provenance et les essais appariés | — |

Déjà fait chez nous, rien à reprendre : le token choisi sur le GPU et le pas suivant
lancé sans attendre la relecture.

## 6. Ce qu'on ne reprend pas

- **Leur langage de noyaux et son compilateur**, 1,6 million de lignes. Nos variantes
  se comptent sur les doigts.
- **La recopie des poids** en tenseurs possédés à chaque chargement. Nous gardons des
  vues sur le fichier.
- **La marge d'admission**, pour la raison de la partie 4.
- **Le cache KV avec perte par défaut**, tant qu'aucune mesure de qualité ne l'appuie.
- **La lecture des experts depuis le disque**, faite pour des modèles plus gros que
  la mémoire. À rouvrir seulement pour un modèle à experts (TG-013).

## 7. Expériences proposées, par ordre

| # | Hypothèse | Témoin et variable | Mesure | Règle de décision |
|---|---|---|---|---|
| 1 | Le natif du téléphone est sous 10 % du plancher | Ce banc compilé pour ARM64, 1, 2, 4 et 8 threads | Ligne mémoire du SM8850, part de `panel4` | Sous 10 % : le noyau NEON passe devant tout autre travail natif. Au-dessus de 50 % : réduire les octets d'abord |
| 2 | Une table de sommes NEON double le décodage natif | `panel4` contre la table, dans le modèle entier, tours appariés | tok/s et 128 tokens produits | Adopter si le débit double et si les tokens sont les mêmes ; sinon essayer la somme finale ordonnée |
| 3 | Adreno et Xe-LPG décodent à plus de 60 % de leur plancher | Sonde WGSL : somme d'un tampon de 256 Mio, et un lancement vide | Ligne du GPU en Go/s, coût d'un lancement | Au-dessus de 60 % : arrêt du réglage des noyaux sur cet appareil. En dessous : continuer |
| 4 | Le cache KV en Q8 rend jusqu'à 27 % à 384 tokens d'entrée | KV F32 contre Q8, même session, 344,7 puis 270,8 Mo par token | tok/s, premier token divergent | Gain supérieur à 10 % et qualité tenue : poursuivre TG-015. Aucun gain : la mémoire n'est pas la limite |
| 5 | Le calibrage peut choisir seul les voies 4 ou 16 | Choix manuel contre choix mesuré, sur les trois GPU | Choix retenu, coût en ms, empreintes | Même choix que le meilleur réglage manuel, 400 ms au plus, mêmes bits |
| 6 | Quatre positions vérifiées coûtent moins de 1,5 pas | Passe de 1, 2, 4 et 8 lignes au décodage | Coût relatif d'une passe ; part de brouillons acceptés par recopie du prompt | Coût sous 1,5 et acceptation au-dessus de 40 % : construire le décodage spéculatif |
| 7 | L'ordre de parcours explique l'écart de la table à froid | Parcours par blocs contre parcours par lignes | Part du plancher à 24 cœurs | Si l'écart se ferme, garder l'ordre par lignes |
| 8 | Magnitude lit Q1_0 moins vite que nous sur la même machine | Magnitude sur ce PC, même GGUF, processeur, Vulkan et CUDA | tok/s et part du plancher | **Décision du propriétaire** : cela élargit le banc comparatif et fait tourner du code tiers |

## 8. Limites de cette note

- Rien de Magnitude n'a été compilé ni exécuté. Leurs chiffres sont les leurs, et leur
  tableau des planchers cite un fichier qui n'existe plus.
- Les lignes citées ont été rouvertes une à une. Une phrase des sources, marquée
  « non rouvert », vient d'une lecture automatique.
- La mesure tient à un PC, un jour, sous bridage thermique. Elle n'a pas été répétée.
- Ni la ligne mémoire du téléphone ni celle d'un GPU ne sont mesurées. La partie 3 est
  un calcul.
- Aucun code du moteur n'a changé. Le banc vit hors de l'espace de travail Cargo.
