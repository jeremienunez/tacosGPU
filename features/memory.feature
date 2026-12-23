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
