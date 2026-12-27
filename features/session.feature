# language: fr
Fonctionnalité: Les tokens d'un texte à travers tous les blocs
  Un cache garde, pour chaque bloc, la clé et la valeur de chaque token d'un
  texte. Il est coupé dans une rangée que l'appelant prête, et la longueur de
  cette rangée dit combien de tokens il peut tenir. Un seul appel fait avancer
  un token : son état part de la table des tokens, traverse chaque bloc en
  voyant les tokens du cache, et le cache compte un token de plus. Un cache
  plein le dit ; rien ne glisse et rien n'est jeté. Les valeurs attendues du
  petit modèle viennent d'un script Python qui ne partage aucun code avec le
  moteur ; celles du modèle figé viennent d'un autre moteur.

  @implemented @bdd_s02_text_through_blocks
  Scénario: Deux textes traversent les deux blocs du petit modèle
    Étant donné le petit modèle et les deux textes du relevé, chacun avec un cache coupé pour ses tokens
    Quand chaque token avance, l'un après l'autre
    Alors après chaque token, son état après le dernier bloc, puis sa clé et sa valeur dans chaque bloc, ont l'empreinte relevée par le script Python, et ses cinq scores sont ceux du relevé, mot pour mot
    Et le cache compte un token de plus après chaque token
    Et les clés et les valeurs des tokens déjà gardés restent mot pour mot ce qu'elles étaient
    Et à chaque token, la rangée de travail des tokens gardés et d'un de plus suffit, sans attendre celle du contexte
    Et les mêmes mots sortent quand la rangée du cache, l'état et la rangée de travail ne contenaient aucun nombre, et quand la rangée du cache venait de servir à l'autre texte
    Et une rangée de travail plus longue est acceptée, sa fin intacte
    Et un token qui revient dans un texte garde la même valeur dans le premier bloc, avec une autre clé, et une autre valeur dans le second

  @implemented @bdd_s03_cache_row
  Scénario: La longueur de la rangée d'un cache
    Étant donné la configuration du petit modèle et celle du modèle figé
    Quand je demande la longueur de la rangée d'un cache pour un contexte
    Alors le petit modèle en demande 512 valeurs par token, comme le script Python
    Et le modèle figé en demande 57 344 par token, soit 29 360 128 au contexte 512 : quatre fois ce compte donne les 117 440 512 octets du plan mémoire
    Et au contexte 512, les autres rangées d'un texte du modèle figé font 8 192 octets pour l'état, 93 184 pour la rangée de travail et 606 676 pour les scores
    Et à chaque contexte essayé, face à une arithmétique exacte : quatre fois le compte est le chiffre du plan mémoire en valeurs de 32 bits tant qu'une rangée peut tenir ces octets ; au-delà le compte est refusé, même là où le plan sait encore compter les octets
    Et une rangée tient au plus la moitié de ce que la machine adresse : là où un compte fait 32 bits, 2 147 483 647 octets, et le modèle figé est pris jusqu'au contexte 9 362 et refusé à partir de 9 363, soit 9 362 contextes pris sur ses 32 768 ; sur 64 bits, tous sont pris
    Et un contexte de zéro ou plus long que le contexte d'entraînement est refusé, avec le contexte demandé
    Et une rangée de cette longueur donne un cache vide de ce contexte
    Et une rangée vide, d'une valeur de moins ou de plus qu'un nombre entier de tokens, ou plus longue que le contexte d'entraînement est refusée

  @implemented @bdd_s04_cache_full
  Scénario: Un cache plein refuse le token suivant
    Étant donné un cache coupé pour trois tokens, qui tient les trois premiers tokens du premier texte
    Quand un quatrième token avance
    Alors il est refusé parce que le cache est plein, avec le contexte de 3
    Et rien n'est écrit : ni l'état, ni la rangée de travail, ni la rangée du cache
    Et la rangée de travail du contexte suffit pour apprendre que le cache est plein ; une valeur de moins, ou un état d'une valeur de moins ou de plus, et c'est la longueur qui est refusée
    Et un token hors du vocabulaire, devant un cache plein, apprend que le cache est plein
    Et les trois tokens ont donné les mots du relevé, ceux qu'ils donnent dans un cache plus grand
    Et un cache d'un seul token prend un token et refuse le deuxième

  @implemented @bdd_s05_token_refused
  Scénario: Un token refusé laisse le cache comme il était
    Étant donné un cache qui tient le premier token du premier texte
    Quand je donne un état ou une rangée de travail d'une longueur fautive, ou un cache coupé pour un autre modèle
    Alors le token est refusé, et rien n'est écrit
    Et une longueur fautive passe avant un token hors du vocabulaire
    Et un cache d'un modèle qui n'a pas le même nombre de blocs, ou pas des clés de la même longueur, est refusé même quand sa rangée a une longueur que le petit modèle accepte
    Et un cache coupé pour un modèle des mêmes tailles, mais d'un contexte plus long que celui pour lequel ces poids ont été entraînés, est refusé pour sa longueur, plein ou non, et rien n'est écrit ; un cache de leur contexte d'entraînement est pris
    Et un token hors du vocabulaire est refusé, et rien n'est écrit
    Et avec des poids faits pour qu'un résultat sorte des 32 bits dans le second bloc, le token est refusé alors que le premier bloc a déjà écrit sa clé et sa valeur, celles du relevé
    Et le cache tient toujours le même token, avec les mêmes mots
    Et le token suivant, avec les poids du relevé, donne les mots du relevé

  @implemented @bdd_s06_two_texts
  Scénario: Deux textes avancent tour à tour sur les mêmes poids
    Étant donné les poids du petit modèle, lus une fois, et un cache par texte
    Quand les tokens des deux textes avancent tour à tour, avec un seul état et une seule rangée de travail pour les deux
    Alors chaque token de chaque texte donne les mots de son relevé
    Et il en va de même dans un autre ordre

  @implemented @bdd_s07_nothing_allocated
  Scénario: Un texte avance sans rien demander au système
    Étant donné les octets du fichier du petit modèle, les quatre tokens du premier texte, les rangées prêtées pour un cache de quatre tokens, et un compteur des demandes de mémoire du test
    Quand je lis les poids, que je coupe le cache, que chaque token avance et que ses scores sont écrits
    Et qu'un cinquième token est refusé parce que le cache est plein
    Alors le compteur, qui voit la demande d'un vecteur, n'en voit aucune
    Et les scores de chaque token sont ceux du relevé, mot pour mot

  @implemented @bdd_s08_pinned_all_blocks
  Scénario: Douze tokens traversent les 28 blocs du modèle figé
    Étant donné le GGUF Bonsai 1.7B figé, en entier, et les scores qu'un autre moteur donne pour 12 tokens après ses 28 blocs
    Et un cache de contexte 512, dont la rangée fait les 117 440 512 octets du plan mémoire
    Quand chaque token avance dans le cache, l'un après l'autre, et que ses scores sont écrits
    Alors chaque score relevé, un sur 1 024 et les cinq plus hauts de chaque token, est à moins de deux dix-millièmes du nôtre
    Et nos cinq plus hauts scores, parmi les 151 669 de chaque token, nomment les mêmes tokens dans le même ordre
    Et la taille de chaque rangée de scores est à moins de deux millièmes de la taille relevée
    Et le dernier token, seul dans le cache remis à vide, s'écarte de plus de mille fois ces distances
