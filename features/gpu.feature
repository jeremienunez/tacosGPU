# language: fr
Fonctionnalité: Calculer un modèle sur une carte graphique aux limites connues
  Avant de créer quoi que ce soit sur la carte, le moteur calcule un plan depuis le fichier, les
  réglages et les limites de la carte : chaque tampon, chaque noyau avec ses constantes, chaque
  appel et ce qu'il reçoit. Les valeurs attendues viennent d'une référence Python qui ne partage
  aucun code avec le moteur. Un plan refusé dit pourquoi, et rien n'a été créé.

  @implemented @bdd_w07_row_tiles
  Scénario: Borner les transferts sans découper de bloc ni de ligne
    Étant donné les dimensions Q1_0, le budget et les limites des buffers et du dispatch
    Quand je calcule le plus grand lot de lignes admissible
    Alors chaque transfert est aligné sur quatre octets, même pour un bloc de 18 octets
    Et le plan inclut l'entrée, les poids, la sortie et la copie de lecture
    Et un lot minimal trop grand ou une dimension invalide est refusé

  @implemented @bdd_w08_resident_bonsai
  Scénario: Admettre une seule copie des projections de Bonsai
    Étant donné les 197 matrices Q1_0, le cache KV, les activations, les gains et les rotations
    Quand je prépare la génération avec le budget et les limites de l'appareil
    Alors le plan de 360846312 octets accepte la limite exacte et refuse un octet de moins
    Et il vérifie que la table de sortie tient dans une liaison et accepte la grille de calcul
    Et il refuse un appareil qui ne peut pas projeter une matrice de bloc entière

  # Ce que le plan contient

  @implemented @bdd_w117_plan_sizes
  Scénario: Calculer le plan de chaque modèle
    Étant donné chaque fichier figé et chaque contexte proposé
    Quand je calcule le plan d'exécution
    Alors la taille de chaque tampon et les constantes de chaque noyau sont celles de la référence Python
    Et chaque appel d'un token a ses groupes et reçoit les tampons que dit la référence
    Et le total est la somme des tampons, sans tampon oublié

  @implemented @bdd_w97_dense_plan_from_file
  Scénario: Calculer le plan du 1.7B depuis son fichier
    Étant donné le fichier 1.7B et chaque contexte proposé
    Quand le plan d'exécution est calculé
    Alors au contexte que ses anciens noyaux tenaient, ses tampons ont les tailles du plan figé d'avant
    Et aux autres contextes ils suivent la référence Python

  @implemented @bdd_w130_dense_plan_frozen
  Scénario: Laisser le plan du 1.7B intact
    Étant donné le plan WebGPU du 1.7B relevé avant ce run
    Quand je le recalcule
    Alors ses tailles, ses limites et ses refus sont ceux du relevé

  @implemented @bdd_w131_shader_constants
  Scénario: Exiger chaque constante des noyaux
    Étant donné les fichiers WGSL hybrides et le plan
    Quand je compare les constantes déclarées et les constantes fournies
    Alors les deux listes sont les mêmes pour chaque noyau
    Et aucune constante de dimension n'a de valeur par défaut dans le shader
    Et les liaisons, leur accès et la mémoire de groupe du shader sont ceux que le plan annonce

  @implemented @bdd_w129_plan_stable
  Scénario: Obtenir le même plan des mêmes entrées
    Étant donné une configuration, des limites et des réglages
    Quand je calcule le plan deux fois, puis en changeant un seul réglage
    Alors les deux premiers plans sont identiques
    Et le troisième ne diffère que dans les parties que ce réglage déclare toucher

  # Ce que la carte accorde

  @implemented @bdd_w118_binding_limits
  Scénario: Respecter la taille des tampons et des liaisons
    Étant donné une limite de tampon et une limite de liaison réglées séparément
    Quand la plus grande table égale exactement la plus basse des deux, puis la dépasse du plus petit pas
    Alors le premier plan est accepté
    Et le second est refusé avec le tenseur et la limite en cause

  @implemented @bdd_w119_group_memory
  Scénario: Compter la mémoire de groupe de chaque noyau
    Étant donné chaque contexte proposé et la mémoire de groupe accordée
    Quand je calcule le plan
    Alors chaque noyau annonce sa mémoire de groupe, celle de l'attention et celle de la rotation comprises
    Et un noyau exactement à la limite est accepté
    Et au-delà le plan est refusé en nommant le contexte ou le noyau, avant toute création de shader

  @implemented @bdd_w120_required_limits
  Scénario: Demander au GPU les limites utiles
    Étant donné les limites offertes par l'adaptateur
    Quand le plan est accepté
    Alors il liste chaque limite à demander, avec la valeur dont ses noyaux ont besoin
    Et il ne demande rien au-dessus de l'offre
    Et une limite absente ou insuffisante est refusée par son nom

  @implemented @bdd_w121_dispatch_cover
  Scénario: Couvrir chaque ligne une seule fois
    Étant donné des tables dont le nombre de groupes est juste sous, égal ou juste au-dessus de la limite par axe
    Quand le plan découpe leurs appels
    Alors chaque ligne est calculée une fois et une seule
    Et aucun axe ne dépasse la limite

  @implemented @bdd_w122_partial_groups
  Scénario: Traiter les dimensions qui ne remplissent pas un groupe
    Étant donné une largeur, un nombre de lignes, de têtes ou de tokens qui n'est pas multiple de la taille de groupe d'un noyau
    Quand je calcule le plan
    Alors le noyau reçoit le compte exact et ne lit rien au-delà
    Ou le plan est refusé avec la dimension et le multiple exigé
    Et le nombre de groupes d'un appel n'est jamais nul ni arrondi vers le bas

  @implemented @bdd_w123_alignment
  Scénario: Aligner chaque zone d'un tampon partagé
    Étant donné l'alignement exigé par l'appareil
    Quand plusieurs zones partagent un tampon ou qu'une table a un nombre impair d'échelles
    Alors chaque décalage et chaque écriture sont alignés
    Et le remplissage est compté dans le budget et jamais lu comme un poids

  @implemented @bdd_w128_optional_features
  Scénario: Se passer des fonctions facultatives
    Étant donné un appareil sans horodatage GPU, sans sous-groupes et sans flottants courts
    Quand je calcule le plan
    Alors il est accepté et n'exige aucune des trois
    Et un réglage qui en exige une est refusé avec le nom de la fonction

  # La mémoire, et le texte qui s'allonge

  @implemented @bdd_w124_gpu_budget
  Scénario: Tenir le budget du GPU à l'octet
    Étant donné un plan avec ses poids développés, ses états, ses tampons de travail et de lecture
    Quand je présente un budget égal au total, puis un octet de moins
    Alors le premier est admis et le second refusé avec les deux montants
    Et le total du plus grand fichier est exact, même au-delà d'un entier de 32 bits

  @implemented @bdd_w108_plan_grows_kv
  Scénario: Prévoir un KV qui suit le texte
    Étant donné un modèle, le contexte que son fichier déclare et un texte qui s'allonge jusqu'à le remplir
    Quand je demande le plan du départ, puis celui de chaque agrandissement
    Alors le départ prend la place du prompt, jamais celle de tout le contexte
    Et chaque agrandissement donne les tampons, les copies et le total de la référence Python, sans dépasser le contexte
    Et aucune constante de noyau ni aucun autre tampon ne change
    Et sans budget le plan dit ce que prend le départ, ce que coûte un token et ce que prendrait tout le contexte

  # Qui possède quoi

  @implemented @bdd_w125_placement
  Scénario: Porter l'emplacement de chaque bloc
    Étant donné un plan « tout GPU », un plan « tout CPU » et un plan mélangé
    Quand je les calcule
    Alors chaque bloc porte son emplacement
    Et le plan « tout CPU » n'a ni tampon ni appel GPU
    Et le plan mélangé est refusé avec le premier bloc en cause, tant que le déport n'existe pas

  @implemented @bdd_w127_state_owners
  Scénario: Donner chaque état à un seul bloc
    Étant donné le plan de chaque fichier figé
    Quand je liste les tampons qui survivent à un token
    Alors chaque mémoire de convolution, mémoire récurrente et cache d'attention appartient à un seul bloc
    Et la liste de remise à zéro les contient tous

  @implemented @bdd_w126_no_alias
  Scénario: Déclarer les lectures et les écritures de chaque appel
    Étant donné le plan d'un token
    Quand je suis les tampons d'un appel à l'autre
    Alors aucun octet n'est lié deux fois dans un appel dont l'un des accès écrit
    Et un tampon n'a qu'un seul accès dans un appel, même lié par plusieurs zones
    Et avec les tampons séparés, aucun tampon lu en lecture seule n'est réécrit dans la même passe
    Et sans ce réglage, le plan donne la liste de ces réécritures

  # Suivre le plan sur une carte

  @implemented @bdd_w132_card_asked_as_planned
  Scénario: Ne demander à la carte que ce que le plan a compté
    Étant donné un plan accepté et une carte simulée qui applique les règles de WebGPU, avec les seules limites de ce plan
    Quand un exécutant ouvre le modèle, charge son fichier et répond à un prompt jusqu'à remplir le contexte
    Alors la carte a reçu les tampons, les noyaux et les appels du plan, et rien d'autre
    Et chaque token est passé une fois, à sa place, dans un envoi qui tient dans un seul morceau de contexte

  # Lire un prompt par lots

  @implemented @bdd_w79_batch_plan
  Scénario: Compter la mémoire et les limites d'un lot
    Étant donné un modèle hybride, une carte dont le langage a le produit d'entiers rangés et un lot de plusieurs tokens
    Quand je calcule le plan
    Alors les rangées d'un token sont comptées une fois par token, avec la rangée que l'hôte écrit, et rien d'autre ne grandit
    Et une limite que seul le lot dépasse est refusée par le nom du lot
    Et une attention dont les rangées d'un token ne se découpent sur aucune carte ne prend qu'un token à la fois
    Et un lot ne calcule aucun score : seul le dernier token d'un prompt, lu seul, le fait

  @implemented @bdd_w80_batch_of_one
  Scénario: Ne rien changer pour un lot d'un seul token
    Étant donné chaque fichier figé et chaque contexte proposé
    Quand je calcule le plan avec un lot d'un token et sans lot
    Alors les deux plans sont les mêmes, et celui de la référence Python
    Et les refus d'un plan sans lot gardent leurs mots, sans jamais nommer le lot

  @implemented @bdd_w135_batch_without_packed_product
  Scénario: Refuser un lot à une carte sans produit d'entiers rangés
    Étant donné une carte dont le langage des noyaux n'a pas le produit de quatre octets rangés dans un mot
    Quand je demande des lots de plus d'un token
    Alors le plan est refusé par le nom du lot, qui dit ce qui manque et qu'un lot d'un seul token est servi
    Et rien n'a été créé ni demandé à la carte
    Et un token à la fois est servi comme avant, sans rien demander de plus

  @implemented @bdd_w136_batch_brought_to_submission
  Scénario: Ramener un lot aux tokens d'une soumission
    Étant donné un lot plus long que les tokens d'une soumission
    Quand je calcule le plan
    Alors le lot tenu est celui d'une soumission, et les rangées aussi
    Et le plan garde la valeur demandée à côté de la valeur tenue

  @implemented @bdd_w81_submission_bound
  Scénario: Borner une soumission au milieu d'un lot
    Étant donné un prompt plus long qu'une soumission et un lot plus long, plus court ou aussi long qu'elle
    Quand je lis le prompt par lots
    Alors aucune soumission ne porte plus de tokens que demandé, et aucun lot plus que le lot tenu
    Et chaque place est lue une fois, dans l'ordre du prompt
    Et un lot fait les calculs d'un token dans le même ordre

  @implemented @bdd_w82_cancel_reading
  Scénario: Annuler la lecture d'un prompt entre deux lots
    Étant donné un prompt que plusieurs lots lisent
    Quand j'annule avant l'un d'eux
    Alors les lots déjà partis sont les seuls, et la réponse dit qu'elle est annulée
    Et le texte suivant donne sa réponse entière, sans rien garder du texte annulé

  @implemented @bdd_w76_batch_bits @navigateur
  Scénario: Laisser les mêmes bits qu'un token à la fois
    Étant donné un petit modèle hybride, un prompt et des lots de plusieurs longueurs
    Quand la même carte lit le prompt token par token, puis par lots
    Alors les mémoires, les clés, les valeurs et les scores sont les mêmes, au bit
    Et les tokens qui suivent sont les mêmes

  @implemented @bdd_w77_batch_ends @navigateur
  Scénario: Ne rien écrire hors du prompt
    Étant donné un prompt d'un token, un autre plus court que son lot, et un autre qui remplit le contexte
    Et une marque dans chaque place après le prompt et dans chaque rangée au-delà du lot
    Quand la carte lit le prompt par lots
    Alors chaque marque est encore là

  @implemented @bdd_w78_batch_causal @navigateur
  Scénario: Ne laisser aucun token voir ceux qui le suivent
    Étant donné deux prompts qui ne diffèrent que par leurs derniers tokens, lus dans le même lot
    Quand la carte les lit
    Alors ce que laissent leurs tokens communs est le même, au bit, calcul après calcul

  # Ce que calcule un noyau

  @implemented @bdd_w63_int8_kernel @navigateur
  Scénario: Ranger les activations en INT8 comme le CPU
    Étant donné les groupes limites du scénario INT8 du cœur
    Quand le noyau les range
    Alors les entiers et les échelles sont ceux du CPU, au bit
    Et pour un groupe de sous-normales, un résultat nul est aussi accepté, et rien d'autre

  @implemented @bdd_w64_ternary_kernel @navigateur
  Scénario: Multiplier chaque trit à chaque place
    Étant donné une table où chaque valeur de trit passe à chaque place d'un bloc, avec des échelles limites
    Quand le noyau la multiplie par des activations des deux signes
    Alors la première ligne, la dernière et celles qui bordent un groupe ont le produit entier exact, mis à l'échelle comme sur le CPU

  # Le même plan, suivi par un programme sans navigateur

  @implemented @bdd_w101_native_same_tokens @carte
  Scénario: Rendre en natif les tokens du chemin CPU
    Étant donné un modèle d'essai, un plan calculé depuis son fichier et une règle d'activation
    Quand je génère par l'exécutant natif, puis par le chemin CPU sous la même règle
    Alors les tokens sont les mêmes

  @implemented @bdd_w102_native_refuses_without_fallback
  Scénario: Refuser quand le GPU natif ne peut pas servir
    Étant donné le backend GPU demandé par son nom
    Quand la carte manque, se perd, ou refuse au chargement la mémoire ou une limite du plan
    Alors la commande est refusée avec la raison et le nom du réglage
    Et aucun token n'est calculé sur le CPU à la place

  # Qu'aucune autre crate ne dépende d'une crate externe est tenu par scripts/check_dependencies.py.
  @implemented @bdd_w103_usual_build_without_dependency
  Scénario: Garder la compilation habituelle sans dépendance
    Étant donné le programme compilé sans l'option du GPU natif
    Quand je liste ce qu'il compile, puis je lui demande le backend GPU
    Alors aucune crate externe n'est compilée
    Et la demande du backend GPU est refusée par le nom du réglage

  @implemented @bdd_w104_one_plan_every_executor @carte
  Scénario: Donner le même plan à chaque exécutant
    Étant donné un plan et ses entrées
    Quand l'exécutant simulé, celui du navigateur et le natif l'appliquent
    Alors chacun rend les mêmes tokens
    Et aucun exécutant ne choisit une taille, un ordre ou un emplacement

  # Une carte arrondit quelques égalités des produits en 8 bits de l'autre côté : ses pages, ses
  # notes et ce que prend son attention sont tenus à ce que le processeur tire de ses rangées.
  @implemented @bdd_n16_paged_keys_and_values_on_the_card @carte
  Scénario: Tenir sur la carte les clés et les valeurs en 4 et en 2 bits
    Étant donné les petits hybrides a et b, leurs clés et leurs valeurs en « h4 » puis en « h2 »
    Quand la carte lit token par token un texte qui ferme des pages, puis en une et en deux pièces
    Alors chaque page fermée, les notes et ce que prend l'attention sont ceux du processeur
    Et les tokens choisis sont ceux du processeur dans le même format
    Et les scores ont les mêmes bits en une pièce, en deux et par lots
