# language: fr
Fonctionnalité: Le graphe hybride Qwen3.5 des modèles ternaires
  Trois blocs récurrents pour un bloc d'attention. Un bloc récurrent passe les
  tokens dans une convolution causale, puis dans une mémoire de taille fixe par
  tête. Les poids sont écrits dans une base tournée. Les valeurs attendues
  viennent d'un script Python qui ne partage aucun code avec le moteur : il
  calcule en 64 bits, ramène les poids dans la base d'origine et convolue le
  texte entier d'un coup, là où le moteur tourne les activations et avance token
  par token.

  @implemented @bdd_h02_rotation
  Scénario: Tourner une rangée, puis la remettre dans sa base
    Étant donné des rangées de 128 à 4 096 valeurs, un signe par valeur et des groupes de 1 à 4 096 valeurs
    Quand je tourne une rangée
    Alors chaque valeur est celle de la matrice de Walsh-Hadamard écrite en toutes lettres, à la tolérance écrite dans la page
    Et la rotation inverse rend la rangée de départ, à la même tolérance
    Et une longueur qui n'est pas un nombre entier de groupes, un groupe qui n'est pas une puissance de deux ou un signe manquant est refusé, la rangée intacte

  @implemented @bdd_h03_configuration
  Scénario: Lire la configuration des petits modèles et des quatre fichiers figés
    Étant donné le répertoire des deux petits modèles hybrides et ceux relevés dans les fichiers 2B, 4B, 9B et 2.5 27B
    Quand je lis leur configuration
    Alors chaque chiffre est celui du relevé, bloc par bloc : récurrent ou attention
    Et la longueur des états et de la rangée de travail est celle que le script Python calcule

  @implemented @bdd_h04_configuration_refused
  Scénario: Refuser un répertoire hybride que le moteur ne sait pas calculer
    Étant donné le répertoire d'un petit modèle hybride
    Quand une clé manque, change de type, se contredit, ou qu'une clé inconnue de la famille du modèle ou de la rotation apparaît
    Alors la configuration est refusée et la clé est nommée
    Et un tenseur absent, d'une autre forme, stocké autrement ou inconnu est nommé avec son bloc
    Et une table tournée sans rangée de signes de sa largeur est refusée, comme un signe qui n'est ni +1 ni -1

  @implemented @bdd_h05_convolution
  Scénario: La convolution causale, token par token
    Étant donné les entrées de la convolution du premier bloc du petit modèle
    Quand je les donne une par une, avec la mémoire des trois précédentes
    Alors chaque sortie est celle de la convolution du texte entier
    Et la mémoire contient les trois dernières entrées, dans l'ordre
    Et un premier token ne voit que des zéros derrière lui

  @implemented @bdd_h06_recurrence
  Scénario: La mémoire d'une tête récurrente
    Étant donné les requêtes, clés, valeurs, oublis et poids d'écriture relevés pour chaque token
    Quand je mets à jour la mémoire de chaque tête, token par token
    Alors la mémoire après chaque token et ce que le token y lit sont ceux du relevé
    Et deux têtes de valeurs qui partagent une tête de clés gardent chacune sa mémoire
    Et des longueurs ou des valeurs fautives sont refusées avant toute écriture

  @implemented @bdd_h07_gated_attention
  Scénario: L'attention à porte des blocs pleins
    Étant donné l'état d'entrée du premier bloc d'attention du petit modèle
    Quand chaque token traverse l'attention en voyant ceux qui le précèdent
    Alors ses clés, ses valeurs et sa sortie sont celles du relevé
    Et seule la première part de chaque tête tourne avec la position

  @implemented @bdd_h08_small_model
  Scénario: Deux petits modèles hybrides, état par état
    Étant donné un petit modèle à têtes de valeurs regroupées et table de sortie séparée, et un autre à têtes égales et table partagée, dont les fichiers ont l'empreinte du relevé
    Quand les tokens d'un texte traversent tous les blocs
    Alors après chaque bloc l'état de chaque token est celui du relevé
    Et à la fin la mémoire de chaque convolution, de chaque récurrence et de chaque attention est celle du relevé
    Et les scores de sortie aussi, avec le même premier choix
    Et le produit par sommes précalculées donne les mêmes choix, à la même tolérance

  @implemented @bdd_h09_states_apart
  Scénario: Aucun état n'est mélangé
    Étant donné deux textes menés en alternance avec les mêmes poids, chacun avec sa rangée d'états
    Quand leurs tokens se succèdent
    Alors chaque texte a, mot pour mot, les états et les scores qu'il a seul
    Et une rangée d'états qui a servi donne, une fois remise à zéro, les mêmes mots qu'une rangée neuve

  @implemented @bdd_h10_session_refused
  Scénario: Une session hybride refuse ce qu'elle ne peut pas faire
    Étant donné une session du petit modèle
    Quand je donne une longueur fautive, un token hors du vocabulaire ou un token de trop
    Alors l'appel est refusé, avec le contexte pour une session pleine, et les états sont intacts
    Et après un résultat qui sort des 32 bits, la session refuse tout token jusqu'à sa remise à zéro

  @implemented @bdd_h11_greedy
  Scénario: Choisir et réinjecter un token
    Étant donné un texte et le petit modèle
    Quand je demande des tokens un par un
    Alors chaque choix est celui du relevé, et l'arrêt dit pourquoi : quota, fin de texte ou contexte plein

  @implemented @bdd_h12_rotation_overflow
  Scénario: Signaler une rotation qui déborde en route
    Étant donné une rangée finie dont une somme intermédiaire dépasse le plus grand nombre fini
    Quand je la tourne
    Alors le débordement est signalé et la session ne lit pas la rangée tournée
    Et une rangée juste sous cette limite rend des valeurs finies, de même norme à la tolérance nommée

  @implemented @bdd_h13_rotated_names
  Scénario: Vérifier la liste des poids tournés
    Étant donné le répertoire d'un petit modèle hybride
    Quand la liste des poids tournés oublie une table ternaire, en répète une, nomme un tenseur absent ou un tenseur flottant
    Alors la configuration est refusée et nomme le tenseur
    Et la table des tokens n'est acceptée que dans la liste des rotations inverses

  @implemented @bdd_h14_sign_rows
  Scénario: Attribuer les signes par largeur
    Étant donné un fichier où deux rôles ont la même largeur et un fichier où ils en ont deux
    Quand je lis les rangées de signes
    Alors chaque rôle reçoit la rangée de sa largeur, partagée ou non
    Et une largeur répétée, ou un total de signes trop court ou trop long d'une valeur, est refusé

  @implemented @bdd_h15_configuration_overflow
  Scénario: Refuser des dimensions dont le produit déborde
    Étant donné un répertoire dont chaque dimension est permise seule
    Quand le produit des blocs, des têtes, des largeurs et du contexte dépasse l'entier de la machine
    Alors la longueur des rangées est refusée par une erreur typée
    Et aucune longueur plus courte n'est proposée

  @implemented @bdd_h16_block_kinds
  Scénario: Lire l'alternance des blocs dans le fichier
    Étant donné des répertoires qui déclarent des intervalles d'attention différents
    Quand je lis le type de chaque bloc
    Alors il suit l'intervalle déclaré, dernier bloc compris même si l'intervalle ne tombe pas juste
    Et un bloc dont les tenseurs sont ceux de l'autre type est refusé avec son numéro

  @implemented @bdd_h17_position_sections
  Scénario: Lire les sections de position pour du texte seul
    Étant donné un fichier qui découpe la rotation des positions en sections
    Quand un texte avance
    Alors la table des positions est celle du relevé pour du texte
    Et des sections qui ne couvrent pas exactement la part tournante d'une tête sont refusées

  # Du catalogue : prévu pour configuration.feature, hors du périmètre du nœud c2.
  @implemented @bdd_r06_dense_still_strict
  Scénario: Garder la lecture stricte des modèles denses
    Étant donné le petit modèle dense et le répertoire figé du 1.7B
    Quand je lis leur configuration après l'ajout des hybrides
    Alors chaque ligne est celle d'avant
    Et une clé de rotation ou une clé hybride dans un fichier dense est refusée, comme avant

  @implemented @bdd_h18_recurrence_long
  Scénario: Tenir l'état récurrent sur le plus long contexte
    Étant donné une suite aussi longue que le plus grand contexte proposé
    Quand la mémoire d'une tête avance token par token
    Alors aux positions relevées par la référence, l'écart relatif reste sous la tolérance nommée
    Et toutes les valeurs restent finies jusqu'à la dernière position

  @implemented @bdd_h19_recurrence_rates
  Scénario: Calculer les taux aux extrêmes
    Étant donné des entrées de porte nulles, très négatives et très positives, encore finies
    Quand je calcule l'oubli et le poids d'écriture
    Alors les deux restent entre zéro et un, bornes comprises
    Et chaque valeur est celle du relevé à la tolérance nommée

  @implemented @bdd_h20_recurrence_silent_input
  Scénario: Avancer avec une clé ou une requête nulle
    Étant donné une mémoire déjà remplie
    Quand arrive un token dont la clé est nulle, puis un token dont la requête est nulle
    Alors avec une clé nulle la mémoire ne fait que décroître
    Et avec une requête nulle la lecture vaut zéro
    Et tout reste fini

  @implemented @bdd_h21_head_order
  Scénario: Associer les têtes comme le fichier les range
    Étant donné un petit modèle à têtes de valeurs regroupées, dont chaque tête porte une marque distincte
    Quand un token traverse la récurrence
    Alors chaque tête de valeurs lit la tête de clés que la référence lui associe
    Et la sortie remet les têtes dans l'ordre attendu par la projection suivante
    Et un regroupement que le moteur ne connaît pas est refusé

  @implemented @bdd_h22_state_width
  Scénario: Garder les petites écritures dans l'état
    Étant donné une mémoire et une écriture trop petite pour changer la même valeur en binary16
    Quand l'écriture est ajoutée
    Alors la mémoire F32 change, du montant du relevé

  @implemented @bdd_h23_attention_ends
  Scénario: Calculer l'attention aux deux bouts du contexte
    Étant donné un cache vide, puis un cache auquel il ne manque qu'une position
    Quand un token traverse l'attention
    Alors à la première position il ne voit que lui-même, avec un poids de un
    Et à la dernière position du plus grand contexte proposé, ses clés, son angle et sa sortie sont ceux du relevé
    Et des scores d'attention très grands ou tous égaux donnent des poids finis de somme un, à la tolérance nommée

  @implemented @bdd_h24_gate_extremes
  Scénario: Ouvrir et fermer une porte jusqu'aux extrêmes
    Étant donné des entrées finies allant du plus petit au plus grand nombre
    Quand elles traversent la porte de l'attention, celle de la récurrence et l'activation de la convolution
    Alors une porte fermée rend zéro et une porte ouverte rend son entrée, à la tolérance nommée
    Et un résultat non fini est signalé, jamais rendu

  @implemented @bdd_h25_exact_context
  Scénario: Remplir exactement une session hybride
    Étant donné un prompt d'un seul token, un prompt de la longueur exacte du contexte et un prompt d'un token de plus
    Quand je lance une génération avec chacun
    Alors le prompt d'un token donne les choix du relevé
    Et le prompt exact est lu en entier, puis la génération finit par « contexte plein » si le choix n'est pas la fin de texte
    Et le prompt trop long est refusé avant que le premier état change

  @implemented @bdd_h26_stop_priority
  Scénario: Ranger les causes d'arrêt
    Étant donné une session où le quota, la fin de texte et le contexte plein peuvent arriver au même pas
    Quand je demande le token suivant
    Alors le quota prime sur la fin de texte, qui prime sur le contexte plein
    Et chaque token d'arrêt retenu par la référence arrête la génération sans être émis
    Et un token d'arrêt présent dans le prompt n'arrête rien

  @implemented @bdd_h27_cancel
  Scénario: Annuler une session hybride et repartir
    Étant donné une annulation avant le premier token, au milieu du prompt ou pendant le décodage
    Quand je relance le même texte dans les mêmes rangées
    Alors l'arrêt est « annulé », sans token de plus
    Et la nouvelle génération donne les mêmes mots qu'une session neuve

  @implemented @bdd_h28_no_allocation
  Scénario: Avancer un modèle hybride sans rien demander au système
    Étant donné les rangées prêtées et un compteur qui détecte un vecteur
    Quand un texte traverse chaque type de bloc, puis qu'un token est choisi et qu'un autre est refusé
    Alors le compteur ne voit aucune demande de mémoire

  @implemented @bdd_h29_gap_located
  Scénario: Localiser un écart sur un fichier réel
    Étant donné des relevés par bloc et une suite d'états faussée à un seul endroit
    Quand l'outil de comparaison les parcourt
    Alors il nomme le premier bloc, l'opérateur et la position hors tolérance
    Et une longueur différente ou une valeur non finie est un écart

  @implemented @bdd_h30_real_files
  Scénario: Lire les quatre fichiers réels par le même code
    Étant donné chaque fichier hybride figé présent sur la machine
    Quand quelques tokens traversent tous ses blocs
    Alors le premier choix est celui de la référence CUDA, ou l'écart est classé par sa marge
    Et un fichier absent est compté « ignoré », et le jalon hybride reste planifié

  @implemented @bdd_h31_same_words_any_context
  Scénario: Donner les mêmes mots à chaque contexte
    Étant donné un texte qui tient dans le plus petit contexte proposé
    Quand il avance dans une session de chaque contexte proposé
    Alors les scores et les états utiles sont identiques au bit d'un contexte à l'autre

  @implemented @bdd_h32_recurrent_block
  Scénario: Le bloc récurrent entier, étape par étape, sous chaque règle d'activation
    Étant donné l'état d'entrée du premier bloc récurrent du petit modèle et le relevé de ses étapes, un par règle d'activation
    Quand chaque token traverse le bloc, chaque étape partant des valeurs relevées de la précédente
    Alors la ligne que reçoit chaque table, la convolution, les taux, la mémoire et ce que le bloc ajoute à l'état sont ceux du relevé
    Et un arrondi ne s'écarte du relevé que d'un pas, et seulement aux endroits que le relevé liste comme proches d'une égalité
    Et sans arrondi, le bloc donne le même résultat d'une seule traite

  @implemented @bdd_h33_block_refusals
  Scénario: Un bloc refuse ce qui n'est pas à sa mesure, sans rien garder
    Étant donné un bloc de chaque sorte du petit modèle, ses lignes de travail et ce qu'il garde d'un texte
    Quand je lui donne une ligne de travail, une mémoire, une clé ou une mise à jour d'une autre longueur que celle du modèle, des lignes coupées pour un autre modèle, ou une place hors du contexte
    Alors le bloc refuse en donnant la raison
    Et ce qu'il garde du texte reste tel qu'il était

  @implemented @bdd_h34_payloads_refused
  Scénario: Un fichier hybride coupé ou un poids qui n'est pas un nombre ne donne aucun poids
    Étant donné le fichier d'un petit modèle hybride, altéré dans ses poids
    Quand je lis ses poids
    Alors le fichier intact est accepté, jusqu'au dernier octet de son dernier tenseur
    Et chaque tenseur coupé d'un octet est refusé, et le tenseur nommé avec son bloc est bien coupé
    Et de plusieurs tenseurs coupés, le premier dans l'ordre de la table est nommé, pas le premier du fichier
    Et un tenseur coupé passe avant toute valeur fautive
    Et chaque échelle et chaque valeur 32 bits infinie ou qui n'est pas un nombre est refusée et nommée avec son bloc
    Et de deux valeurs fautives, la première dans l'ordre de la table est nommée

  @implemented @bdd_h35_real_blocks_alone
  Scénario: Chaque bloc du fichier 2B réel, seul, contre les états d'un autre programme
    Étant donné le fichier 2B figé et l'état relevé par un autre programme à l'entrée et à la sortie de chacun de ses blocs
    Quand chaque bloc reçoit seul, token par token, l'état relevé à son entrée
    Alors l'état qu'il rend est celui du relevé dans la tolérance des états, bloc d'attention comme bloc récurrent
    Et un relevé où manque un bloc fait échouer la comparaison au lieu de la réduire
