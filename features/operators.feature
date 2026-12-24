# language: fr
Fonctionnalité: Opérateurs du chemin de référence sur une ligne de valeurs
  Les résultats attendus viennent d'un oracle Python qui ne partage aucun code
  avec le moteur. Ils sont écrits en mots de 32 bits : le même calcul doit
  donner les mêmes mots sur toutes les machines.

  @implemented @bdd_o01_square_root
  Scénario: Racine carrée sans la bibliothèque standard
    Étant donné les 38 valeurs de l'oracle et son balayage de 261 152 mots
    Quand je calcule leur racine carrée
    Alors chaque mot est celui de l'oracle
    Et c'est aussi le mot que donne la racine du processeur sur 1 049 091 nombres
    Et un nombre négatif donne NaN

  @implemented @bdd_o02_exponential
  Scénario: Exponentielle sans la bibliothèque standard
    Étant donné les 59 valeurs de l'oracle et ses deux balayages de 272 875 mots
    Quand je calcule leur exponentielle
    Alors chaque mot est celui de l'oracle
    Et l'exponentielle de zéro vaut exactement 1
    Et le résultat est l'infini ou zéro au-delà des deux extrémités

  @implemented @bdd_o03_rms_norm
  Scénario: Normalisation RMS ligne par ligne
    Étant donné un gain, un epsilon et une ou plusieurs lignes de valeurs
    Quand je normalise les valeurs sur place
    Alors chaque mot des 15 cas est celui de l'oracle
    Et parmi eux des lignes de 2048 valeurs et 16 lignes de 128
    Et les carrés, puis leur moyenne, sont arrondis sur 32 bits
    Et un produit intermédiaire sous le plus petit nombre normal perd ses chiffres : la plus petite valeur, le plus grand gain et un epsilon de 4 donnent 0, à 16 777 215 pas du résultat exact

  @implemented @bdd_o04_swiglu
  Scénario: Activation à porte du réseau feed-forward
    Étant donné une ligne de portes et une ligne de valeurs de même longueur
    Quand je calcule porte / (1 + exp(-porte)) × valeur sur place
    Alors chaque mot des 6 cas est celui de l'oracle
    Et une porte à -88,73 ou en dessous donne zéro
    Et un quotient intermédiaire sous le plus petit nombre normal perd ses chiffres : la plus petite porte et la plus grande valeur donnent 0, à 16 777 215 pas du résultat exact

  @implemented @bdd_o05_softmax
  Scénario: Softmax d'une ligne de scores
    Étant donné une ligne de scores finis
    Quand je la transforme en probabilités sur place
    Alors chaque mot des 10 cas est celui de l'oracle
    Et chaque probabilité est entre 0 et 1
    Et leur somme vaut 1 à 2^-22 près

  @implemented @bdd_o06_residual_add
  Scénario: Addition résiduelle
    Étant donné un état et une mise à jour de même longueur
    Quand j'ajoute la mise à jour à l'état sur place
    Alors chaque mot des 6 cas est celui de l'oracle

  @implemented @bdd_o07_operator_refusals
  Scénario: Les entrées invalides sont refusées sans rien écrire
    Étant donné des longueurs incohérentes, un epsilon ou un gain invalide, ou une valeur infinie ou NaN
    Quand j'appelle un opérateur
    Alors je reçois InvalidLength, InvalidEpsilon, InvalidScale ou NonFiniteInput, cherchés dans cet ordre
    Et les valeurs sont restées telles qu'elles étaient
    Et un NaN dans une deuxième ligne est refusé sans que la première, valide, soit écrite
    Et un résultat qui sort des nombres 32 bits donne NonFiniteOutput
