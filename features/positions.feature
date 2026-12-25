# language: fr
Fonctionnalité: Lecture des embeddings et positions rotatives
  Les résultats attendus viennent d'un oracle Python qui ne partage aucun code
  avec le moteur. Ils sont écrits en mots de 32 bits : le même calcul doit
  donner les mêmes mots sur toutes les machines.

  @implemented @bdd_p01_logarithm
  Scénario: Logarithme sans la bibliothèque standard
    Étant donné les 47 valeurs de l'oracle et son balayage de 130 584 mots
    Quand je calcule leur logarithme
    Alors chaque mot est celui de l'oracle
    Et le logarithme de 1 vaut exactement zéro
    Et zéro donne moins l'infini, un nombre négatif donne NaN

  @implemented @bdd_p02_sine_cosine
  Scénario: Sinus et cosinus sans la bibliothèque standard
    Étant donné les 77 angles de l'oracle et ses trois balayages de 116 558 mots
    Quand je calcule leur sinus et leur cosinus
    Alors chaque mot est celui de l'oracle
    Et chaque résultat des balayages est entre -1 et 1
    Et parmi les angles figurent les huit nombres 32 bits les plus proches d'un nombre entier de quarts de tour
    Et le cosinus du plus proche vaut -1,6e-9 et son sinus 1
    Et le sinus de zéro est ce même zéro, son cosinus vaut exactement 1
    Et un infini donne NaN

  @implemented @bdd_p03_position_tables
  Scénario: Table des cosinus et des sinus d'une position
    Étant donné un plan (taille de tête, base de fréquence, extension ou non) et une position
    Quand j'écris la table de cette position
    Alors chaque mot des 38 tables est celui de l'oracle
    Et à la position 0 chaque paire vaut l'amplitude et un zéro positif ; sans extension l'amplitude vaut 1
    Et une ligne qui n'a pas la longueur d'une tête est refusée sans être modifiée
    Et une position est d'abord arrondie à un nombre 32 bits : la table de la position 16 777 217 est celle de la position 16 777 216
    Et pour une base à un mot au-dessus de 1 et une tête de 8, le pas entre paires vaut exactement 1 : toutes les paires ont l'angle de la position

  @implemented @bdd_p04_pinned_model_table
  Scénario: Table du modèle épinglé, avec son extension YaRN
    Étant donné le plan du modèle épinglé : têtes de 128, base 1 000 000, extension par 4 depuis un contexte de 8192
    Quand j'écris ses tables
    Alors les 6 paires écrites par l'oracle à 2 positions sont retrouvées mot pour mot
    Et l'amplitude vaut 1,1386294
    Et les paires 0 à 17 gardent leur vitesse : ce sont celles du plan sans extension, multipliées par l'amplitude
    Et les paires 34 à 63 tournent quatre fois moins vite : à la position 4 p, ce sont celles du plan sans extension à la position p, multipliées par l'amplitude
    Et entre les deux, les paires 18 à 33 ne sont ni les unes ni les autres

  @implemented @bdd_p05_rotation
  Scénario: Rotation des requêtes et des clés
    Étant donné la table d'une position et des lignes d'une tête chacune
    Quand je fais tourner les valeurs sur place
    Alors chaque mot des 16 cas est celui de l'oracle
    Et parmi eux les 16 têtes de 128 valeurs des requêtes du modèle épinglé et les 8 de ses clés
    Et la table 1, 0 rend les valeurs telles quelles, sauf qu'un zéro négatif peut revenir positif
    Et la table 0, 1 fait un quart de tour : 3 et -4 deviennent 4 et 3

  @implemented @bdd_p06_embedding_lookup
  Scénario: Lecture des lignes d'embedding
    Étant donné une table 1 bit et une liste de jetons
    Quand je lis leurs lignes
    Alors chaque mot des 4 cas est celui de l'oracle
    Et chaque ligne est celle que la table décode pour ce jeton, y compris pour un jeton répété

  @implemented @bdd_p07_refusals
  Scénario: Refus des plans, des tables, des valeurs et des jetons invalides
    Étant donné un plan, une table, des valeurs ou des jetons invalides
    Quand je demande un plan, une rotation ou une lecture
    Alors un plan est refusé pour une tête nulle ou impaire (InvalidShape), puis une base qui n'est pas un nombre supérieur à 1 (InvalidFrequency), puis un facteur qui n'est pas un nombre d'au moins 1, ou qui est l'un des trois plus grands nombres 32 bits (InvalidScale), puis un contexte d'entraînement nul (InvalidShape)
    Et le plus grand facteur accepté donne des tables de nombres finis
    Et une rotation est refusée pour des longueurs incohérentes (InvalidLength), puis une table non finie (InvalidScale), puis une valeur non finie (NonFiniteInput), sans rien écrire
    Et l'entrée ou la valeur fautive est placée après des valeurs valides, dans la dernière paire ou la deuxième ligne
    Et un résultat qui sort des nombres 32 bits donne NonFiniteOutput, que ce soit le premier d'une paire seul ou le second seul, y compris dans la dernière paire de la deuxième ligne
    Et une lecture est refusée sans rien écrire pour aucun jeton ou une sortie de mauvaise longueur (InvalidLength), puis pour un jeton hors de la table (RowOutOfRange), même placé après des jetons valides
