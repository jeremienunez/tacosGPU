# language: fr
Fonctionnalité: Tokenizer, d'un texte aux tokens du modèle et d'un token à ses octets
  Le fichier d'un modèle range son vocabulaire en trois listes : le texte de
  chaque token, son type, et les fusions dans l'ordre de leur rang. Le moteur les
  laisse dans le fichier et garde de quoi y chercher dans une rangée que
  l'appelant prête. Un texte doit donner les tokens que donne le runtime de
  référence : les tokens attendus viennent du programme `llama-tokenize` de
  llama.cpp, à la révision figée, et aucun n'a été écrit par le moteur.

  @implemented @bdd_d01_small_vocabulary_read
  Scénario: Lire le vocabulaire d'un petit fichier
    Étant donné le fichier du petit vocabulaire, de la longueur et de l'empreinte que son relevé annonce
    Quand je lis son vocabulaire avec deux rangées des longueurs qu'il demande : 803 nombres à garder et 1 024 le temps de la lecture
    Alors il a 331 tokens, 72 fusions, 5 marqueurs et le token de fin 259
    Et chaque token a le type que le relevé du vocabulaire lui donne, et les marqueurs sont les tokens 259, 270, 281, 292 et 303
    Et un numéro hors du vocabulaire n'a aucun type
    Et des rangées plus longues sont acceptées, leur fin reste intacte, et ce que les rangées contenaient avant la lecture ne change rien
    Et la rangée de la lecture peut être réécrite une fois le vocabulaire lu : la phrase du relevé donne encore ses tokens

  @implemented @bdd_d02_vocabulary_refused
  Scénario: Un fichier qui ne donne aucun tokenizer
    Étant donné le petit vocabulaire, changé en un seul endroit
    Quand je demande les longueurs de ses rangées, puis que je lis son vocabulaire
    Alors chacune des sept clés lues, absente, d'un autre type ou d'une autre valeur, est refusée sous son nom, pour les longueurs comme pour la lecture
    Et le token de fin peut être le premier token ou le dernier, pas le numéro d'après
    Et une clé de la famille `tokenizer.` qui n'est pas lue est refusée avec sa place parmi les paires, la première d'entre elles s'il y en a deux
    Et le gabarit de conversation, le token de remplissage écrit comme un texte et des clés hors de la famille passent
    Et pour un défaut dans une liste, les longueurs sont encore données et la lecture refuse
    Et un token d'un type non lu, un texte vide, un token ordinaire écrit avec un caractère qui ne vaut aucun octet et deux tokens du même texte sont refusés avec le numéro du token
    Et les mêmes caractères sont acceptés dans le texte d'un marqueur
    Et un octet dont le token vaut plusieurs octets, ou est un marqueur, est refusé avec cet octet
    Et 256 marqueurs sont acceptés et le 257e refusé ; un marqueur de 256 octets est accepté et un de 257 refusé
    Et un marqueur qui finit comme un autre commence est refusé avec les deux numéros ; un marqueur qui en contient un autre en entier, ou qui en est le début, est accepté
    Et une fusion qui n'est pas deux textes séparés par une espace, dont un texte ou la réunion n'est pas un token ordinaire, ou dont la paire est déjà listée, est refusée avec son rang et sa faute
    Et la même fusion, avec sa réunion comme token ordinaire, est acceptée et s'applique
    Et un index où 255 places de suite sont prises donne encore un tokenizer, où le token ou la fusion de la dernière place sert ; un index où 256 le sont n'en donne aucun
    Et une rangée plus courte d'un nombre que la longueur demandée, ou vide, est refusée avec cette longueur

  @implemented @bdd_d03_character_classes
  Scénario: Lettre, nombre ou espace, pour chaque caractère
    Étant donné le relevé des classes de caractères, lu dans le code source du runtime de référence
    Quand je demande la classe de chacun des 1 112 064 caractères
    Alors elle est celle du relevé : lettre, nombre ou espace dans une plage, autre hors de toute plage
    Et le relevé compte 660 plages et 136 726 lettres, 137 plages et 1 831 nombres, 10 plages et 25 espaces, comme il l'annonce
    Et aucune plage n'en recouvre une autre
    Et aucune plage ne touche les 2 048 points de code qui ne sont pas des caractères
    Et la table du moteur fait 8 328 octets, et la petite table, qu'une option de construction met à sa place, 4 473 octets

  @implemented @bdd_d04_text_without_marker
  Scénario: Les tokens d'un texte sans marqueur
    Étant donné les 96 textes du petit relevé qui ne contiennent aucun marqueur
    Quand je les découpe des trois façons : tous les marqueurs lus comme des tokens, les marqueurs de contrôle lus comme du texte, aucun marqueur lu
    Alors chaque texte donne, des trois façons, les tokens que le programme de référence a donnés
    Et les trois façons donnent les mêmes tokens

  @implemented @bdd_d05_text_with_markers
  Scénario: Les tokens d'un texte qui contient des marqueurs
    Étant donné les 15 textes du petit relevé qui contiennent un marqueur
    Quand je les découpe des trois façons
    Alors chaque texte donne, de chaque façon, les tokens que le programme de référence a donnés de cette façon
    Et 7 de ces textes donnent d'autres tokens quand les marqueurs de contrôle sont lus comme du texte
    Et 11 en donnent encore d'autres quand aucun marqueur n'est lu, et les 15 en donnent alors d'autres qu'avec tous les marqueurs lus
    Et sans aucun marqueur lu, aucun token d'un de ces textes n'est un marqueur

  @implemented @bdd_d06_token_back_to_bytes
  Scénario: Un token redonne ses octets
    Étant donné le petit vocabulaire
    Quand je demande les octets de chacun de ses 331 tokens
    Alors un token ordinaire donne les octets que le relevé du vocabulaire écrit pour lui, un marqueur son texte
    Et une rangée plus courte d'un octet est refusée avec le compte, sauf la rangée vide, qui demande le compte seul
    Et une rangée plus longue est acceptée, et sa fin reste intacte
    Et un numéro hors du vocabulaire est refusé, et rien n'est écrit
    Et les octets des tokens de chacun des 111 textes du relevé, lu des trois façons, mis bout à bout, redonnent le texte

  @implemented @bdd_d07_rows_at_work
  Scénario: Les rangées prêtées pour découper un texte
    Étant donné le petit vocabulaire et deux textes du relevé : un morceau de 4 096 octets, et une phrase de 47 octets dont les plus longs morceaux font 5 octets
    Quand je les découpe avec des rangées de plusieurs longueurs
    Alors le morceau de 4 096 octets demande 28 672 nombres de travail : un de moins est refusé avec cette longueur, et avec eux il donne les tokens du relevé
    Et une rangée de travail plus longue est acceptée, et sa fin reste intacte
    Et la phrase passe avec 35 nombres de travail, sept par octet de son plus long morceau ; avec un de moins elle est refusée avec 35, et avec moins de 28 elle est refusée avec 28, la longueur du premier morceau qui ne tient pas
    Et sans rangée de tokens, le compte des tokens est donné seul ; une rangée plus courte d'un token est refusée avec le compte ; une rangée plus longue garde sa fin intacte
    Et un texte vide ne donne aucun token et ne demande aucune rangée
    Et la longueur de travail pour un nombre d'octets est sept fois ce nombre, et aucune quand le compte déborde

  @implemented @bdd_d08_pinned_tokenizer
  Scénario: Le tokenizer du fichier Bonsai 1.7B figé
    Étant donné le GGUF Bonsai 1.7B figé, de la taille que le relevé des tokens annonce
    Quand je lis son vocabulaire avec deux rangées des longueurs qu'il demande
    Alors il demande 1 130 118 nombres à garder, soit 4 520 472 octets, et 524 288 de plus, soit 2 097 152 octets, le temps de la lecture
    Et il a 151 669 tokens, dont 20 marqueurs de contrôle et 6 marqueurs définis par l'utilisateur, 151 387 fusions, et le token de fin 151 645
    Et chacun des 122 textes du relevé, lu des deux façons, donne les tokens que le programme de référence a donnés
    Et sans aucun marqueur lu, les 111 textes qui n'écrivent aucun marqueur défini par l'utilisateur donnent les tokens que le programme de référence donne sans lire les marqueurs de contrôle
    Et les 11 autres ne donnent alors aucun marqueur, et les octets de leurs tokens redonnent le texte
    Et « Hello » donne le token 9707, quand « Hel » et « lo » donnent les tokens 32713 et 385, et une espace, U+FEFF puis « ! » les tokens 75780 et 0
    Et chacun des 20 prompts, lu à sa façon, donne les tokens que la passe de référence a relevés avec un autre programme
    Et les octets des tokens de chaque texte, mis bout à bout, redonnent le texte
    Et les tokens des huit suites de la passe de référence redonnent les textes que sa page affiche
    Et la dernière suite s'arrête sur le token de fin du vocabulaire

  @implemented @bdd_d09_pieces_of_a_text
  Scénario: Les morceaux d'un texte, avant les fusions
    Étant donné les 52 textes du relevé des morceaux, que le runtime de référence a découpés
    Quand je demande les morceaux de chaque texte
    Alors chaque morceau finit où le relevé le dit
    Et chaque morceau est une tranche du texte lui-même, d'au moins un caractère : rien n'est copié
    Et les morceaux mis bout à bout redonnent le texte, octet pour octet
    Et un texte vide ne donne aucun morceau, et la suite des morceaux, une fois finie, ne donne plus rien
    Et les douze exemples de l'étude ont dans le relevé les fins que l'étude écrit
    Et 65 536 fois le caractère 漢 font un seul morceau de 196 608 octets
    Et 65 536 espaces puis une lettre font deux morceaux : 65 535 espaces, puis la dernière avec la lettre
    Et un saut de page n'est pas une fin de ligne : entre « a » et « b », il reste avec « b »
    Et « Hel » puis « lo », découpés l'un après l'autre, donnent deux morceaux, et « Hello » un seul

  @implemented @bdd_d10_no_memory_asked
  Scénario: Aucune demande de mémoire pour découper
    Étant donné les 52 textes du relevé des morceaux, le petit vocabulaire, et un compteur des demandes de mémoire du test
    Quand je découpe chaque texte en morceaux
    Alors le compteur, qui voit la demande d'un vecteur, n'en voit aucune pendant le découpage des 205 morceaux
    Et il n'en voit aucune non plus pour lire le vocabulaire dans les rangées prêtées, découper la phrase du relevé en tokens et redonner leurs octets

  @implemented @bdd_d11_pieces_campaign
  Scénario: Les morceaux de la campagne de 133 481 textes
    Étant donné les 133 481 textes de la campagne et les fins de morceaux que le runtime de référence leur donne
    Quand je demande les morceaux de chaque texte
    Alors les 3 583 260 fins sont celles du runtime de référence, sans un seul écart
    Et les morceaux de chaque texte sont des tranches du texte qui, mises bout à bout, le redonnent

  @implemented @bdd_d12_hybrid_vocabulary
  Scénario: Lire le vocabulaire d'un fichier hybride
    Étant donné un petit vocabulaire qui porte le découpage, les tokens inutilisés et le token de début des fichiers hybrides
    Quand je le lis
    Alors chaque token a le type du relevé
    Et un autre découpage, un autre type de token ou une clé inconnue reste refusé
    Et le vocabulaire du 1.7B garde ses refus d'avant

  @implemented @bdd_d13_unused_token
  Scénario: Rendre un token inutilisé comme la référence
    Étant donné un token que le vocabulaire déclare inutilisé
    Quand le modèle le choisit
    Alors le texte rendu est celui du programme de référence
    Et son identifiant reste compté et visible dans la trace
    Et aucun texte tapé par l'utilisateur ne peut le produire

  @implemented @bdd_d14_same_tokens
  Scénario: Découper comme le programme de référence
    Étant donné un jeu de textes avec accents combinés, chiffres, espaces et sauts de ligne répétés, écritures sans espace, émojis et marqueurs tapés
    Quand je les découpe avec le vocabulaire hybride
    Alors chaque suite d'identifiants est celle de llama-tokenize
    Et la suite redonne les octets du texte

  @implemented @bdd_d15_vocabulary_and_head
  Scénario: Accorder le vocabulaire et la table de sortie
    Étant donné un fichier dont le vocabulaire compte un token de plus ou de moins que la table de sortie
    Quand je l'ouvre
    Alors il est refusé avant toute génération, avec les deux comptes
