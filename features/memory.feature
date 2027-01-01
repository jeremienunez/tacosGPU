# language: fr
Fonctionnalité: Admission mémoire avant chargement

  @implemented @bdd_m01_exact_budget
  Scénario: Un plan tient exactement dans le budget
    Étant donné 800 octets répartis sur poids, scales, tokenizer, scratch, logits, KV, état, staging et marge
    Quand je présente un budget de 800 octets
    Alors le plan est admis pour 800 octets

  @implemented @bdd_m02_budget_rejected
  Scénario: Un octet de moins que le budget requis
    Étant donné un plan exigeant 500 octets
    Quand je présente un budget de 499 octets
    Alors je reçois InsufficientMemory avec required=500 et budget=499
    Et aucune allocation du modèle n'est déclenchée par le plan

  @implemented @bdd_m03_size_overflow
  Scénario: Le total dépasse le type entier
    Étant donné usize::MAX octets de poids et un octet de marge
    Quand je calcule puis admets le plan
    Alors je reçois SizeOverflow dans les deux cas

  # Les scénarios suivants comptent ce que le fichier du modèle fixe. La part
  # de travail du moteur (scratch, staging, marge) n'est pas dans le fichier.

  @implemented @bdd_m04_model_bytes
  Scénario: Compter les octets d'un modèle depuis son seul répertoire
    Étant donné le répertoire d'un petit modèle Qwen3 dense, sans aucun poids
    Quand je compte les octets pour un contexte de 512
    Alors je lis les dimensions du modèle
    Et chaque poste est exact à l'octet près : poids, scales, tokenizer, logits et cache KV
    Et le cache KV en 16 bits pèse la moitié, les autres postes ne changent pas

  @implemented @bdd_m05_model_refused
  Scénario: Un répertoire incomplet ou incohérent ne donne aucun chiffre
    Étant donné le même répertoire, altéré à un seul endroit
    Quand je compte les octets
    Alors je reçois un refus typé qui nomme la clé ou le tenseur, et aucun chiffre
    Et une projection K ou V hors des blocs déclarés est refusée même après un saut d'indice

  @implemented @bdd_m06_context_bounds
  Scénario: Le contexte demandé est borné et les comptes ne débordent pas
    Étant donné un modèle entraîné pour 4096 tokens de contexte
    Quand je demande un contexte nul ou plus long
    Alors je reçois ContextOutOfRange avec le contexte demandé et le contexte appris
    Et les bornes elles-mêmes sont acceptées
    Et un compte qui dépasse l'entier de la machine donne SizeOverflow, jamais un chiffre faux

  @implemented @bdd_m07_model_plan_admission
  Scénario: Le plan tiré du fichier est admis ou refusé face à un budget
    Étant donné les octets comptés pour un contexte de 512
    Quand j'ajoute explicitement la part de travail du moteur
    Alors le plan reprend chaque poste et l'état récurrent vaut zéro
    Et il est admis pour un budget égal à son total, refusé pour un octet de moins
    Et sous ce même budget le contexte 2048 est refusé avec son total

  @implemented @bdd_m08_pinned_model_bytes
  Scénario: Les octets du vrai modèle figé
    Étant donné le répertoire du GGUF Bonsai 1.7B figé, sans ses poids
    Et la lecture s'arrête exactement au début du premier tenseur
    Quand je compte les octets pour les contextes 512, 2048 et le contexte appris
    Alors les lignes sont celles que le script Python tire du manifeste de référence
    Et un fichier de référence modifié est refusé en nommant la ligne en cause
    Et le plan du contexte 512 est admis à son total, celui de 2048 refusé sous ce budget

  @implemented @bdd_m09_arena
  Scénario: Une arène de session contient quatre zones disjointes
    Étant donné les dimensions du petit modèle et un contexte valide
    Quand je découpe le cache KV, l'état, le travail et les logits
    Alors chaque longueur est exacte et les sentinelles sont intactes
    Et une arène trop courte ou un contexte invalide est refusé

  @implemented @bdd_m10_cancel
  Scénario: Annuler et recommencer sans réutiliser les tokens précédents
    Étant donné un préremplissage ou un décodage en cours
    Quand je demande l'arrêt avant le token suivant
    Alors le moteur signale Cancelled sans calculer ce token
    Et le même stockage accepte un nouveau prompt avec les résultats de référence

  @implemented @bdd_m11_admission
  Scénario: Refuser le chargement avant les poids
    Étant donné le répertoire du modèle Bonsai figé et les contextes 512 et 2048
    Quand je calcule le budget de la commande, buffers des auxiliaires compris
    Alors le budget exact passe et un octet de moins est refusé avant les tenseurs
    Et le contrôle de l'empreinte complète reste obligatoire après admission

  @implemented @bdd_m12_session_allocations
  Scénario: Libérer les ressources au fil de dix sessions
    Étant donné le modèle Bonsai chargé et les contextes 512 et 2048
    Quand je lance dix sessions scalaires successives à chaque taille, en 32 bits puis en 16
    Alors la place de chaque rangée est demandée, puis prise une fois et libérée, sans allocation par token
    Et chaque requête prend la place qu'elle annonce
    Et un arrêt pendant le prompt ou le décodage rejoint les auxiliaires avant la reprise

  @implemented @bdd_m13_hybrid_ledger
  Scénario: Compter les octets d'un modèle hybride
    Étant donné le répertoire de chaque fichier hybride figé et chaque contexte proposé
    Quand je calcule le plan mémoire
    Alors chaque poste est celui de la référence Python
    Et le cache d'attention ne compte que les blocs d'attention et suit le contexte
    Et la mémoire de convolution et la mémoire récurrente ne dépendent pas du contexte
    Et le total exact est admis, un octet de moins est refusé avant la lecture des poids
    Et en 16 bits le cache en prend la moitié, et un token une clé et une valeur de plus pour les calculer

  # Revue de la PR #72 : le 1.7B était ouvert et son répertoire lu avant de regarder le budget, puis relu pour le plan.
  @implemented @bdd_m14_budget_before_opening
  Scénario: Refuser un budget trop petit sans ouvrir le fichier
    Étant donné un fichier admis et un budget plus petit que ce fichier et son octet de sonde
    Quand je demande le plan mémoire
    Alors la demande est refusée avec le minimum exigé
    Et le fichier n'a jamais été ouvert

  @implemented @bdd_m15_directory_read_once
  Scénario: Lire le répertoire du fichier une seule fois
    Étant donné un fichier admis et un budget qui tient son plan
    Quand je demande le plan mémoire
    Alors le répertoire du fichier est lu une seule fois

  @implemented @bdd_m16_pages_as_written
  Scénario: Prendre la mémoire du contexte à mesure du texte
    Étant donné un petit modèle dont le fichier déclare un contexte très long
    Quand je génère quelques tokens sans donner de contexte
    Alors la session a la place de tout le contexte déclaré
    Et la mémoire prise à la machine suit le texte, pas la longueur déclarée

  @implemented @bdd_m18_kv_sizes
  Scénario: Compter le cache de chaque fichier figé dans chaque format
    Étant donné chaque fichier figé et tout le contexte qu'il déclare
    Quand je compte ses clés et ses valeurs dans chaque format
    Alors chaque nombre d'octets est celui que la règle du format donne
    Et fermer une page emprunte trois lignes d'une tête, quel que soit le contexte
