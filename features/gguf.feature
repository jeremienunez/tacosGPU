# language: fr
Fonctionnalité: Lecture bornée du répertoire GGUF v3
  Le lecteur emprunte les octets du fichier et un index fourni par l'appelant.
  Les fixtures sont synthétiques : le vrai modèle relève du scénario G01.

  @implemented @bdd_g02
  Scénario: Fichier GGUF hostile
    Étant donné un GGUF tronqué ou des champs numériques excessifs
    Quand le parser traite le fichier
    Alors il refuse le fichier sans panic ni allocation excessive
    Et chaque préfixe d'un fichier valide reçoit Truncated puis DataOutOfBounds
    Et chaque octet du répertoire altéré donne un refus ou un répertoire aux plages valides
    Et une forme dont le nombre d'éléments dépasse int64 est refusée, même si ses octets compactés tiennent en mémoire

  @implemented @bdd_g03_gguf_q1_by_name
  Scénario: Résoudre un tenseur Q1_0 par son nom
    Étant donné un GGUF v3 synthétique de 896 octets dont l'oracle Python fixe l'empreinte
    Quand je résous le tenseur q1.weight par son nom
    Alors la plage exacte de 72 octets à l'offset 736 est empruntée sans copie
    Et la projection d'un vecteur de 256 uns vaut [-192, -96]

  @implemented @bdd_g04_gguf_typed_tensors
  Scénario: Tenseurs F32 et F16 sans confusion de type
    Étant donné un répertoire contenant des tenseurs F32, F16 et Q1_0
    Quand je demande chaque charge utile dans son type puis dans un autre
    Alors les plages de 12 octets aux offsets 832 et 864 sont exactes et empruntées
    Et toute demande dans un autre type renvoie TypeMismatch
    Et un alignement de 32, de 64 ou par défaut détermine les offsets

  @implemented @bdd_g05_gguf_metadata_values
  Scénario: Lire les métadonnées typées
    Étant donné seize paires couvrant les treize types de valeur
    Quand je lis chaque clé puis parcours les paires dans l'ordre du fichier
    Alors chaque scalaire, tableau et chaîne UTF-8 est restitué à l'identique
    Et une clé absente ne renvoie rien

  @implemented @bdd_g06_gguf_limits
  Scénario: Limites choisies par l'appelant
    Étant donné des plafonds de paires, de tenseurs, de chaînes et de tableaux
    Quand le fichier dépasse un plafond d'une unité ou que l'index est trop court
    Alors je reçois TooManyMetadata, TooManyTensors, StringTooLong, ArrayTooLong ou IndexTooSmall avec la taille requise
    Et une clé de plus de 65535 octets ou un nom de plus de 63 octets est refusé

  @implemented @bdd_g07_gguf_invalid_names
  Scénario: Noms, rangs, dimensions et alignement invalides
    Étant donné de l'UTF-8 invalide, une clé ou un nom vide, dupliqué ou contenant NUL
    Et un rang hors de 1 à 4, une dimension nulle, un bloc Q1_0 incomplet ou un alignement qui n'est pas une puissance de deux en u32
    Quand le parser traite le fichier
    Alors il renvoie l'erreur typée correspondante

  @implemented @bdd_g08_gguf_invalid_ranges
  Scénario: Plages et types de tenseur invalides
    Étant donné des offsets qui se chevauchent, laissent un trou ou ne sont pas alignés
    Et une charge utile hors du fichier ou un type autre que F32, F16, Q1_0 et PTQ1_0
    Quand le parser traite le fichier
    Alors je reçois InvalidOffset, DataOutOfBounds ou UnsupportedTensorType avec le type lu
    Et aucun tenseur n'est réinterprété dans un autre type

  @implemented @bdd_g09_gguf_header_rejects
  Scénario: En-tête et types de métadonnées invalides
    Étant donné une signature erronée, une version autre que 3 ou un fichier gros-boutiste
    Et un type de valeur inconnu, un tableau de tableaux ou un booléen autre que 0 ou 1
    Quand le parser traite le fichier
    Alors je reçois BadMagic, UnsupportedVersion, InvalidMetadataType ou InvalidBool

  @implemented @bdd_g10_gguf_directory_prefix
  Scénario: Planifier depuis le seul répertoire
    Étant donné uniquement le début d'un fichier, jusqu'à la fin de son répertoire
    Quand je valide le répertoire sans les données
    Alors l'offset des données, la longueur requise et le total des tenseurs sont connus
    Et une charge utile absente du préfixe renvoie DataOutOfBounds
    Et un fichier sans tenseur est accepté sans section de données

  @implemented @bdd_g11_ternary_tensor
  Scénario: Trouver un tenseur ternaire PTQ1_0 dans un fichier GGUF
    Étant donné un fichier avec un tenseur de type 143, deux lignes de 256 poids
    Quand je le demande par son nom
    Alors ses 112 octets sont empruntés au fichier et vus comme une table ternaire
    Et une largeur qui n'est pas un multiple de 128 est refusée, et une vue Q1_0 de ce tenseur aussi

  @implemented @bdd_g12_ternary_last_byte
  Scénario: Lire un tenseur ternaire qui finit avec le fichier
    Étant donné un fichier dont le dernier tenseur est PTQ1_0
    Quand je l'ouvre entier, puis coupé d'un octet
    Alors entier, sa dernière ligne se lit sans copie
    Et coupé, il est refusé avant toute lecture de poids

  @implemented @bdd_g13_sizes_beyond_address
  Scénario: Refuser une taille que la machine ne peut pas adresser
    Étant donné un répertoire dont les tailles ou les décalages PTQ1_0 dépassent l'entier de la machine, puis l'entier du format
    Quand je lis le répertoire sur une machine 64 bits et sur une machine 32 bits
    Alors chaque machine donne le décalage exact, même au-delà de ce qu'elle adresse, et refuse par une erreur typée un tenseur plus long qu'elle n'adresse
    Et aucune ne donne un décalage réduit
