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

  @planned @bdd_h05_convolution
  Scénario: La convolution causale, token par token
    Étant donné les entrées de la convolution du premier bloc du petit modèle
    Quand je les donne une par une, avec la mémoire des trois précédentes
    Alors chaque sortie est celle de la convolution du texte entier
    Et la mémoire contient les trois dernières entrées, dans l'ordre
    Et un premier token ne voit que des zéros derrière lui

  @planned @bdd_h06_recurrence
  Scénario: La mémoire d'une tête récurrente
    Étant donné les requêtes, clés, valeurs, oublis et poids d'écriture relevés pour chaque token
    Quand je mets à jour la mémoire de chaque tête, token par token
    Alors la mémoire après chaque token et ce que le token y lit sont ceux du relevé
    Et deux têtes de valeurs qui partagent une tête de clés gardent chacune sa mémoire
    Et des longueurs ou des valeurs fautives sont refusées avant toute écriture

  @planned @bdd_h07_gated_attention
  Scénario: L'attention à porte des blocs pleins
    Étant donné l'état d'entrée du premier bloc d'attention du petit modèle
    Quand chaque token traverse l'attention en voyant ceux qui le précèdent
    Alors ses clés, ses valeurs et sa sortie sont celles du relevé
    Et seule la première part de chaque tête tourne avec la position

  @planned @bdd_h08_small_model
  Scénario: Deux petits modèles hybrides, état par état
    Étant donné un petit modèle à têtes de valeurs regroupées et table de sortie séparée, et un autre à têtes égales et table partagée, dont les fichiers ont l'empreinte du relevé
    Quand les tokens d'un texte traversent tous les blocs
    Alors après chaque bloc l'état de chaque token est celui du relevé
    Et à la fin la mémoire de chaque convolution, de chaque récurrence et de chaque attention est celle du relevé
    Et les scores de sortie aussi, avec le même premier choix
    Et le produit par sommes précalculées donne les mêmes choix, à la même tolérance

  @planned @bdd_h09_states_apart
  Scénario: Aucun état n'est mélangé
    Étant donné deux textes menés en alternance avec les mêmes poids, chacun avec sa rangée d'états
    Quand leurs tokens se succèdent
    Alors chaque texte a, mot pour mot, les états et les scores qu'il a seul
    Et une rangée d'états qui a servi donne, une fois remise à zéro, les mêmes mots qu'une rangée neuve

  @planned @bdd_h10_session_refused
  Scénario: Une session hybride refuse ce qu'elle ne peut pas faire
    Étant donné une session du petit modèle
    Quand je donne une longueur fautive, un token hors du vocabulaire ou un token de trop
    Alors l'appel est refusé, avec le contexte pour une session pleine, et les états sont intacts
    Et après un résultat qui sort des 32 bits, la session refuse tout token jusqu'à sa remise à zéro

  @planned @bdd_h11_greedy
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
