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
