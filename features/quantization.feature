# language: fr
Fonctionnalité: Kernels quantifiés déterministes et sûrs
  Les formats internes expérimentaux ne sont pas des formats GGUF.
  Toutes les opérations utilisent des buffers empruntés au caller.

  @implemented @bdd_q01_binary_gemv
  Scénario: Produit matrice-vecteur binaire avec deux échelles distinctes
    Étant donné les lignes [+1,-1,+1,-1,+1] et [-1,+1,-1,+1,-1]
    Et des échelles 0.5 et 2.0
    Quand je projette le vecteur [1,2,-3,4,0.5]
    Alors le résultat exact est [-3.75,15]

  @implemented @bdd_q02_ternary_gemv
  Scénario: Produit ternaire sans multiplication pour les zéros
    Étant donné les poids [+1,0,-1,+1,0] et une échelle 0.25
    Quand je projette [2,3,4,-2,7]
    Alors le résultat exact est [-1]

  @implemented @bdd_q03_signed_extremes
  Scénario: Inférence entière aux extrêmes int8
    Étant donné les activations [-128,127,-1,0,1] et des échelles unitaires
    Quand je calcule le produit binaire et ternaire par bit planes
    Alors les résultats exacts sont -255 et -127 respectivement
    Et les deux chemins sont égaux au calcul scalaire

  @implemented @bdd_q04_reserved_code
  Scénario: Rejeter le code ternaire réservé
    Étant donné un poids contenant le code binaire 11
    Quand je crée la matrice
    Alors je reçois InvalidCode

  @implemented @bdd_q05_malformed_input
  Scénario: Rejeter une matrice mal formée
    Étant donné une forme vide, des données tronquées, du padding non nul ou une échelle invalide
    Quand je crée la matrice
    Alors je reçois une erreur typée correspondante

  @implemented @bdd_q06_overflow
  Scénario: Détection de dépassement de capacité
    Étant donné usize::MAX lignes et 32 colonnes
    Quand je calcule la taille du stockage
    Alors je reçois SizeOverflow avant allocation

  @implemented @bdd_q07_dimension_mismatch
  Scénario: Buffers incompatibles
    Étant donné une matrice 1x4
    Quand je fournis une entrée, une sortie, une échelle ou un scratch de mauvaise longueur
    Alors je reçois InvalidLength
    Et la sortie sentinelle est préservée

  @implemented @bdd_q08_nonfinite
  Scénario: Aucun NaN ou infini silencieux
    Étant donné une entrée NaN, une échelle NaN ou un calcul qui déborde en F32
    Quand je lance le produit
    Alors je reçois NonFiniteInput, InvalidScale ou NonFiniteOutput

  @implemented @bdd_q09_scalar_popcount_equivalence
  Scénario: Équivalence scalaire et bit planes sur 72 configurations
    Étant donné les formats binaire et ternaire, 12 largeurs et 3 hauteurs
    Et une graine déterministe et des échelles par groupe
    Quand je calcule le produit avec les deux kernels et un oracle logique
    Alors tous les résultats sont identiques, y compris les groupes partiels

  @implemented @bdd_q10_reuse_workspace
  Scénario: Réutiliser le scratch sans contamination
    Étant donné un workspace réutilisé pour trois activations successives
    Quand je calcule les trois projections
    Alors les résultats sont 3, 0 et -128

  @implemented @bdd_q11_q1_block_layout
  Scénario: Lire un bloc GGML Q1_0 de 18 octets
    Étant donné une échelle FP16 de 0,5 et les bits 0, 7, 8 et 127 à un
    Quand je décode les 128 poids du bloc
    Alors seuls ces quatre poids valent +0,5 et les autres valent -0,5
    Et la projection sur un vecteur de uns vaut -60

  @implemented @bdd_q12_q1_rows_and_scales
  Scénario: Passer entre groupes et lignes sans mélanger les échelles
    Étant donné deux lignes de deux blocs Q1_0 chacune
    Et des poids constants +0,5 puis -2 et -1 puis +0,25
    Quand je projette un vecteur de 256 uns
    Alors le résultat exact est [-192, -96]
    Et le décodage de la seconde ligne conserve ses deux échelles

  @implemented @bdd_q13_q1_invalid_payload
  Scénario: Refuser un bloc tronqué ou une échelle non finie
    Étant donné un nombre de colonnes invalide, une taille incorrecte ou une échelle infinie ou NaN
    Quand je valide une matrice Q1_0
    Alors la vue est refusée avant le calcul avec une erreur typée
    Et une ligne hors limites est également refusée sans écriture

  @implemented @bdd_q14_q1_half_edges
  Scénario: Préserver les échelles FP16 finies aux limites
    Étant donné les motifs FP16 des zéros signés, des sous-normaux et des valeurs extrêmes
    Quand je décode le premier poids positif du bloc
    Alors les bits F32 correspondent à la conversion IEEE 754 de référence

  @implemented @bdd_q15_panels
  Scénario: Projeter quatre lignes Q1_0 à la fois
    Étant donné les mêmes entrées et gains signés pour les deux noyaux
    Quand je projette les lignes complètes et le reste de zéro à trois lignes
    Alors chaque mot de sortie correspond au scalaire et les 256 masques respectent l'ordre des bits

  @implemented @bdd_q16_panel_arithmetic
  Scénario: Conserver l'ordre des produits et les refus typés
    Quand le panneau reçoit des valeurs extrêmes ou des tampons invalides
    Alors les produits F32 sont additionnés en F64 dans l'ordre des colonnes
    Et une entrée invalide est refusée avant écriture et un résultat non fini est signalé

  @implemented @bdd_q17_ternary_digits
  Scénario: Lire les chiffres en base 3 d'un bloc PTQ1_0
    Étant donné chacune des 243 suites de cinq poids parmi -1, 0 et +1, écrite dans un octet comme le format l'écrit
    Quand je décode un bloc de 28 octets qui contient cet octet à chacune de ses 26 places
    Alors chaque poids sort à sa colonne, seize colonnes entre deux chiffres d'un des 16 premiers octets, huit pour les 8 suivants, deux pour les 2 derniers
    Et les deux derniers octets donnent l'échelle FP16 du bloc
    Et les 13 octets que le format n'écrit jamais donnent aussi cinq poids permis

  @implemented @bdd_q18_ternary_rows
  Scénario: Multiplier une table ternaire par une rangée
    Étant donné une table PTQ1_0 de trois lignes et deux blocs, chacun avec son échelle, l'une d'elles négative
    Quand je la multiplie par une rangée de petits nombres entiers
    Alors chaque résultat est la somme exacte, et chaque ligne décodée a ses propres échelles
    Et une bande de lignes donne les mêmes mots que ces lignes dans la table entière
    Et une somme qui sort des 32 bits en cours de route puis y revient est un résultat comme un autre

  @implemented @bdd_q19_ternary_refused
  Scénario: Refuser une table ternaire ou un produit fautif
    Étant donné une largeur qui n'est pas un multiple de 128, une taille incorrecte ou une échelle infinie ou qui n'est pas un nombre
    Quand je valide la table
    Alors la vue est refusée avec une erreur typée
    Et une rangée, une sortie ou une table de sommes d'une longueur fautive est refusée avant toute écriture
    Et une valeur infinie ou qui n'est pas un nombre est refusée avant toute écriture, un résultat qui sort des 32 bits aussi est signalé

  @implemented @bdd_q20_ternary_sums
  Scénario: Le produit par table de sommes précalculées
    Étant donné la rangée et les tables tirées d'une graine fixe, de 1 à 300 lignes
    Quand je calcule le produit avec une table de 26 fois 256 sommes par bloc de colonnes
    Alors sur des nombres entiers chaque mot est celui du produit de référence
    Et sur des nombres quelconques l'écart reste sous un millionième de la somme des valeurs absolues
    Et avec une échelle nulle et des activations extrêmes, le chemin de référence prend la suite et donne zéro

  @implemented @bdd_q21_ternary_scale_edges
  Scénario: Garder les échelles binary16 finies aux limites
    Étant donné des blocs PTQ1_0 dont l'échelle est un zéro signé, une sous-normale, la plus petite normale ou la plus grande finie, dans les deux signes
    Quand je décode leurs poids
    Alors chaque poids non nul a les bits de la conversion IEEE de l'échelle, au signe près
    Et l'octet et l'échelle du fichier restent intacts

  @implemented @bdd_q22_ternary_same_verdict
  Scénario: Rendre le même verdict par les deux produits ternaires
    Étant donné des activations proches du plus grand nombre fini et des échelles non nulles
    Quand le produit ordonné et le produit par sommes précalculées calculent la même ligne
    Alors les deux rendent un résultat fini à la tolérance nommée, ou les deux signalent le même débordement
    Et aucun ne rend un infini comme résultat

  @implemented @bdd_q23_int8_groups
  Scénario: Ranger des activations en INT8 par groupes
    Étant donné un groupe nul, un groupe d'une seule valeur non nulle, un groupe de sous-normales, un groupe aux deux extrêmes et des valeurs à mi-chemin entre deux entiers
    Quand je les range en INT8
    Alors chaque entier et chaque échelle sont ceux du relevé Python
    Et une valeur à mi-chemin va vers l'entier pair, dans les deux signes
    Et aucun groupe fini ne donne une échelle infinie

  # La partie du cœur est tenue par q25 ; celle du noyau attend les noyaux de la carte.
  @planned @bdd_q24_round_to_16_bits
  Scénario: Arrondir vers 16 bits de la même façon partout
    Étant donné des valeurs normales, à mi-chemin, trop petites et trop grandes pour un nombre 16 bits normal
    Quand le cœur et le noyau de la carte les rangent en 16 bits, puis les relisent
    Alors les bits rangés et les valeurs relues sont ceux de la référence Python, des deux côtés
    Et une valeur trop petite est rangée à zéro, une valeur trop grande à la plus grande valeur finie

  @implemented @bdd_q25_sixteen_bits_in_core
  Scénario: Ranger un nombre du cache en 16 bits dans le cœur
    Étant donné des valeurs normales, à mi-chemin, trop petites et trop grandes pour un nombre 16 bits normal
    Quand le cœur les range en 16 bits, puis les relit
    Alors les bits rangés et les valeurs relues sont ceux de la référence Python
    Et une valeur trop petite est rangée à zéro, une valeur trop grande à la plus grande valeur finie

  @implemented @bdd_q26_dense_text_in_16_bits
  Scénario: Garder en 16 bits les clés et les valeurs d'un texte, modèle dense
    Étant donné le petit modèle dense et un cache en 16 bits
    Quand les tokens d'un texte traversent tous les blocs
    Alors les clés et les valeurs rangées, les états et les scores sont au bit ceux de la référence Python
    Et la place du texte n'y change rien
    Et le modèle continue le texte par les tokens de la référence

  @implemented @bdd_q27_hybrid_text_in_16_bits
  Scénario: Garder en 16 bits les clés et les valeurs d'un texte, modèles hybrides
    Étant donné un petit modèle hybride et un cache en 16 bits
    Quand les tokens d'un texte traversent tous les blocs
    Alors les états et les scores sont ceux de la référence Python, à la tolérance nommée
    Et chaque clé et chaque valeur rangée est le nombre 16 bits le plus proche
    Et le modèle continue le texte par les tokens de la référence

  @implemented @bdd_q28_infinite_number_refused
  Scénario: Refuser un nombre infini au lieu de le ranger
    Étant donné une clé, puis une valeur, qui contient un nombre infini
    Quand le token rejoint le cache, au format exact puis en 16 bits
    Alors il est refusé avec la même erreur, au lieu d'être rangé au plus grand nombre fini

  @implemented @bdd_q29_room_of_another_model_refused
  Scénario: Refuser une place qui n'a pas été comptée pour ce modèle
    Étant donné des lignes comptées pour un modèle, un contexte et un format
    Quand je prête une ligne trop courte ou trop longue, ou les lignes d'un autre modèle
    Alors elle est refusée
    Et le format exact, qui calcule dans sa propre ligne, n'y a pas de place

  @implemented @bdd_q30_levels_of_a_code
  Scénario: Nommer les niveaux d'un code à 4 et à 2 bits
    Étant donné les niveaux d'un code, pour des nombres qui suivent une loi normale
    Alors ce sont au bit ceux que la référence Python recalcule
    Et chaque limite est à mi-chemin de deux niveaux, chaque niveau au centre de sa part de la loi
    Et un nombre prend le signe et le niveau de sa part, à la limite celui du dessous

  @implemented @bdd_q31_page_closed
  Scénario: Fermer une page de clés ou de valeurs
    Étant donné 128 lignes d'une tête, une matrice et son inverse
    Quand je ferme la page dans un code à 4 bits, puis à 2 bits
    Alors la moyenne, les échelles et les codes rangés sont au bit ceux de la référence Python
    Et des lignes toutes égales sont rendues par leur seule moyenne
    Et une page qui n'a pas la bonne place, ou un mélange fait pour une autre tête, est refusée avant d'écrire

  @implemented @bdd_q32_closed_pages_read
  Scénario: Lire les pages fermées sans les décoder
    Étant donné les pages fermées d'un texte, une requête et une part pour chaque token
    Quand je demande une note par token, puis la somme des lignes pesées par leurs parts
    Alors les notes et la somme sont au bit celles de la référence Python
    Et à l'arrondi près celles de chaque ligne décodée à part
    Et les premiers tokens, gardés exacts ailleurs, n'y sont pas lus

  @implemented @bdd_q33_dense_text_in_pages
  Scénario: Garder un texte en pages de 4 ou de 2 bits, modèle dense
    Étant donné le petit modèle dense, et un mélange pour les clés et pour les valeurs de chaque tête
    Quand un texte de plus de 128 tokens traverse tous les blocs, en 4 bits puis en 2
    Alors les pages fermées, les états et les scores sont au bit ceux de la référence Python
    Et la place du texte n'y change rien
    Et un contexte qui finit avec une page se remplit jusqu'au bout, et la garde en 16 bits
    Et le modèle continue le texte par les tokens de la référence

  @implemented @bdd_q34_hybrid_text_in_pages
  Scénario: Garder un texte en pages de 4 ou de 2 bits, modèles hybrides
    Étant donné un petit modèle hybride, et un mélange pour les clés et pour les valeurs de chaque tête
    Quand un texte de plus de 128 tokens traverse tous les blocs, et qu'un autre ferme deux pages
    Alors les états sont ceux de la référence Python, à la tolérance nommée
    Et le modèle continue le texte par les tokens de la référence
    Et les deux formats sont plus de dix fois plus loin l'un de l'autre que cette tolérance

  @implemented @bdd_q35_page_that_cannot_be_coded
  Scénario: Refuser le token dont la page ne se code pas
    Étant donné un mélange qui sort une fois des nombres de 32 bits
    Quand le token qui remplit la page est calculé
    Alors il est refusé, et le modèle dense tient les tokens d'avant
    Et le même token, puis le reste du texte, donnent ce qu'ils auraient donné
    Et la session hybride est gâtée jusqu'à ce qu'elle reparte de zéro

  @implemented @bdd_q36_mixes_of_another_model_refused
  Scénario: Refuser des mélanges qui ne sont pas ceux du modèle
    Étant donné un format en pages, et les mélanges d'un modèle
    Quand il en manque un, ou qu'un mélange est fait pour une tête d'une autre taille
    Alors la place est refusée
    Et un format en pages ne se prend pas sans mélange, ni un autre format avec
    Et un format dont le mélange n'a pas de fichier se prend sans mélange, jamais avec

  # « h4 » et « h2 » : les mêmes pages, chaque tête mélangée sans fichier par des signes puis la
  # matrice de Walsh-Hadamard. h4 est jugé sur un texte au 9B ; h2 ne l'est pas.
  @implemented @bdd_q37_mix_without_a_file
  Scénario: Mélanger une tête sans fichier
    Étant donné une tête de 128 puis de 256 nombres
    Quand je la mélange sans fichier, puis la ramène
    Alors le mélange est au bit celui de la référence Python, le même pour une requête
    Et le retour rend la ligne de départ, à l'arrondi près
    Et une tête qui n'est pas une puissance de 2, ou de plus de 256 nombres, est refusée
    Et le plan mémoire la refuse avec sa raison, quand 16 bits la prennent
