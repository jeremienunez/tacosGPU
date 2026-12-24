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
    Étant donné les 50 valeurs de l'oracle et ses deux balayages de 272 875 mots
    Quand je calcule leur exponentielle
    Alors chaque mot est celui de l'oracle
    Et l'exponentielle de zéro vaut exactement 1
    Et le résultat est l'infini ou zéro au-delà des deux extrémités
