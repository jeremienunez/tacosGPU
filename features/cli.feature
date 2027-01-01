# language: fr
Fonctionnalité: Génération locale au terminal avec le modèle Bonsai figé

  @implemented @bdd_l01_arguments
  Scénario: Refuser une commande ou une entrée invalide avant toute génération
    Étant donné une commande de génération locale
    Quand je lance le programme avec une commande incorrecte ou une entrée invalide
    Alors une option inconnue ou répétée, un modèle qui n'est pas nommé ou un entier hors limites donne le code 2
    Et un modèle absent ou tronqué ou un texte vide, trop long ou non UTF-8 donne le code 1
    Et dans chaque cas la sortie standard reste vide et le diagnostic ne reproduit pas le texte

  @implemented @bdd_l02_stream
  Scénario: Transmettre le texte au fil des tokens
    Étant donné un caractère réparti sur plusieurs tokens et un dernier caractère inachevé
    Quand le programme reçoit les octets de chaque token
    Alors il écrit chaque fragment complet et vide le tampon avant de demander le token suivant
    Et il termine le texte une seule fois selon les règles de TextOut
    Et si l'écriture ou le vidage échoue il cesse de générer sans annoncer un arrêt normal

  @implemented @bdd_l03_plain
  Scénario: Continuer le texte brut de référence
    Étant donné le texte de « even-numbers » sur l'entrée standard sans saut de ligne ajouté
    Quand je demande au plus 8 tokens avec un contexte de 34
    Alors les 15 identifiants d'entrée et les 8 identifiants émis correspondent au relevé de S12
    Et la sortie standard contient exactement " 12, 14," avec une espace initiale et sans saut de ligne
    Et le programme annonce Limit sur la sortie d'erreur et termine avec le code 0

  @implemented @bdd_l04_chat
  Scénario: Terminer une conversation à la limite du cache
    Étant donné les deux messages distincts de « chat-with-system »
    Quand je demande au plus 128 tokens en mode conversation avec un contexte de 34
    Alors le gabarit produit les 33 identifiants d'entrée du relevé de S12
    Et le seul identifiant émis est 10331 et la sortie standard contient exactement « Blue »
    Et le programme annonce Eos sur la sortie d'erreur sans émettre 151645 et termine avec le code 0

  @implemented @bdd_l05_context
  Scénario: Distinguer une entrée trop longue, un cache plein et une limite nulle
    Étant donné le texte « even-numbers » de 15 tokens
    Quand je lance le programme avec des contextes de 14 puis de 15 tokens
    Alors avec un contexte de 14 et un quota de 1 il refuse le texte entier avec le code 1
    Et avec un contexte de 15 et un quota de 1 il termine normalement par ContextFull
    Et avec le même contexte et un quota nul il termine normalement par Limit
    Et la sortie standard reste vide dans les trois cas

  @implemented @bdd_l06_threads
  Scénario: Borner les threads de la commande CPU
    Quand je sélectionne entre un et quatre threads, appelant inclus
    Alors la commande accepte chaque valeur avant la lecture du modèle
    Et une valeur absente, invalide ou répétée est refusée avant la lecture du modèle

  @implemented @bdd_l07_hybrid_admission
  Scénario: N'admettre que les fichiers hybrides figés
    Étant donné un fichier d'une taille connue dont un octet diffère, au début, au milieu ou à la fin
    Et un fichier de la bonne famille, absent de la liste
    Quand je demande une génération
    Alors chacun est refusé avant le premier token, avec la raison
    Et la liste des modèles admis donne chaque fichier figé une seule fois

  @implemented @bdd_l08_large_directory
  Scénario: Ouvrir le plus grand répertoire admis
    Étant donné le répertoire de chaque fichier hybride figé
    Quand le programme prépare l'index de lecture
    Alors il lui donne la longueur que le lecteur demande
    Et aucun fichier admis n'est refusé pour un index trop court

  @implemented @bdd_l09_context_choice
  Scénario: Choisir le contexte d'un modèle hybride
    Étant donné chaque contexte proposé
    Quand je le demande pour un fichier hybride
    Alors il est accepté si le budget le permet, le plus grand compris
    Et un contexte nul ou plus long que la borne est refusé avant tout calcul
    Et le 1.7B garde ses messages et ses codes de sortie, et prend sa borne dans son fichier

  @implemented @bdd_l10_threads_same_words
  Scénario: Garder les mêmes mots à chaque nombre de threads
    Étant donné un petit modèle hybride et chaque nombre de threads proposé
    Quand je génère le même texte
    Alors les scores et les tokens sont identiques au bit à ceux d'un seul thread

  @implemented @bdd_l11_settings_trace
  Scénario: Écrire les réglages utilisés
    Étant donné une génération avec des réglages donnés et d'autres par défaut
    Quand je demande la trace
    Alors le diagnostic donne chaque réglage, sa valeur et son origine
    Et la sortie standard ne contient que le texte généré, à l'octet

  @implemented @bdd_l12_end_setting
  Scénario: Choisir l'arrêt sur la fin de texte
    Étant donné un petit modèle qui choisit la fin de texte avant le quota
    Quand je désactive l'arrêt sur la fin de texte
    Alors la génération continue jusqu'au quota ou au contexte plein, et le token de fin est compté
    Et sans ce réglage elle s'arrête comme avant

  @implemented @bdd_l13_token_input
  Scénario: Donner le prompt en identifiants
    Étant donné les identifiants d'un texte
    Quand je les donne à la place du texte
    Alors la sortie est celle du texte
    Et une liste vide, un identifiant hors du vocabulaire, mal écrit ou trop grand est refusé avant tout calcul

  @implemented @bdd_l14_chat_closed
  Scénario: Fermer le mode conversation tant qu'il n'est pas prouvé
    Étant donné un fichier hybride dont le gabarit n'est pas reconnu
    Quand je demande le mode conversation
    Alors la demande est refusée avec la raison, avant la lecture des poids
    Et le texte brut reste disponible

  @implemented @bdd_l15_dense_unchanged
  Scénario: Rendre au 1.7B ses sorties d'avant
    Étant donné les sorties relevées avant ce run pour chaque option du 1.7B
    Quand je rejoue les mêmes commandes
    Alors la sortie standard, le diagnostic et le code de sortie sont identiques à l'octet
    Et chaque option d'avant existe encore sous le même nom

  # Revue de la PR #68 : le plan lisait le début du fichier, des tenseurs compris, avant de regarder le budget.
  @implemented @bdd_l16_plan_reads_directory
  Scénario: Compter le plan d'un fichier hybride sans lire un tenseur
    Étant donné un fichier hybride admis, dont la liste donne la longueur du répertoire
    Quand je demande le plan mémoire
    Alors le programme lit le répertoire jusqu'à son dernier octet, et aucun octet d'un tenseur
    Et un budget plus petit que le fichier et sa sentinelle est refusé avant toute lecture du fichier, avec cette borne
    Et un répertoire qui ne finit pas où la liste le dit est refusé, sans autre lecture

  # Revue de la PR #68 : le plan acceptait un groupe que la génération refusait après avoir lu les poids et l'entrée.
  @implemented @bdd_l17_activation_group_fits
  Scénario: Refuser un groupe d'activation que le modèle ne prend pas
    Étant donné un fichier hybride et un groupe de la règle int8 qui ne divise pas ses largeurs
    Quand je demande le plan mémoire, ou une génération
    Alors la demande échoue avec la raison, dès les réglages résolus
    Et ni les poids ni l'entrée standard ne sont lus
    Et un groupe qui divise chaque largeur est pris par le plan comme par la génération

  @implemented @bdd_l18_dense_same_output
  Scénario: Rendre les mêmes sorties du 1.7B à réglages égaux
    Étant donné les commandes du 1.7B relevées avant ce nœud
    Quand je les rejoue
    Alors les sorties et les codes sont les mêmes, octet pour octet
    Et le refus de la borne du contexte cite la valeur du fichier
    Et un contexte ou un quota qui n'est pas donné n'est plus refusé : le fichier répond

  # Preuve attendue sur un chemin GPU : un contexte aussi long ne se calcule pas sur le
  # processeur seul. La référence de llama.cpp est dans fixtures/bonsai-1.7b/long_reference.tsv.
  @implemented @bdd_l19_dense_long_context
  Scénario: Générer avec le 1.7B au-delà de l'ancienne borne
    Étant donné un prompt plus long que l'ancienne borne du contexte
    Quand je génère avec un contexte qui le contient
    Alors les tokens sont ceux de llama.cpp sur le même fichier, ou l'écart est classé par sa marge
    Et le relevé mémoire compte ce contexte avant toute allocation

  @implemented @bdd_l20_thinking_refused
  Scénario: Refuser la réflexion à un modèle qui ne l'a pas
    Étant donné un modèle dont le gabarit n'a pas ce mode
    Quand je le demande
    Alors la demande est refusée par le nom du réglage, avant la lecture des poids
    Et la conversation sans réflexion reste ouverte
