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

  @implemented @bdd_s13_full_logits
  Scénario: Comparer tous les scores des deux suites de S12 à un calcul scalaire indépendant
    Étant donné le modèle Bonsai figé et les identifiants des deux textes et de leurs suites
    Quand les deux calculs lisent les mêmes identifiants aux mêmes positions
    Alors les 151669 scores de chacune des 57 positions sont finis et dans les tolérances mesurées
    Et le premier choix concorde hors quasi-égalité et pour chacune des dix décisions de S12
    Et les écarts avec les scores enregistrés de llama.cpp sont mesurés séparément

  @implemented @bdd_s14_score_errors
  Scénario: Détecter une dérive même loin du meilleur score
    Étant donné deux rangées de scores et les tolérances du calcul scalaire
    Quand je compare ces rangées
    Alors une longueur incorrecte, un score non fini ou une seule erreur excessive est refusé
    Et une quasi-égalité reste distinguée d'un changement de premier choix net

  # Sur une carte : comme le processeur, à chaque contexte

  @implemented @bdd_w57_same_as_witness @navigateur
  Scénario: Rendre les tokens relevés avec le runtime CUDA
    Étant donné chaque requête du corpus de contrôle et les tokens relevés avec le runtime CUDA
    Quand le worker Rust génère
    Alors les tokens sont ceux du relevé, et chaque écart est nommé avec sa marge
    Et une marge sous 0,05 est une quasi-égalité, et une marge sous 0,1222 est admise par une borne mesurée après les écarts
    Et les scores ne sont pas comparés ici

  @implemented @bdd_w58_small_models_states @navigateur
  Scénario: Comparer le GPU au CPU, état par état
    Étant donné les petits modèles et la même règle d'activation des deux côtés
    Quand leurs textes traversent tous les blocs
    Alors après chaque bloc et chaque token, chaque état du GPU est celui du CPU à la tolérance nommée
    Et l'essai nomme le premier bloc et le premier noyau hors tolérance

  @implemented @bdd_w59_same_scores_any_context @navigateur
  Scénario: Donner les mêmes scores à chaque contexte sur le GPU
    Étant donné une requête qui tient dans le plus petit contexte proposé
    Quand je la génère avec chaque contexte proposé que le GPU accorde
    Alors les scores sont identiques au bit d'un contexte à l'autre

  @implemented @bdd_w60_long_requests @navigateur
  Scénario: Dépasser l'ancien contexte sans rien casser
    Étant donné des requêtes qui finissent juste avant, juste après et loin après le contexte que les anciens noyaux tenaient
    Et une requête qui remplit exactement le contexte choisi
    Quand je les génère
    Alors chaque suite est celle de la référence CUDA, ou son premier écart est classé
    Et aucune écriture ne dépasse la dernière position

  @implemented @bdd_w66_dense_web_unchanged @navigateur
  Scénario: Garder le chemin WebGPU du 1.7B
    Étant donné les relevés du 1.7B dans le navigateur avant ce run
    Quand je rejoue ses requêtes, ses refus et ses replis
    Alors les identifiants, les raisons, la mémoire du contexte entier et le nombre d'appels GPU sont ceux du relevé

  @implemented @bdd_w109_kv_grows_same_scores @navigateur
  Scénario: Agrandir le KV sans changer le calcul
    Étant donné un texte plus long que la place de départ du KV
    Quand je le génère avec un KV agrandi en route, puis avec toute sa place dès le départ
    Alors les scores et les tokens sont identiques au bit
    Et la mémoire prise sur la carte suit le texte

  @implemented @bdd_w98_dense_kernels_context @navigateur
  Scénario: Garder les sorties WebGPU du 1.7B et ouvrir son contexte
    Étant donné les noyaux du 1.7B, qui reçoivent leurs dimensions du plan
    Quand je génère au contexte que ses anciens noyaux tenaient, puis au contexte que son fichier déclare
    Alors au premier les sorties sont celles d'avant
    Et au second les tokens sont ceux du chemin CPU, ou l'écart est classé par sa marge

  @implemented @bdd_w61_ties @navigateur
  Scénario: Départager les égalités comme le CPU
    Étant donné des scores égaux dans un même groupe, dans deux groupes et aux deux bouts du vocabulaire, et des zéros de signes contraires
    Quand le GPU choisit le token
    Alors il rend le plus petit identifiant, comme le CPU
    Et des scores tous négatifs donnent bien le plus grand d'entre eux

  @implemented @bdd_w62_nonfinite @navigateur
  Scénario: Ne jamais choisir parmi des scores non finis
    Étant donné un NaN ou un infini placé dans un score, puis dans un état récurrent
    Quand le GPU calcule le token suivant
    Alors la génération s'arrête avec une erreur
    Et aucun token n'est remis à partir de ces valeurs
