# language: fr
Fonctionnalité: Un texte à travers le modèle
  Une conversation est une suite de messages, chacun avec un rôle et un texte.
  Le fichier d'un modèle range un gabarit qui dit comment l'écrire. Le moteur
  n'exécute aucun gabarit : il reconnaît celui du modèle figé à l'empreinte de
  son texte, et écrit ce que ce gabarit écrit. Ce que le gabarit écrit est lu
  avec tous les marqueurs ; le texte d'un message est lu sans aucun, si bien
  qu'un marqueur tapé par une personne reste du texte. Un texte qui arrive en
  morceaux est joint avant d'être découpé, et les octets des tokens qui
  sortent redonnent un texte par caractères entiers. Chaque rangée est prêtée
  par l'appelant, et une rangée trop courte le dit. Les tokens attendus
  viennent de llama.cpp, les empreintes de la bibliothèque hashlib de Python.

  @implemented @bdd_x01_fingerprint
  Scénario: L'empreinte SHA-256 d'une suite d'octets
    Étant donné les exemples que le NIST donne pour la norme SHA-256, et le relevé écrit par la bibliothèque hashlib de Python
    Quand je calcule l'empreinte de chaque message
    Alors le message vide, « abc » et le message de 56 lettres donnent les empreintes de la norme
    Et un million de lettres « a » donnent l'empreinte de la norme
    Et chacun des 205 messages du relevé, de 0 à 200 octets puis de 1 000, 4 063, 65 536 et 100 000 octets, donne l'empreinte que hashlib a écrite
    Et l'empreinte que le moteur tient pour le gabarit du modèle figé est celle que la page du modèle épingle, pour 4 063 octets

  @implemented @bdd_x02_no_conversation
  Scénario: Un fichier ou un vocabulaire qui ne donne aucune conversation
    Étant donné le fichier du petit vocabulaire des conversations, de la longueur et de l'empreinte que son relevé annonce
    Quand je cherche son gabarit, puis quand j'écris une conversation avec un vocabulaire changé
    Alors sans clé de gabarit, le fichier est refusé pour la clé absente
    Et avec un nombre ou une liste sous cette clé, il est refusé pour la clé invalide
    Et avec un autre texte, le texte vide, ou un texte de 4 063 octets qui n'est pas le gabarit, il est refusé pour un gabarit inconnu, et le vocabulaire du même fichier est lu
    Et un vocabulaire où l'un des quatre marqueurs du gabarit porte un autre texte est refusé avec le texte de ce marqueur, chacun à son tour
    Et un marqueur devenu un token ordinaire, ou coupé en deux marqueurs, est refusé de même
    Et quand deux marqueurs manquent, c'est le premier dans l'ordre du gabarit qui est nommé
    Et un vocabulaire dont le token de fin n'est pas celui qui termine un tour est refusé pour le token de fin
    Et un vocabulaire qui tient en plus un marqueur plus long, « <|im_end|> » suivi d'un saut de ligne, écrit la même conversation : 21 tokens, dont le token de fin après la question
    Et un vocabulaire où un saut de ligne et le mot « assistant » sont en plus des marqueurs écrit la même conversation : les rôles et les sauts de ligne du gabarit restent du texte
    Et le vocabulaire est regardé avant la conversation : une conversation sans message apprend le refus du vocabulaire
    Et à chaque refus, rien n'est écrit dans la rangée de tokens

  @implemented @bdd_x03_conversation_tokens
  Scénario: Une conversation devient les tokens du modèle
    Étant donné le petit vocabulaire et les 31 conversations de son relevé, écrites par llama.cpp avec le gabarit figé
    Quand j'écris chaque conversation que le moteur accepte, d'abord sans rangée de tokens, puis dans une rangée de la longueur donnée
    Alors chacune des 30 donne les tokens que llama.cpp donne quand aucun marqueur n'est lu dans un message, et sans rangée leur compte
    Et pour les 25 où aucun marqueur défini par l'utilisateur n'est écrit dans un message, ce sont aussi les tokens que llama.cpp donne morceau par morceau
    Et les octets de ces tokens, bout à bout, sont le texte que le gabarit a écrit
    Et dans le relevé, les morceaux qui viennent d'un message sont les rôles et les textes donnés, dans l'ordre, sauf le rôle d'un message système en première place, que le gabarit écrit lui-même
    Et la question la plus courte donne 21 tokens : le début du tour, le rôle, un saut de ligne, « Hello » en un token, la fin du tour, puis l'ouverture de la réponse avec son bloc de réflexion vide
    Et une rangée plus longue garde sa fin intacte

  @implemented @bdd_x04_typed_markers_are_text
  Scénario: Un marqueur tapé par une personne reste du texte
    Étant donné le petit vocabulaire et les 9 conversations du relevé où un marqueur est écrit dans un message : un marqueur de contrôle dans une question, un message système et une réponse, un marqueur défini par l'utilisateur dans chacun des trois rôles
    Quand j'écris chacune
    Alors les seuls tokens de marqueurs sont ceux que le gabarit écrit : un début et une fin de tour par message, puis le début de la réponse et les deux marqueurs de son bloc de réflexion
    Et les octets des tokens, bout à bout, sont le texte que le gabarit a écrit, marqueurs tapés compris
    Et pour un marqueur de contrôle, les tokens ne sont pas ceux que le serveur de llama.cpp donne par défaut, que le relevé tient
    Et pour un marqueur défini par l'utilisateur, ils ne sont pas ceux que llama.cpp donne morceau par morceau, où ce marqueur reste un token
    Et un tour tapé par une personne n'ajoute aucun tour : 2 débuts et 1 fin, là où la lecture par défaut du serveur en compte 3 et 2
    Et avec un vocabulaire qui tient en plus le marqueur « <|im_end|> » suivi d'un saut de ligne, chacune garde les mêmes tokens : ce marqueur n'est écrit nulle part, même là où une personne l'a tapé

  @implemented @bdd_x05_conversation_refused
  Scénario: Une conversation que le gabarit écrit autrement est refusée
    Étant donné le petit vocabulaire
    Quand j'écris une conversation que le gabarit n'écrit pas comme le moteur
    Alors une conversation sans message est refusée
    Et une conversation qui finit par une réponse est refusée
    Et la fin d'un bloc de réflexion écrite dans une réponse, une question ou un message système est du texte : la conversation est écrite
    Et à chaque refus, rien n'est écrit dans la rangée de tokens, et aucune rangée de travail n'est demandée
    Et le relevé montre ce que llama.cpp écrit pour le cas qu'il accepte : la réponse en dernière place perd ses premiers sauts de ligne et reçoit un bloc de réflexion

  @implemented @bdd_x06_rows_of_a_conversation
  Scénario: Les rangées d'une conversation
    Étant donné le petit vocabulaire et la conversation « two-turns » du relevé, de 45 tokens
    Quand je l'écris avec des rangées de plusieurs longueurs
    Alors une rangée de tokens plus courte d'un token est refusée avec le compte de la conversation, et tient ses premiers tokens
    Et une rangée d'un seul token est refusée avec le même compte, et tient le premier
    Et une rangée de travail de 63 nombres suffit, sept par octet du plus long morceau, le mot « assistant » ; avec un nombre de moins elle est refusée avec 63
    Et sans rangée de travail, elle est refusée avec 28, la longueur du premier morceau, le mot « user »
    Et la longueur de travail qui sert toute conversation dont aucun texte ne dépasse un nombre d'octets est sept fois ce nombre, et 63 au moins
    Et cette longueur n'est pas donnée quand aucune rangée ne peut la tenir : une rangée tient au plus la moitié de ce que la machine adresse, quatre octets par nombre ; la plus longue est donnée, un octet de texte de plus ne l'est pas
    Et là où un compte fait 32 bits, une conversation de 536 870 911 octets passe le contrôle de sa taille, et un octet de plus, ou des messages dont la somme dépasse le compte, sont refusés pour leur taille avant tout travail, après les autres refus de la conversation
    Et là où un compte fait 32 bits, un morceau de 76 695 844 lettres est refusé avec la rangée de travail qu'il demande, 536 870 908 nombres, et une lettre de plus est refusée pour sa taille : aucune rangée ne tient 536 870 915 nombres

  @implemented @bdd_x07_parts_joined
  Scénario: Les morceaux d'un texte sont joints avant le découpage
    Étant donné le petit vocabulaire, où « Hello » est un token, et une rangée de 16 octets prêtée pour un texte
    Quand le texte arrive en morceaux
    Alors « Hel » puis « lo », joints, donnent le token de « Hello » ; découpés à part, ils donnent quatre tokens, dont aucun n'est celui-là
    Et la conversation dont la question a été jointe donne les tokens du relevé
    Et un caractère de deux octets qui arrive en deux morceaux est un caractère une fois joint ; tant que le second manque, le texte est refusé avec la place du premier
    Et un morceau qui ne tient pas est refusé en entier, avec la longueur que la rangée devrait avoir
    Et après ce refus, le morceau suivant et le texte sont refusés : il manquerait un morceau
    Et une fois vidée, la rangée sert à un nouveau texte, jusqu'à son dernier octet
    Et des octets qui ne sont pas du texte sont refusés avec la place du premier qui n'appartient à aucun caractère
    Et un morceau vide ne change rien, et une rangée sans morceau donne le texte vide

  @implemented @bdd_x08_text_out
  Scénario: Les tokens qui sortent redonnent un texte par caractères entiers
    Étant donné les tokens du petit vocabulaire pour « thé è 😀 », où deux caractères sont partagés entre deux tokens
    Quand les octets de chaque token entrent, l'un après l'autre
    Alors rien ne sort avant le dernier octet d'un caractère, et le caractère sort entier
    Et les morceaux sortis, bout à bout, sont le texte, et rien n'attend à la fin
    Et pour chacune des 31 suites d'octets, bonnes et mauvaises, et chaque façon de la couper, soit 2 944 découpes, les morceaux sortis puis la fin sont ce que la bibliothèque standard de Rust donne pour la suite entière, et jamais plus de trois octets n'attendent
    Et des octets qui ne peuvent être aucun caractère donnent U+FFFD, une fois pour chaque plus longue suite qui commence un caractère sans pouvoir le finir
    Et une suite coupée court à la fin donne U+FFFD une fois, puis plus rien n'attend
    Et une rangée trop courte d'un octet est refusée avec la longueur qu'elle doit avoir, rien n'est pris, et le même appel avec cette longueur donne le texte
    Et une rangée plus longue garde sa fin intacte

  @implemented @bdd_x09_nothing_allocated
  Scénario: Une conversation et un texte sans demander de mémoire
    Étant donné les octets du fichier du petit vocabulaire, les rangées prêtées, et un compteur des demandes de mémoire du test
    Quand je lis le vocabulaire, que j'écris une conversation dont la question arrive en deux morceaux, et que les octets de ses tokens redonnent un texte
    Alors le compteur, qui voit la demande d'un vecteur, n'en voit aucune
    Et les tokens sont ceux du relevé, et le texte redonné est celui que le gabarit a écrit

  @implemented @bdd_x10_pinned_text_through_model
  Scénario: Une conversation à travers le modèle figé, jusqu'au texte de sa réponse
    Étant donné le GGUF Bonsai 1.7B figé, de la taille que le relevé des conversations annonce
    Quand je lis son gabarit et son vocabulaire, puis quand la conversation « chat-with-system » traverse ses 28 blocs
    Alors son gabarit est reconnu
    Et chacune des 27 conversations du relevé que le moteur accepte et où aucun marqueur défini par l'utilisateur n'est écrit dans un message donne les tokens que llama.cpp donne morceau par morceau
    Et la lecture d'un seul tenant diffère comme la page le dit : « new-line-first » y a 13 tokens contre 14 morceau par morceau, et « looks-like-a-turn » 3 débuts de tour contre 2
    Et pour les 5 où un tel marqueur est écrit, les seuls tokens de marqueurs sont ceux du gabarit, et les octets des tokens sont le texte que le gabarit a écrit
    Et la conversation que le gabarit écrit autrement est refusée
    Et « chat-with-system », donnée en deux messages, donne les 33 tokens de l'exécution de référence : 3, 6, 3, 1, 1, 10 et 9 par morceau, dans une rangée de 132 octets, avec une rangée de travail de 266 nombres, 1 064 octets, pour son plus long texte de 38 octets
    Et après ces 33 tokens, le score le plus haut désigne le token 10331 ; après lui, le token de fin 151645 : toute la réponse de l'exécution de référence
    Et les octets du token 10331 redonnent « Blue », et rien n'attend
    Et deux textes du relevé du tokenizer dont des tokens partagent un caractère ressortent entiers, token par token, sans qu'un caractère soit jamais coupé : 18 des 29 tokens de « pictures » et 18 des 24 de « letters-beyond-the-first-plane » ne sont pas des caractères entiers, 3 octets au plus attendent, et un caractère s'y étale sur 3 tokens

  @implemented @bdd_x11_hybrid_template
  Scénario: Ouvrir la conversation seulement si le gabarit concorde
    Étant donné des conversations avec et sans message système, à plusieurs tours, avec des marqueurs tapés par l'utilisateur
    Quand j'applique le gabarit du fichier hybride
    Alors les identifiants sont ceux du programme de référence
    Et un seul écart garde le mode conversation fermé

  @implemented @bdd_x12_thinking_as_the_template
  Scénario: Ouvrir ou fermer la réflexion comme le gabarit
    Étant donné un fichier hybride et des conversations d'un et de plusieurs tours
    Quand je demande la réflexion, quand je la refuse, puis sans rien choisir
    Alors les identifiants sont chaque fois ceux du programme de référence

  @implemented @bdd_x13_thinking_apart_from_answer
  Scénario: Séparer la réflexion de la réponse
    Étant donné des suites de tokens où la réflexion finit, est coupée par le quota, ou est vide
    Quand le moteur rend le texte, puis écrit le tour suivant
    Alors chaque morceau dit s'il est réflexion ou réponse, et le marqueur qui finit la réflexion n'y paraît pas
    Et après lui tout est de la réponse : les balises que le modèle écrit lui-même sont du texte
    Et la réflexion passée est gardée ou retirée comme le fait le gabarit
    Et demandée à plusieurs tours de suite, elle s'ouvre à la fin de chaque prompt, et chaque réponse a la sienne
