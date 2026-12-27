# language: fr
Fonctionnalité: Génération déterministe en mémoire bornée

  @implemented @bdd_s01
  Scénario: Deux sessions partageant le même modèle
    Étant donné un modèle chargé et deux historiques
    Quand je les fais générer en alternance
    Alors les poids ne sont chargés qu'une fois
    Et aucun token ni état d'une session ne contamine l'autre
    Et dans les deux ordres, les cinq scores de chaque décision égalent mot pour mot le calcul Python
    Et les clés et valeurs des deux blocs égalent celles des historiques rejoués séparément
    Et pour 4, 0, 2 la suite est 0, 4, 4 puis la limite, pour 1 la suite est 2, 3 puis la fin

  @implemented @bdd_s09_first_maximum
  Scénario: Choisir le premier maximum parmi des scores finis
    Étant donné les scores dans l'ordre des identifiants
    Quand je demande le token de score maximal
    Alors le plus petit identifiant gagne une égalité, y compris entre les zéros signés
    Et une différence d'un pas de représentation suffit pour départager deux scores
    Et une rangée vide, un NaN ou un infini, même après le maximum, sont refusés

  @implemented @bdd_s10_stops_and_refusals
  Scénario: Arrêter ou reprendre sans ajouter un token en trop
    Étant donné le petit modèle et un cache borné
    Quand un identifiant ou une dimension de départ est invalide
    Alors aucune rangée ne change, y compris pour le dernier identifiant du texte
    Et à la génération une mauvaise longueur peut être corrigée sans perdre de token
    Et la limite prime sur la fin qui prime sur le contexte plein
    Et une erreur arithmétique reste terminale et conserve les entrées visibles du cache

  @implemented @bdd_s11_greedy_allocation
  Scénario: Générer sans allocation dans le cœur
    Étant donné les rangées prêtées et un compteur qui détecte un vecteur
    Quand le moteur lit le token 1 puis produit 2 et 3 et détecte la fin deux fois
    Alors le compteur ne voit aucune demande de mémoire pendant ces opérations

  @implemented @bdd_s12_pinned_generation
  Scénario: Générer automatiquement avec le fichier Bonsai 1.7B figé
    Étant donné les poids et le vocabulaire lus une fois et les sorties de référence de llama.cpp
    Quand le moteur poursuit la suite des nombres pairs et répond à la conversation avec système
    Alors la suite « 12, 14, » précédée d'une espace s'arrête après huit tokens
    Et « Blue » est suivi de la fin de séquence quand le cache est plein
    Et chaque suite d'identifiants est celle du relevé et le marqueur de fin reste hors du cache
