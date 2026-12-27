# language: fr
Fonctionnalité: Génération locale au terminal avec le modèle Bonsai figé

  @implemented @bdd_l01_arguments
  Scénario: Refuser une commande ou une entrée invalide avant toute génération
    Étant donné une commande de génération locale
    Quand je lance le programme avec une commande incorrecte ou une entrée invalide
    Alors une option inconnue, répétée, manquante ou un entier hors limites donne le code 2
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
